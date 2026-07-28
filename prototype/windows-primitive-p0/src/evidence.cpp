#include "evidence.hpp"

#include <algorithm>
#include <array>
#include <limits>
#include <string_view>
#include <utility>

#include <bcrypt.h>
#include <winternl.h>

namespace palguard::p0 {
namespace {

constexpr std::size_t kDigestSize = 32U;
constexpr std::uint64_t kMaximumHashObjectBytes = 1'048'576ULL;
constexpr std::uint64_t kMaximumHashInputChunkBytes = 1'048'576ULL;
constexpr std::uint64_t kMaximumWriteChunkBytes = 65'536ULL;
constexpr LONG kStatusNotSupported = static_cast<LONG>(0xC00000BBU);
constexpr LONG kStatusNotFound = static_cast<LONG>(0xC0000225U);
constexpr ACCESS_MASK kArtifactDesiredAccess = GENERIC_WRITE | SYNCHRONIZE;
constexpr ULONG kArtifactCreateDisposition = 0x00000002UL;
constexpr ULONG kArtifactCreateOptions = 0x00200000UL | 0x00000040UL | 0x00000020UL;
constexpr ULONG kArtifactObjectAttributes = 0x00000040UL | 0x00001000UL;

[[nodiscard]] bool IsSuccess(const NTSTATUS status) noexcept { return status >= 0; }
[[nodiscard]] bool IsKnownUnsupported(const NTSTATUS status) noexcept {
  return status == kStatusNotSupported || status == kStatusNotFound;
}

void RecordCleanupFailure(OperationError& error, const NTSTATUS status,
                          const bool primaryFailure, bool& cleanupFailure) noexcept {
  if (IsSuccess(status)) return;
  cleanupFailure = true;
  if (!error.hasCleanupNtStatus) {
    error.cleanupNtStatus = static_cast<std::int32_t>(status);
    error.hasCleanupNtStatus = true;
  }
  error.supportState = SupportState::Failed;
  if (!primaryFailure) error.family = ErrorFamily::CleanupFailed;
}

[[nodiscard]] std::string JsonQuote(const std::string_view value) {
  std::string output;
  output.reserve(value.size() + 2U);
  output.push_back('"');
  constexpr char digits[] = "0123456789abcdef";
  for (const unsigned char character : value) {
    switch (character) {
      case '"': output += "\\\""; break;
      case '\\': output += "\\\\"; break;
      case '\b': output += "\\b"; break;
      case '\f': output += "\\f"; break;
      case '\n': output += "\\n"; break;
      case '\r': output += "\\r"; break;
      case '\t': output += "\\t"; break;
      default:
        if (character < 0x20U) {
          output += "\\u00";
          output.push_back(digits[(character >> 4U) & 0x0FU]);
          output.push_back(digits[character & 0x0FU]);
        } else {
          output.push_back(static_cast<char>(character));
        }
        break;
    }
  }
  output.push_back('"');
  return output;
}

[[nodiscard]] std::string HexDigest(const std::array<std::uint8_t, 32>& digest) {
  constexpr char digits[] = "0123456789abcdef";
  std::string output;
  output.reserve(digest.size() * 2U);
  for (const std::uint8_t byte : digest) {
    output.push_back(digits[(byte >> 4U) & 0x0FU]);
    output.push_back(digits[byte & 0x0FU]);
  }
  return output;
}

[[nodiscard]] std::string HexUint64(const std::uint64_t value) {
  constexpr char digits[] = "0123456789abcdef";
  std::string output(16U, '0');
  for (std::size_t index = 0; index < output.size(); ++index) {
    const std::size_t shift = (output.size() - index - 1U) * 4U;
    output[index] = digits[(value >> shift) & 0x0FULL];
  }
  return output;
}

[[nodiscard]] std::string HexFileId(const std::array<std::uint8_t, 16>& value) {
  constexpr char digits[] = "0123456789abcdef";
  std::string output;
  output.reserve(value.size() * 2U);
  for (const std::uint8_t byte : value) {
    output.push_back(digits[(byte >> 4U) & 0x0FU]);
    output.push_back(digits[byte & 0x0FU]);
  }
  return output;
}

[[nodiscard]] std::string NullableUnsigned(const bool present, const std::uint32_t value) {
  return present ? std::to_string(value) : "null";
}
[[nodiscard]] std::string NullableSigned(const bool present, const std::int32_t value) {
  return present ? std::to_string(value) : "null";
}
[[nodiscard]] std::string CloseJson(const HandleCloseResult& close) {
  return "{\"attempted\":" + std::string(close.attempted ? "true" : "false") +
         ",\"succeeded\":" + (close.succeeded ? "true" : "false") +
         ",\"rawWin32Error\":" + NullableUnsigned(close.attempted && !close.succeeded,
                                                       close.rawWin32Error) + "}";
}
[[nodiscard]] std::string FileIdentityJson(const FileIdentity& identity) {
  return "{\"volumeSerialNumber\":" + JsonQuote(HexUint64(identity.volumeSerialNumber)) +
         ",\"fileId128\":" + JsonQuote(HexFileId(identity.fileId128)) + "}";
}
[[nodiscard]] std::string IdentityJson(const IdentityPairResult& identity) {
  if (!identity.success) return "null";
  return "{\"success\":true,\"identical\":" + std::string(identity.identical ? "true" : "false") +
         ",\"first\":" + FileIdentityJson(identity.first) +
         ",\"second\":" + FileIdentityJson(identity.second) + "}";
}
[[nodiscard]] std::string TagJson(const TagObservation& tag) {
  if (!tag.success) return "null";
  const bool directory = (tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U;
  const bool reparse = (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U;
  return "{\"fileAttributes\":" + std::to_string(tag.fileAttributes) +
         ",\"reparseTag\":" + std::to_string(tag.reparseTag) +
         ",\"isDirectory\":" + (directory ? "true" : "false") +
         ",\"isReparsePoint\":" + (reparse ? "true" : "false") + "}";
}
[[nodiscard]] std::string CleanupJson(const RunObservation& observation) {
  return "{\"manifest\":" + CloseJson(observation.manifestClose) +
         ",\"root\":" + CloseJson(observation.root.handle.close_result()) +
         ",\"child\":" + CloseJson(observation.child.handle.close_result()) +
         ",\"evidenceSink\":" + CloseJson(observation.evidenceSink.handle.close_result()) + "}";
}

[[nodiscard]] const char* ArtifactNameUtf8(const ArtifactKind kind) noexcept {
  switch (kind) {
    case ArtifactKind::RunManifest: return "run-manifest.json";
    case ArtifactKind::Environment: return "environment.json";
    case ArtifactKind::PrimitiveResults: return "primitive-results.jsonl";
    case ArtifactKind::HandleIdentity: return "handle-identity.jsonl";
    case ArtifactKind::Errors: return "errors.jsonl";
    case ArtifactKind::CleanupResult: return "cleanup-result.json";
    case ArtifactKind::Leftovers: return "leftovers.json";
    case ArtifactKind::RecoveryResult: return "recovery-result.json";
    case ArtifactKind::RunSummary: return "run-summary.json";
  }
  return "unknown";
}

[[nodiscard]] std::string EvidenceId(const RunObservation& observation,
                                     const std::string_view preferred) {
  for (const std::string& value : observation.manifestCase.evidenceIds) {
    if (value == preferred) return value;
  }
  return observation.manifestCase.evidenceIds.empty() ? std::string{} : observation.manifestCase.evidenceIds[0];
}

[[nodiscard]] std::string RecordJson(const Manifest& manifest, const RunObservation& observation,
                                     const ArtifactKind artifact, const std::string_view operation,
                                     const std::string_view requestedOperation,
                                     const std::string_view evidenceId, const bool attempted,
                                     const bool observedSuccess, const OperationError& error,
                                     const TagObservation* tag, const IdentityPairResult* identity,
                                     const bool hasNtStatus, const std::int32_t rawNtStatus,
                                     const bool hasIoStatus, const std::int32_t rawIoStatus,
                                     const bool hasDisplayWin32Error,
                                     const std::uint32_t displayWin32Error) {
  const bool hasWin32 = error.hasRawWin32Error || hasDisplayWin32Error;
  const std::uint32_t win32 = error.hasRawWin32Error ? error.rawWin32Error : displayWin32Error;
  return "{\"schemaVersion\":\"palguard.p0.evidence/2\",\"artifactName\":" +
         JsonQuote(ArtifactNameUtf8(artifact)) + ",\"runId\":" + JsonQuote(manifest.runId) +
         ",\"caseId\":" + JsonQuote(observation.manifestCase.caseId) +
         ",\"evidenceId\":" + JsonQuote(evidenceId) +
         ",\"phase\":" + JsonQuote(observation.manifestCase.phase) +
         ",\"operation\":" + JsonQuote(operation) +
         ",\"requestedOperation\":" + JsonQuote(requestedOperation) +
         ",\"attempted\":" + (attempted ? "true" : "false") +
         ",\"observedSuccess\":" + (observedSuccess ? "true" : "false") +
         ",\"supportState\":" + JsonQuote(ToString(error.supportState)) +
         ",\"rawWin32Error\":" + NullableUnsigned(hasWin32, win32) +
         ",\"rawNtStatus\":" + NullableSigned(hasNtStatus || error.hasRawNtStatus,
                                                   error.hasRawNtStatus ? error.rawNtStatus : rawNtStatus) +
         ",\"rawIoStatus\":" + NullableSigned(hasIoStatus, rawIoStatus) +
         ",\"cleanupWin32Error\":" + NullableUnsigned(error.hasCleanupWin32Error,
                                                           error.cleanupWin32Error) +
         ",\"cleanupNtStatus\":" + NullableSigned(error.hasCleanupNtStatus, error.cleanupNtStatus) +
         ",\"tagObservation\":" + (tag == nullptr ? "null" : TagJson(*tag)) +
         ",\"handleIdentity\":" + (identity == nullptr ? "null" : IdentityJson(*identity)) +
         ",\"cleanupState\":" + CleanupJson(observation) +
         ",\"reasonCode\":" + JsonQuote(ToString(error.family)) + "}";
}

[[nodiscard]] std::string OverallRecord(const Manifest& manifest,
                                        const RunObservation& observation,
                                        const ArtifactKind artifact,
                                        const std::string_view operation,
                                        const SupportState supportState,
                                        const ErrorFamily reason) {
  OperationError error = observation.error;
  error.supportState = supportState;
  error.family = reason;
  return RecordJson(manifest, observation, artifact, operation,
                    observation.manifestCase.requestedOperationProfileId,
                    EvidenceId(observation, "WIN-OPEN-01"), true,
                    observation.observationSucceeded, error, nullptr, nullptr,
                    observation.childAttempted, observation.child.rawNtStatus,
                    observation.childAttempted, observation.child.rawIoStatus,
                    observation.child.hasDisplayWin32Error, observation.child.displayWin32Error);
}

[[nodiscard]] std::string BuildPayload(const Manifest& manifest,
                                       const RunObservation& observation,
                                       const ArtifactKind kind) {
  const std::string rootId = EvidenceId(observation, "WIN-ROOT-01");
  const std::string openId = EvidenceId(observation, "WIN-OPEN-01");
  const std::string identityId = EvidenceId(observation, "WIN-ID-01");
  switch (kind) {
    case ArtifactKind::RunManifest:
      return manifest.validatedPayload;
    case ArtifactKind::Environment:
      return RecordJson(manifest, observation, kind, "evidence-sink-open", "P0_EVIDENCE_SINK_V1",
                        rootId, observation.evidenceSinkAttempted, observation.evidenceSink.success,
                        observation.evidenceSink.error, &observation.evidenceSink.tag,
                        &observation.evidenceSink.identity, false, 0, false, 0, false, 0);
    case ArtifactKind::PrimitiveResults:
      return RecordJson(manifest, observation, kind, "root-bootstrap", "P0_ROOT_OPEN_V1", rootId,
                        observation.rootAttempted, observation.root.success, observation.root.error,
                        &observation.root.tag, &observation.root.identity, false, 0, false, 0, false, 0) + "\n" +
             RecordJson(manifest, observation, kind, "child-open-relative",
                        observation.manifestCase.requestedOperationProfileId, openId,
                        observation.childAttempted, observation.child.success, observation.child.error,
                        &observation.child.tag, &observation.child.identity,
                        observation.childAttempted, observation.child.rawNtStatus,
                        observation.childAttempted, observation.child.rawIoStatus,
                        observation.child.hasDisplayWin32Error, observation.child.displayWin32Error) + "\n";
    case ArtifactKind::HandleIdentity:
      return RecordJson(manifest, observation, kind, "root-identity-query-twice", "FILE_ID_INFO_TWICE",
                        identityId, observation.rootAttempted, observation.root.identity.success,
                        observation.root.identity.error, &observation.root.tag, &observation.root.identity,
                        false, 0, false, 0, false, 0) + "\n" +
             RecordJson(manifest, observation, kind, "child-identity-query-twice", "FILE_ID_INFO_TWICE",
                        identityId, observation.childAttempted, observation.child.identity.success,
                        observation.child.identity.error, &observation.child.tag, &observation.child.identity,
                        observation.childAttempted, observation.child.rawNtStatus,
                        observation.childAttempted, observation.child.rawIoStatus,
                        observation.child.hasDisplayWin32Error, observation.child.displayWin32Error) + "\n";
    case ArtifactKind::Errors:
      return OverallRecord(manifest, observation, kind, "run-error-summary",
                           observation.supportState, observation.error.family) + "\n";
    case ArtifactKind::CleanupResult:
      return OverallRecord(manifest, observation, kind, "handle-cleanup",
                           observation.cleanupSucceeded ? SupportState::Supported : SupportState::Failed,
                           observation.cleanupSucceeded ? ErrorFamily::HostStateUnknown : ErrorFamily::CleanupFailed);
    case ArtifactKind::Leftovers:
      return OverallRecord(manifest, observation, kind, "p0-artifact-completeness",
                           observation.supportState,
                           observation.observationSucceeded ? ErrorFamily::HostStateUnknown : observation.error.family);
    case ArtifactKind::RecoveryResult:
      return OverallRecord(manifest, observation, kind, "p0-failure-recovery",
                           observation.supportState,
                           observation.observationSucceeded ? ErrorFamily::HostStateUnknown : observation.error.family);
    case ArtifactKind::RunSummary:
      break;
  }
  return {};
}

[[nodiscard]] std::string BuildRunSummary(const Manifest& manifest,
                                          const RunObservation& observation,
                                          const std::vector<ArtifactWriteResult>& artifacts) {
  std::string payload = "{\"schemaVersion\":\"palguard.p0.run-summary/1\",\"artifactName\":\"run-summary.json\",\"runId\":" +
                        JsonQuote(manifest.runId) + ",\"caseId\":" + JsonQuote(observation.manifestCase.caseId) +
                        ",\"phase\":" + JsonQuote(observation.manifestCase.phase) +
                        ",\"success\":" + (observation.observationSucceeded && observation.cleanupSucceeded ? "true" : "false") +
                        ",\"supportState\":" + JsonQuote(ToString(observation.supportState)) +
                        ",\"cleanupState\":" + CleanupJson(observation) + ",\"artifacts\":[";
  for (std::size_t index = 0; index < artifacts.size(); ++index) {
    if (index != 0U) payload.push_back(',');
    const ArtifactWriteResult& artifact = artifacts[index];
    payload += "{\"artifactName\":" + JsonQuote(ArtifactNameUtf8(artifact.kind)) +
               ",\"sha256\":" + JsonQuote(HexDigest(artifact.hash.digest)) +
               ",\"bytes\":" + std::to_string(artifact.bytesWritten) +
               ",\"closeSucceeded\":" + (artifact.success ? "true" : "false") + "}";
  }
  payload += "],\"reasonCode\":" + JsonQuote(ToString(observation.error.family)) + "}";
  return payload;
}

[[nodiscard]] OperationError RelativeCreateError(const NTSTATUS status) noexcept {
  OperationError error = MakeNtStatusError(static_cast<std::int32_t>(status));
  error.rawWin32Error = RtlNtStatusToDosError(status);
  error.hasRawWin32Error = true;
  if (IsKnownUnsupported(status)) {
    error.supportState = SupportState::Unsupported;
    error.family = ErrorFamily::CapabilityUnsupported;
  }
  return error;
}

[[nodiscard]] bool OpenArtifactRelative(const WinHandle& evidenceDirectory,
                                        const ArtifactKind kind,
                                        WinHandle& output,
                                        OperationError& error) noexcept {
  if (!evidenceDirectory.valid()) {
    error = MakeInputError(ErrorFamily::BoundaryRejected);
    return false;
  }
  const wchar_t* fileName = ArtifactFileName(kind);
  const std::size_t length = std::char_traits<wchar_t>::length(fileName);
  if (length == 0U || length > std::numeric_limits<USHORT>::max() / sizeof(wchar_t)) {
    error = MakeInputError(ErrorFamily::InputInvalid);
    return false;
  }
  UNICODE_STRING name{};
  name.Buffer = const_cast<PWSTR>(fileName);
  name.Length = static_cast<USHORT>(length * sizeof(wchar_t));
  name.MaximumLength = name.Length;
  OBJECT_ATTRIBUTES attributes{};
  attributes.Length = sizeof(attributes);
  attributes.RootDirectory = evidenceDirectory.get();
  attributes.ObjectName = &name;
  attributes.Attributes = kArtifactObjectAttributes;
  IO_STATUS_BLOCK ioStatus{};
  HANDLE rawHandle = nullptr;
  const NTSTATUS status = NtCreateFile(&rawHandle, kArtifactDesiredAccess, &attributes, &ioStatus, nullptr,
                                       FILE_ATTRIBUTE_NORMAL, 0, kArtifactCreateDisposition,
                                       kArtifactCreateOptions, nullptr, 0);
  if (!IsSuccess(status)) {
    error = RelativeCreateError(status);
    if (status == static_cast<NTSTATUS>(0xC0000035L)) error.family = ErrorFamily::ArtifactIncomplete;
    return false;
  }
  output = WinHandle(rawHandle);
  if (!output.valid()) {
    error = MakeInputError(ErrorFamily::ArtifactIncomplete);
    return false;
  }
  return true;
}

void RecordHandleCloseFailure(OperationError& error, const WinHandle& handle) noexcept {
  if (!handle.close_result().succeeded) {
    error.supportState = SupportState::Failed;
    error.cleanupWin32Error = handle.close_result().rawWin32Error;
    error.hasCleanupWin32Error = true;
    if (error.family == ErrorFamily::HostStateUnknown) error.family = ErrorFamily::HandleCloseFailed;
  }
}

[[nodiscard]] ArtifactWriteResult WriteOpenedArtifact(WinHandle& artifactHandle,
                                                       const ArtifactKind kind,
                                                       const std::string_view payload,
                                                       std::uint64_t& runTotal) noexcept {
  ArtifactWriteResult result;
  result.kind = kind;
  if (payload.empty() || payload.size() > kEvidenceArtifactMaximumBytes ||
      runTotal > kEvidenceRunMaximumBytes - payload.size()) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    if (artifactHandle.valid()) {
      static_cast<void>(artifactHandle.Close());
      RecordHandleCloseFailure(result.error, artifactHandle);
    }
    return result;
  }
  result.hash = HashSha256(payload);
  if (!result.hash.success) {
    result.error = result.hash.error;
    if (artifactHandle.valid()) {
      static_cast<void>(artifactHandle.Close());
      RecordHandleCloseFailure(result.error, artifactHandle);
    }
    return result;
  }
  std::size_t offset = 0;
  while (offset < payload.size()) {
    const DWORD requested = static_cast<DWORD>(std::min<std::uint64_t>(payload.size() - offset,
                                                                       kMaximumWriteChunkBytes));
    DWORD written = 0;
    if (!WriteFile(artifactHandle.get(), payload.data() + offset, requested, &written, nullptr) ||
        written != requested) {
      result.error = MakeWin32Error(GetLastError());
      result.error.family = ErrorFamily::ArtifactIncomplete;
      static_cast<void>(artifactHandle.Close());
      RecordHandleCloseFailure(result.error, artifactHandle);
      return result;
    }
    offset += written;
  }
  if (!FlushFileBuffers(artifactHandle.get())) {
    result.error = MakeWin32Error(GetLastError());
    result.error.family = ErrorFamily::ArtifactIncomplete;
    static_cast<void>(artifactHandle.Close());
    RecordHandleCloseFailure(result.error, artifactHandle);
    return result;
  }
  if (!artifactHandle.Close()) {
    result.error.supportState = SupportState::Failed;
    result.error.family = ErrorFamily::HandleCloseFailed;
    result.error.cleanupWin32Error = artifactHandle.close_result().rawWin32Error;
    result.error.hasCleanupWin32Error = true;
    return result;
  }
  result.success = true;
  result.bytesWritten = payload.size();
  runTotal += payload.size();
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

void CloseAll(std::array<WinHandle, 9>& handles, OperationError& error) noexcept {
  for (WinHandle& handle : handles) {
    if (handle.valid()) {
      static_cast<void>(handle.Close());
      RecordHandleCloseFailure(error, handle);
    }
  }
}

}  // namespace

const wchar_t* ArtifactFileName(const ArtifactKind kind) noexcept {
  switch (kind) {
    case ArtifactKind::RunManifest: return L"run-manifest.json";
    case ArtifactKind::Environment: return L"environment.json";
    case ArtifactKind::PrimitiveResults: return L"primitive-results.jsonl";
    case ArtifactKind::HandleIdentity: return L"handle-identity.jsonl";
    case ArtifactKind::Errors: return L"errors.jsonl";
    case ArtifactKind::CleanupResult: return L"cleanup-result.json";
    case ArtifactKind::Leftovers: return L"leftovers.json";
    case ArtifactKind::RecoveryResult: return L"recovery-result.json";
    case ArtifactKind::RunSummary: return L"run-summary.json";
  }
  return L"";
}

HashResult HashSha256(const std::string_view payload) noexcept {
  HashResult result;
  BCRYPT_ALG_HANDLE algorithm = nullptr;
  BCRYPT_HASH_HANDLE hash = nullptr;
  std::vector<UCHAR> objectBuffer;
  OperationError primary;
  bool primaryFailure = false;
  bool cleanupFailure = false;

  NTSTATUS status = BCryptOpenAlgorithmProvider(&algorithm, BCRYPT_SHA256_ALGORITHM, MS_PRIMITIVE_PROVIDER, 0);
  if (!IsSuccess(status)) {
    primary = MakeNtStatusError(static_cast<std::int32_t>(status));
    primaryFailure = true;
    if (IsKnownUnsupported(status)) {
      primary.supportState = SupportState::Unsupported;
      primary.family = ErrorFamily::CapabilityUnsupported;
    }
  }

  ULONG objectLength = 0;
  ULONG resultLength = 0;
  if (!primaryFailure) {
    status = BCryptGetProperty(algorithm, BCRYPT_OBJECT_LENGTH, reinterpret_cast<PUCHAR>(&objectLength),
                               sizeof(objectLength), &resultLength, 0);
    if (!IsSuccess(status) || resultLength != sizeof(objectLength) || objectLength == 0U ||
        objectLength > kMaximumHashObjectBytes) {
      primary = IsSuccess(status) ? MakeInputError(ErrorFamily::ObservationLimitExceeded)
                                  : MakeNtStatusError(static_cast<std::int32_t>(status));
      primaryFailure = true;
      if (!IsSuccess(status) && IsKnownUnsupported(status)) {
        primary.supportState = SupportState::Unsupported;
        primary.family = ErrorFamily::CapabilityUnsupported;
      }
    }
  }

  ULONG hashLength = 0;
  if (!primaryFailure) {
    resultLength = 0;
    status = BCryptGetProperty(algorithm, BCRYPT_HASH_LENGTH, reinterpret_cast<PUCHAR>(&hashLength),
                               sizeof(hashLength), &resultLength, 0);
    if (!IsSuccess(status) || resultLength != sizeof(hashLength) || hashLength != kDigestSize) {
      primary = IsSuccess(status) ? MakeInputError(ErrorFamily::ObservationLimitExceeded)
                                  : MakeNtStatusError(static_cast<std::int32_t>(status));
      primaryFailure = true;
      if (!IsSuccess(status) && IsKnownUnsupported(status)) {
        primary.supportState = SupportState::Unsupported;
        primary.family = ErrorFamily::CapabilityUnsupported;
      }
    }
  }

  if (!primaryFailure) {
    try {
      objectBuffer.assign(objectLength, 0U);
    } catch (...) {
      primary = MakeInputError(ErrorFamily::ObservationLimitExceeded);
      primaryFailure = true;
    }
  }
  if (!primaryFailure) {
    status = BCryptCreateHash(algorithm, &hash, objectBuffer.data(), objectLength, nullptr, 0, 0);
    if (!IsSuccess(status)) {
      primary = MakeNtStatusError(static_cast<std::int32_t>(status));
      primaryFailure = true;
      if (IsKnownUnsupported(status)) {
        primary.supportState = SupportState::Unsupported;
        primary.family = ErrorFamily::CapabilityUnsupported;
      }
    }
  }
  if (!primaryFailure) {
    std::size_t offset = 0;
    while (offset < payload.size()) {
      const ULONG chunk = static_cast<ULONG>(std::min<std::uint64_t>(payload.size() - offset,
                                                                     kMaximumHashInputChunkBytes));
      status = BCryptHashData(hash,
                              const_cast<PUCHAR>(reinterpret_cast<const UCHAR*>(payload.data() + offset)),
                              chunk, 0);
      if (!IsSuccess(status)) {
        primary = MakeNtStatusError(static_cast<std::int32_t>(status));
        primaryFailure = true;
        break;
      }
      offset += chunk;
    }
  }
  if (!primaryFailure) {
    status = BCryptFinishHash(hash, result.digest.data(), static_cast<ULONG>(kDigestSize), 0);
    if (!IsSuccess(status)) {
      primary = MakeNtStatusError(static_cast<std::int32_t>(status));
      primaryFailure = true;
    }
  }

  if (hash != nullptr) {
    RecordCleanupFailure(primary, BCryptDestroyHash(hash), primaryFailure, cleanupFailure);
    hash = nullptr;
  }
  std::fill(objectBuffer.begin(), objectBuffer.end(), static_cast<UCHAR>(0));
  std::vector<UCHAR>().swap(objectBuffer);
  if (algorithm != nullptr) {
    RecordCleanupFailure(primary, BCryptCloseAlgorithmProvider(algorithm, 0),
                         primaryFailure, cleanupFailure);
    algorithm = nullptr;
  }
  if (primaryFailure || cleanupFailure) {
    result.error = primary;
    return result;
  }
  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

EvidenceBundleResult WriteEvidenceBundle(const Manifest& manifest,
                                         RunObservation& observation) noexcept {
  EvidenceBundleResult result;
  constexpr std::array<ArtifactKind, 9> kinds{
      ArtifactKind::RunManifest, ArtifactKind::Environment, ArtifactKind::PrimitiveResults,
      ArtifactKind::HandleIdentity, ArtifactKind::Errors, ArtifactKind::CleanupResult,
      ArtifactKind::Leftovers, ArtifactKind::RecoveryResult, ArtifactKind::RunSummary};
  std::array<WinHandle, kinds.size()> handles{};

  if (!observation.evidenceSink.success || !observation.evidenceSink.handle.valid() ||
      !observation.evidenceSink.identity.identical ||
      (observation.evidenceSink.tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0U ||
      (observation.evidenceSink.tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U ||
      observation.evidenceSink.tag.reparseTag != 0U) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    if (observation.evidenceSink.handle.valid()) {
      static_cast<void>(observation.evidenceSink.handle.Close());
      RecordHandleCloseFailure(result.error, observation.evidenceSink.handle);
    }
    return result;
  }

  try {
    result.artifacts.reserve(kinds.size());
    for (std::size_t index = 0; index < kinds.size(); ++index) {
      OperationError openError;
      if (!OpenArtifactRelative(observation.evidenceSink.handle, kinds[index], handles[index], openError)) {
        result.error = openError;
        CloseAll(handles, result.error);
        if (observation.evidenceSink.handle.valid()) {
          static_cast<void>(observation.evidenceSink.handle.Close());
          RecordHandleCloseFailure(result.error, observation.evidenceSink.handle);
        }
        observation.cleanupSucceeded = false;
        return result;
      }
    }

    if (!observation.evidenceSink.handle.Close()) {
      result.error.supportState = SupportState::Failed;
      result.error.family = ErrorFamily::CleanupFailed;
      result.error.cleanupWin32Error = observation.evidenceSink.handle.close_result().rawWin32Error;
      result.error.hasCleanupWin32Error = true;
      observation.cleanupSucceeded = false;
      CloseAll(handles, result.error);
      return result;
    }
    observation.cleanupSucceeded = observation.cleanupSucceeded &&
                                   observation.evidenceSink.handle.close_result().succeeded;

    std::uint64_t runTotal = 0;
    for (std::size_t index = 0; index + 1U < kinds.size(); ++index) {
      const std::string payload = BuildPayload(manifest, observation, kinds[index]);
      ArtifactWriteResult artifact = WriteOpenedArtifact(handles[index], kinds[index], payload, runTotal);
      result.artifacts.push_back(artifact);
      if (!artifact.success) {
        result.error = artifact.error;
        CloseAll(handles, result.error);
        result.totalBytes = runTotal;
        observation.cleanupSucceeded = false;
        return result;
      }
    }

    const std::string summaryPayload = BuildRunSummary(manifest, observation, result.artifacts);
    ArtifactWriteResult summary = WriteOpenedArtifact(handles.back(), ArtifactKind::RunSummary,
                                                       summaryPayload, runTotal);
    result.artifacts.push_back(summary);
    if (!summary.success) {
      result.error = summary.error;
      CloseAll(handles, result.error);
      result.totalBytes = runTotal;
      observation.cleanupSucceeded = false;
      return result;
    }

    const bool complete = result.artifacts.size() == kinds.size() &&
                          std::all_of(result.artifacts.begin(), result.artifacts.end(),
                                      [](const ArtifactWriteResult& artifact) {
                                        return artifact.success && artifact.hash.success;
                                      });
    result.success = complete && observation.cleanupSucceeded;
    result.totalBytes = runTotal;
    result.error.supportState = result.success ? SupportState::Supported : SupportState::Failed;
    result.error.family = result.success ? ErrorFamily::HostStateUnknown : ErrorFamily::CleanupFailed;
    return result;
  } catch (...) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    CloseAll(handles, result.error);
    if (observation.evidenceSink.handle.valid()) {
      static_cast<void>(observation.evidenceSink.handle.Close());
      RecordHandleCloseFailure(result.error, observation.evidenceSink.handle);
    }
    observation.cleanupSucceeded = false;
    return result;
  }
}

}  // namespace palguard::p0
