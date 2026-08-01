#include "evidence.hpp"
#include "p2_enumeration.hpp"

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

namespace {
std::string P1OperationResult(const HandleCloseResult& value) { return CloseJson(value); }
std::string P1NotAttempted() { return "{\"attempted\":false,\"succeeded\":false,\"rawWin32Error\":null}"; }
std::string P1CleanupJson(const P1RunObservation& observation) {
  std::string out="{\"manifest\":"+P1OperationResult(observation.manifestClose)+",\"root\":"+
      P1OperationResult(observation.root.handle.close_result())+",\"evidenceSink\":"+
      P1OperationResult(observation.evidenceSink.handle.close_result())+",\"caseHandles\":[";
  bool first=true;
  for (const auto& item:observation.reparseCases) for (const auto& step:item.components) {
    if (!first) out.push_back(',');first=false;
    out+="{\"caseId\":"+JsonQuote(item.manifestCase.caseId)+",\"componentIndex\":"+std::to_string(step.componentIndex)+
         ",\"attempted\":"+(step.close.attempted?"true":"false")+",\"succeeded\":"+(step.close.succeeded?"true":"false")+
         ",\"rawWin32Error\":"+NullableUnsigned(step.close.attempted&&!step.close.succeeded,step.close.rawWin32Error)+"}";
  }
  return out+"],\"fixture\":"+P1NotAttempted()+",\"control\":"+P1NotAttempted()+",\"leftovers\":"+P1NotAttempted()+"}";
}
std::string P1TagJson(const TagObservation& tag) {
  if (!tag.success) return "{\"fileAttributes\":null,\"reparseTag\":null,\"isDirectory\":null,\"isReparsePoint\":null,\"rawWin32Error\":"+
      NullableUnsigned(tag.error.hasRawWin32Error,tag.error.rawWin32Error)+"}";
  return "{\"fileAttributes\":"+std::to_string(tag.fileAttributes)+",\"reparseTag\":"+std::to_string(tag.reparseTag)+
      ",\"isDirectory\":"+(((tag.fileAttributes&FILE_ATTRIBUTE_DIRECTORY)!=0U)?"true":"false")+
      ",\"isReparsePoint\":"+(((tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U)?"true":"false")+",\"rawWin32Error\":null}";
}
const char* P1CandidateDispositionName(const P1CandidateDisposition value) noexcept {
  switch(value) {
    case P1CandidateDisposition::Accepted: return "ACCEPTED";
    case P1CandidateDisposition::RejectedReparse: return "REJECTED_REPARSE";
    case P1CandidateDisposition::Unsupported: return "UNSUPPORTED";
    case P1CandidateDisposition::Failed: return "FAILED";
    case P1CandidateDisposition::NotApplicable: return "NOT_APPLICABLE";
  }
  return "FAILED";
}
std::string P1ReparseJson(const P1ReparseCaseObservation& item,const P1ComponentObservation& step) {
  std::string classification="FAILED";
  if (step.opened && step.tag.success) classification=(step.tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U?"REPARSE_NODE":"ORDINARY";
  else if (step.candidateAttempted && step.candidateNtStatus==static_cast<std::int32_t>(0xC000050BU)) classification="REPARSE_STATUS_REJECTED";
  else if (item.supportState==SupportState::Unsupported) classification="UNSUPPORTED";
  const P1ManifestCase& expected=item.manifestCase;
  return "{\"profileId\":"+JsonQuote(expected.requestedOperationProfileId)+",\"componentIndex\":"+std::to_string(step.componentIndex)+
      ",\"component\":"+JsonQuote(step.component)+",\"classification\":"+JsonQuote(classification)+
      ",\"candidateAttempted\":"+(step.candidateAttempted?"true":"false")+
      ",\"candidateRawNtStatus\":"+NullableSigned(step.candidateAttempted,step.candidateNtStatus)+
      ",\"candidateDisposition\":"+JsonQuote(P1CandidateDispositionName(step.candidateDisposition))+
      ",\"expectedReparseKind\":"+JsonQuote(expected.expectedReparseKind)+
      ",\"payloadBytesReturned\":"+(step.payload.attempted?std::to_string(step.payload.bytesReturned):"null")+
      ",\"payloadTag\":"+(step.payload.attempted?std::to_string(step.payload.payloadTag):"null")+
      ",\"payloadValidated\":"+(step.payload.validated?"true":"false")+
      ",\"expectedTargetIdentity\":"+(expected.hasExpectedTargetIdentity?FileIdentityJson(expected.expectedTargetIdentity):"null")+
      ",\"openedIdentityMatchesTarget\":"+(item.hasOpenedIdentityMatch?(item.openedIdentityMatchesTarget?"true":"false"):"null")+
      ",\"descendantOpenAttempted\":"+(item.descendantOpenAttempted?"true":"false")+
      ",\"targetReadAttempted\":"+(item.targetReadAttempted?"true":"false")+
      ",\"redactedSubstituteName\":"+(step.payload.redactedSubstituteName.empty()?"null":JsonQuote(step.payload.redactedSubstituteName))+"}";
}
std::string P1VolumeJson(const P1VolumeObservation& value) {
  std::string names="[";for(std::size_t i=0;i<value.volumePathNames.size();++i){if(i)names.push_back(',');names+=JsonQuote(value.volumePathNames[i]);}names.push_back(']');
  const bool handleInfo=!value.fileSystemName.empty();
  return "{\"volumePath\":"+(value.volumePath.empty()?"null":JsonQuote(value.volumePath))+
      ",\"volumeGuidPath\":"+(value.volumeGuidPath.empty()?"null":JsonQuote(value.volumeGuidPath))+
      ",\"volumePathNames\":"+names+",\"fileSystemName\":"+(value.fileSystemName.empty()?"null":JsonQuote(value.fileSystemName))+
      ",\"volumeSerialNumber32\":"+(handleInfo?std::to_string(value.volumeSerialNumber32):"null")+
      ",\"maximumComponentLength\":"+(handleInfo?std::to_string(value.maximumComponentLength):"null")+
      ",\"fileSystemFlags\":"+(handleInfo?std::to_string(value.fileSystemFlags):"null")+
      ",\"finalPathDiagnostic\":"+(value.finalPathDiagnostic.empty()?"null":JsonQuote(value.finalPathDiagnostic))+
      ",\"rootFileIdentity\":"+(value.hasRootFileIdentity?FileIdentityJson(value.rootFileIdentity):"null")+
      ",\"getVolumePathNameError\":"+NullableUnsigned(value.hasGetVolumePathNameError,value.getVolumePathNameError)+
      ",\"getVolumeNameError\":"+NullableUnsigned(value.hasGetVolumeNameError,value.getVolumeNameError)+
      ",\"getVolumePathNamesError\":"+NullableUnsigned(value.hasGetVolumePathNamesError,value.getVolumePathNamesError)+
      ",\"getVolumeInformationError\":"+NullableUnsigned(value.hasGetVolumeInformationError,value.getVolumeInformationError)+
      ",\"getFinalPathError\":"+NullableUnsigned(value.hasGetFinalPathError,value.getFinalPathError)+"}";
}
std::string P1Record(const P1Manifest& manifest,const P1RunObservation& run,const ArtifactKind kind,
                     const std::string_view caseId,const std::string_view evidenceId,const std::string_view operation,
                     const std::string_view requested,const bool attempted,const bool succeeded,const SupportState state,
                     const OperationError& error,const P1ComponentObservation* step,const P1ReparseCaseObservation* item,
                     const P1VolumeObservation* volume) {
  return "{\"schemaVersion\":\"palguard.p1.evidence/1\",\"artifactName\":"+JsonQuote(ArtifactNameUtf8(kind))+
      ",\"runId\":"+JsonQuote(manifest.runId)+",\"caseId\":"+JsonQuote(caseId)+",\"evidenceId\":"+JsonQuote(evidenceId)+
      ",\"phase\":\"P1\",\"operation\":"+JsonQuote(operation)+",\"requestedOperation\":"+JsonQuote(requested)+
      ",\"attempted\":"+(attempted?"true":"false")+",\"observedSuccess\":"+(succeeded?"true":"false")+
      ",\"supportState\":"+JsonQuote(ToString(state))+
      ",\"rawWin32Error\":"+NullableUnsigned(step?step->hasRawWin32Error:error.hasRawWin32Error,step?step->rawWin32Error:error.rawWin32Error)+
      ",\"rawNtStatus\":"+NullableSigned(step!=nullptr,step?step->rawNtStatus:0)+
      ",\"rawIoStatus\":"+NullableSigned(step!=nullptr,step?step->rawIoStatus:0)+
      ",\"cleanupWin32Error\":"+NullableUnsigned(error.hasCleanupWin32Error,error.cleanupWin32Error)+
      ",\"cleanupNtStatus\":"+NullableSigned(error.hasCleanupNtStatus,error.cleanupNtStatus)+
      ",\"tagObservation\":"+(step?P1TagJson(step->tag):"null")+
      ",\"handleIdentity\":"+(step&&step->identity.success?IdentityJson(step->identity):"null")+
      ",\"reparseObservation\":"+(step&&item?P1ReparseJson(*item,*step):"null")+
      ",\"volumeObservation\":"+(volume?P1VolumeJson(*volume):"null")+
      ",\"cleanupState\":"+P1CleanupJson(run)+",\"reasonCode\":"+JsonQuote(ToString(error.family))+"}";
}
std::string P1Payload(const P1Manifest& manifest,const P1RunObservation& run,const ArtifactKind kind) {
  if(kind==ArtifactKind::RunManifest)return manifest.validatedPayload;
  if(kind==ArtifactKind::Environment)return P1Record(manifest,run,kind,"P1-RUN","P1-RUN","environment","P1_LOCAL_VOLUME_V1",run.volume.attempted,run.volume.observedSuccess,run.volume.supportState,run.volume.error,nullptr,nullptr,&run.volume);
  if(kind==ArtifactKind::PrimitiveResults||kind==ArtifactKind::HandleIdentity||kind==ArtifactKind::Errors){
    std::string out;
    for(const auto& item:run.reparseCases){
      if(item.components.empty()) out+=P1Record(manifest,run,kind,item.manifestCase.caseId,"WIN-REPARSE-01",kind==ArtifactKind::Errors?"case-error":"reparse-case",item.manifestCase.requestedOperationProfileId,false,item.observedSuccess,item.supportState,item.error,nullptr,nullptr,nullptr)+"\n";
      else for(const auto& step:item.components) out+=P1Record(manifest,run,kind,item.manifestCase.caseId,"WIN-REPARSE-01",kind==ArtifactKind::HandleIdentity?"handle-identity":"reparse-observation",item.manifestCase.requestedOperationProfileId,step.attempted,item.observedSuccess,item.supportState,item.error,&step,&item,nullptr)+"\n";
    }
    out+=P1Record(manifest,run,kind,"LAB-P1-VOLUME-01","WIN-VOLUME-01",kind==ArtifactKind::Errors?"case-error":"local-volume","P1_LOCAL_VOLUME_V1",run.volume.attempted,run.volume.observedSuccess,run.volume.supportState,run.volume.error,nullptr,nullptr,&run.volume)+"\n";return out;
  }
  const char* op=kind==ArtifactKind::CleanupResult?"observer-handle-cleanup":kind==ArtifactKind::Leftovers?"controller-leftovers-pending":"controller-recovery-pending";
  return P1Record(manifest,run,kind,"P1-RUN","P1-RUN",op,"P1_RUN_V1",true,run.observerHandlesClosed,run.supportState,run.error,nullptr,nullptr,nullptr);
}
std::string P1Summary(const P1Manifest& manifest,const P1RunObservation& run,const std::vector<ArtifactWriteResult>& artifacts){
  std::string out="{\"schemaVersion\":\"palguard.p1.run-summary/1\",\"artifactName\":\"run-summary.json\",\"runId\":"+JsonQuote(manifest.runId)+
      ",\"phase\":\"P1\",\"executionSuccess\":false,\"allCasesSupported\":false,\"supportState\":"+JsonQuote(ToString(run.supportState))+
      ",\"cleanupState\":"+P1CleanupJson(run)+",\"hostState\":\"OBSERVER_HANDLES_CLOSED\",\"artifacts\":[";
  for(std::size_t i=0;i<artifacts.size();++i){if(i)out.push_back(',');const auto& a=artifacts[i];out+="{\"artifactName\":"+JsonQuote(ArtifactNameUtf8(a.kind))+",\"sha256\":"+JsonQuote(HexDigest(a.hash.digest))+",\"bytes\":"+std::to_string(a.bytesWritten)+",\"closeSucceeded\":"+(a.success?"true":"false")+"}";}
  return out+"],\"reasonCode\":"+JsonQuote(ToString(run.error.family))+"}";
}
}  // namespace

EvidenceBundleResult WriteP1EvidenceBundle(const P1Manifest& manifest,P1RunObservation& observation) noexcept {
  EvidenceBundleResult result;constexpr std::array<ArtifactKind,9> kinds{ArtifactKind::RunManifest,ArtifactKind::Environment,ArtifactKind::PrimitiveResults,ArtifactKind::HandleIdentity,ArtifactKind::Errors,ArtifactKind::CleanupResult,ArtifactKind::Leftovers,ArtifactKind::RecoveryResult,ArtifactKind::RunSummary};std::array<WinHandle,9> handles{};
  if(!observation.evidenceSink.success||!observation.evidenceSink.handle.valid()) {result.error=MakeInputError(ErrorFamily::BoundaryRejected);return result;}
  try{
    result.artifacts.reserve(9);
    for(std::size_t i=0;i<9;++i){OperationError error;if(!OpenArtifactRelative(observation.evidenceSink.handle,kinds[i],handles[i],error)){result.error=error;CloseAll(handles,result.error);return result;}}
    if(!observation.evidenceSink.handle.Close()){result.error=MakeWin32Error(observation.evidenceSink.handle.close_result().rawWin32Error);CloseAll(handles,result.error);return result;}
    std::uint64_t total=0;
    for(std::size_t i=0;i<8;++i){auto artifact=WriteOpenedArtifact(handles[i],kinds[i],P1Payload(manifest,observation,kinds[i]),total);result.artifacts.push_back(artifact);if(!artifact.success){result.error=artifact.error;CloseAll(handles,result.error);return result;}}
    auto summary=WriteOpenedArtifact(handles[8],ArtifactKind::RunSummary,P1Summary(manifest,observation,result.artifacts),total);result.artifacts.push_back(summary);result.totalBytes=total;result.success=summary.success;result.error.supportState=result.success?SupportState::Supported:SupportState::Failed;result.error.family=result.success?ErrorFamily::HostStateUnknown:ErrorFamily::ArtifactIncomplete;return result;
  }catch(...){result.error=MakeInputError(ErrorFamily::ObservationLimitExceeded);CloseAll(handles,result.error);return result;}
}

namespace {

[[nodiscard]] std::string P2CleanupJson(const P2RunObservation& observation) {
  std::string out = "{\"manifest\":" + CloseJson(observation.manifestClose) +
                    ",\"root\":" + CloseJson(observation.root.handle.close_result()) +
                    ",\"evidenceSink\":" + CloseJson(observation.evidenceSink.handle.close_result()) +
                    ",\"caseHandles\":[";
  bool first = true;
  for (const P2CaseObservation& item : observation.cases) {
    const HandleCloseResult& close = item.directory.handle.close_result();
    if (!first) out.push_back(',');
    first = false;
    out += "{\"caseId\":" + JsonQuote(item.manifestCase.caseId) +
           ",\"componentIndex\":0,\"attempted\":" + (close.attempted ? "true" : "false") +
           ",\"succeeded\":" + (close.succeeded ? "true" : "false") +
           ",\"rawWin32Error\":" + NullableUnsigned(close.attempted && !close.succeeded, close.rawWin32Error) + "}";
    for (std::size_t index = 0U; index < item.candidates.size(); ++index) {
      const HandleCloseResult& candidateClose = item.candidates[index].handleClose;
      out += ",{\"caseId\":" + JsonQuote(item.manifestCase.caseId) +
             ",\"componentIndex\":" + std::to_string(index) +
             ",\"attempted\":" + (candidateClose.attempted ? "true" : "false") +
             ",\"succeeded\":" + (candidateClose.succeeded ? "true" : "false") +
             ",\"rawWin32Error\":" + NullableUnsigned(candidateClose.attempted && !candidateClose.succeeded,
                                                          candidateClose.rawWin32Error) + "}";
    }
  }
  return out + "],\"fixture\":{\"attempted\":false,\"succeeded\":false,\"rawWin32Error\":null},\"control\":{\"attempted\":false,\"succeeded\":false,\"rawWin32Error\":null},\"leftovers\":{\"attempted\":false,\"succeeded\":false,\"rawWin32Error\":null}}";
}

[[nodiscard]] std::string P2Base(const P2Manifest& manifest, const ArtifactKind artifact,
                                 const std::string_view caseId, const std::string_view evidenceId,
                                 const std::string_view operation, const SupportState state,
                                 const std::string_view reason, const std::string& body,
                                 const P2RunObservation& observation) {
  const std::string fields = body.size() >= 2U ? body.substr(1U, body.size() - 2U) : std::string{};
  return "{\"schemaVersion\":\"palguard.p2.evidence/1\",\"artifactName\":" +
         JsonQuote(ArtifactNameUtf8(artifact)) + ",\"runId\":" + JsonQuote(manifest.runId) +
         ",\"caseId\":" + JsonQuote(caseId) + ",\"evidenceId\":" + JsonQuote(evidenceId) +
         ",\"phase\":\"P2\",\"operation\":" + JsonQuote(operation) +
         ",\"supportState\":" + JsonQuote(ToString(state)) +
         ",\"reasonCode\":" + JsonQuote(reason) + (fields.empty() ? std::string{} : "," + fields) +
         ",\"cleanupState\":" + P2CleanupJson(observation) + "}";
}

[[nodiscard]] std::string P2Uint32ArrayJson(const std::vector<std::uint32_t>& values) {
  std::string result = "[";
  for (std::size_t index = 0U; index < values.size(); ++index) {
    if (index != 0U) result.push_back(',');
    result += std::to_string(values[index]);
  }
  return result + "]";
}

[[nodiscard]] std::string P2StringArrayJson(const std::vector<std::string>& values) {
  std::string result = "[";
  for (std::size_t index = 0U; index < values.size(); ++index) {
    if (index != 0U) result.push_back(',');
    result += JsonQuote(values[index]);
  }
  return result + "]";
}
[[nodiscard]] std::string P2CallJson(const P2Manifest& manifest, const P2EnumerationCall& call,
                                     const ArtifactKind artifact, const P2RunObservation& observation) {
  return P2Base(manifest, artifact, call.caseId, "WIN-ENUM-01", "directory-enumeration", call.supportState,
                call.reasonCode,
                "{\"caseId\":" + JsonQuote(call.caseId) +
                ",\"directoryIdentity\":" + FileIdentityJson(call.directoryIdentity) +
                ",\"callIndex\":" + std::to_string(call.callIndex) +
                ",\"informationClass\":" + std::to_string(call.informationClass) +
                ",\"restartRequested\":" + (call.restartRequested ? "true" : "false") +
                ",\"bufferCapacity\":" + std::to_string(call.bufferCapacity) +
                ",\"rawSucceeded\":" + (call.rawSucceeded ? "true" : "false") +
                ",\"rawWin32Error\":" + NullableUnsigned(call.hasRawWin32Error, call.rawWin32Error) +
                ",\"bytesObserved\":" + std::to_string(call.bytesObserved) +
                ",\"recordsObserved\":" + std::to_string(call.recordsObserved) +
                ",\"nextEntryOffsets\":" + P2Uint32ArrayJson(call.nextEntryOffsets) +
                ",\"finalRecordOffset\":" + std::to_string(call.finalRecordOffset) +
                ",\"candidateNames\":" + P2StringArrayJson(call.candidateNames) +
                ",\"parserAccepted\":" + (call.parserAccepted ? "true" : "false") +
                ",\"partialRecord\":" + (call.partialRecord ? "true" : "false") +
                ",\"enumerationState\":" + JsonQuote(P2EnumerationStateName(call.enumerationState)) +
                ",\"explicitEnd\":" + (call.explicitEnd ? "true" : "false") + "}", observation);
}
[[nodiscard]] std::string P2OpenAttemptJson(const P2OpenAttempt& attempt) {
  return "{\"attemptKind\":" + JsonQuote(attempt.attemptKind) +
         ",\"desiredAccess\":" + std::to_string(attempt.desiredAccess) +
         ",\"shareMode\":" + std::to_string(attempt.shareMode) +
         ",\"creationDisposition\":" + std::to_string(attempt.creationDisposition) +
         ",\"openFlags\":" + std::to_string(attempt.openFlags) +
         ",\"succeeded\":" + (attempt.succeeded ? "true" : "false") +
         ",\"win32Error\":" + std::to_string(attempt.win32Error) + "}";
}

[[nodiscard]] std::string P2OpenAttemptsJson(const std::vector<P2OpenAttempt>& attempts) {
  std::string result = "[";
  for (std::size_t index = 0U; index < attempts.size(); ++index) {
    if (index != 0U) result.push_back(',');
    result += P2OpenAttemptJson(attempts[index]);
  }
  return result + "]";
}

[[nodiscard]] std::string P2CandidateJson(const P2Manifest& manifest, const P2CandidateObservation& candidate,
                                          const ArtifactKind artifact, const P2RunObservation& observation) {
  return P2Base(manifest, artifact, candidate.caseId, "WIN-ENUM-01", "candidate-reopen", candidate.supportState,
                candidate.reasonCode,
                "{\"caseId\":" + JsonQuote(candidate.caseId) +
                ",\"sequenceIndex\":" + std::to_string(candidate.sequenceIndex) +
                ",\"component\":" + JsonQuote(candidate.component) +
                ",\"parentIdentity\":" + FileIdentityJson(candidate.parentIdentity) +
                ",\"parentHandleValid\":" + (candidate.parentHandleValid ? "true" : "false") +
                ",\"relativeComponentValid\":" + (candidate.relativeComponentValid ? "true" : "false") +
                ",\"relativeOpen\":" + (candidate.relativeOpen ? "true" : "false") +
                ",\"absolutePathFallback\":" + (candidate.absolutePathFallback ? "true" : "false") +
                ",\"openApi\":" + JsonQuote(candidate.openApi) +
                ",\"desiredAccess\":" + std::to_string(candidate.desiredAccess) +
                ",\"shareMode\":" + std::to_string(candidate.shareMode) +
                ",\"creationDisposition\":" + std::to_string(candidate.creationDisposition) +
                ",\"openFlags\":" + std::to_string(candidate.openFlags) +
                ",\"fileOpenAttempted\":" + (candidate.fileOpenAttempted ? "true" : "false") +
                ",\"directoryOpenAttempted\":" + (candidate.directoryOpenAttempted ? "true" : "false") +
                ",\"directoryOpenSelected\":" + (candidate.directoryOpenSelected ? "true" : "false") +
                ",\"openAttempts\":" + P2OpenAttemptsJson(candidate.openAttempts) +
                ",\"rawNtStatus\":" + NullableSigned(candidate.hasRawNtStatus, candidate.rawNtStatus) +
                ",\"rawWin32Error\":" + std::to_string(candidate.rawWin32Error) +
                ",\"validationWin32Error\":" +
                    NullableUnsigned(candidate.hasValidationWin32Error, candidate.validationWin32Error) +
                ",\"handleCreated\":" + (candidate.handleCreated ? "true" : "false") +
                ",\"handleInformationQueried\":" + (candidate.handleInformationQueried ? "true" : "false") +
                ",\"candidateAttributes\":" + std::to_string(candidate.candidateAttributes) +
                ",\"candidateReparseTag\":" + std::to_string(candidate.candidateReparseTag) +
                ",\"candidateFileId128\":" + JsonQuote(HexFileId(candidate.candidateFileId128)) +
                ",\"reopenAttempted\":" + (candidate.reopenAttempted ? "true" : "false") +
                ",\"reopenSucceeded\":" + (candidate.reopenSucceeded ? "true" : "false") +
                ",\"reopenedObjectKind\":" + (candidate.reopenedObjectKind.empty() ? "null" : JsonQuote(candidate.reopenedObjectKind)) +
                ",\"reopenedAttributes\":" + std::to_string(candidate.reopenedAttributes) +
                ",\"reopenedReparseTag\":" + std::to_string(candidate.reopenedReparseTag) +
                ",\"reopenedFileIdInfo\":" + (candidate.hasReopenedFileIdInfo ? FileIdentityJson(candidate.reopenedFileIdInfo) : "null") +
                ",\"candidateMatchesHandle\":" + (candidate.candidateMatchesHandle ? "true" : "false") +
                ",\"failureStage\":" + (candidate.failureStage.empty() ? "null" : JsonQuote(candidate.failureStage)) +
                ",\"handleCloseAttempted\":" + (candidate.handleClose.attempted ? "true" : "false") +
                ",\"handleCloseSucceeded\":" +
                    (candidate.handleClose.attempted ? (candidate.handleClose.succeeded ? "true" : "false") : "null") +
                ",\"handleCloseWin32Error\":" +
                    NullableUnsigned(candidate.handleClose.attempted, candidate.handleClose.rawWin32Error) + "}", observation);
}
[[nodiscard]] std::string P2CaseJson(const P2Manifest& manifest, const P2CaseObservation& item,
                                     const ArtifactKind artifact, const P2RunObservation& observation) {
  return P2Base(manifest, artifact, item.manifestCase.caseId, "WIN-ENUM-01", "case-result", item.supportState,
                item.reasonCode.empty() ? ToString(item.error.family) : std::string_view(item.reasonCode),
                "{\"caseId\":" + JsonQuote(item.manifestCase.caseId) +
                ",\"directoryComponent\":" + JsonQuote(item.manifestCase.directoryComponent) +
                ",\"directoryIdentity\":" + (item.directory.identity.success ? FileIdentityJson(item.directory.identity.first) : "null") +
                ",\"explicitEnd\":" + (item.explicitEnd ? "true" : "false") +
                ",\"manifestMatches\":" + (item.manifestMatches ? "true" : "false") +
                ",\"observationSucceeded\":" + (item.observationSucceeded ? "true" : "false") + "}", observation);
}

[[nodiscard]] std::string P2EnvironmentJson(const P2Manifest& manifest, const P2RunObservation& observation) {
  return "{\"schemaVersion\":\"palguard.p2.evidence/1\",\"artifactName\":\"environment.json\",\"runId\":" +
         JsonQuote(manifest.runId) + ",\"caseId\":\"P2-RUN\",\"evidenceId\":\"P2-RUN\",\"phase\":\"P2\",\"operation\":\"environment\",\"environmentTupleId\":" +
         JsonQuote(manifest.environmentTupleId) + ",\"rootIdentity\":" +
         (observation.root.identity.success ? FileIdentityJson(observation.root.identity.first) : "null") +
         ",\"supportState\":" + JsonQuote(ToString(observation.supportState)) +
         ",\"reasonCode\":" + JsonQuote(ToString(observation.error.family)) +
         ",\"cleanupState\":" + P2CleanupJson(observation) + "}";
}

[[nodiscard]] std::string P2PendingJson(const P2Manifest& manifest, const P2RunObservation& observation,
                                        const ArtifactKind artifact, const std::string_view operation,
                                        const std::string_view reason) {
  return "{\"schemaVersion\":\"palguard.p2.evidence/1\",\"artifactName\":" + JsonQuote(ArtifactNameUtf8(artifact)) +
         ",\"runId\":" + JsonQuote(manifest.runId) + ",\"caseId\":\"P2-RUN\",\"evidenceId\":\"P2-RUN\",\"phase\":\"P2\",\"operation\":" +
         JsonQuote(operation) + ",\"supportState\":" + JsonQuote(ToString(observation.supportState)) +
         ",\"reasonCode\":" + JsonQuote(reason) + ",\"cleanupState\":" + P2CleanupJson(observation) + "}";
}

[[nodiscard]] std::string P2SummaryJson(const P2Manifest& manifest, const P2RunObservation& observation,
                                         const std::vector<ArtifactWriteResult>& artifacts) {
  std::string out = "{\"schemaVersion\":\"palguard.p2.run-summary/1\",\"artifactName\":\"run-summary.json\",\"runId\":" +
                    JsonQuote(manifest.runId) + ",\"phase\":\"P2\",\"executionSuccess\":false,\"allCasesSupported\":false,\"supportState\":" +
                    JsonQuote(ToString(observation.supportState)) + ",\"cleanupState\":" + P2CleanupJson(observation) +
                    ",\"hostState\":\"OBSERVER_HANDLES_CLOSED\",\"reasonCode\":" + JsonQuote(ToString(observation.error.family)) +
                    ",\"artifacts\":[";
  for (std::size_t index = 0U; index < artifacts.size(); ++index) {
    if (index != 0U) out.push_back(',');
    const ArtifactWriteResult& artifact = artifacts[index];
    out += "{\"artifactName\":" + JsonQuote(ArtifactNameUtf8(artifact.kind)) +
           ",\"sha256\":" + JsonQuote(HexDigest(artifact.hash.digest)) +
           ",\"bytes\":" + std::to_string(artifact.bytesWritten) +
           ",\"closeSucceeded\":" + (artifact.success ? "true" : "false") + "}";
  }
  return out + "]}";
}

[[nodiscard]] std::string P2Payload(const P2Manifest& manifest, const P2RunObservation& observation,
                                    const ArtifactKind artifact, const std::vector<ArtifactWriteResult>& artifacts) {
  if (artifact == ArtifactKind::RunManifest) return manifest.validatedPayload;
  if (artifact == ArtifactKind::Environment) return P2EnvironmentJson(manifest, observation);
  if (artifact == ArtifactKind::PrimitiveResults || artifact == ArtifactKind::HandleIdentity || artifact == ArtifactKind::Errors) {
    std::string out;
    for (const P2CaseObservation& item : observation.cases) {
      if (artifact == ArtifactKind::PrimitiveResults) {
        for (const P2EnumerationCall& call : item.calls) out += P2CallJson(manifest, call, artifact, observation) + "\n";
      } else if (artifact == ArtifactKind::HandleIdentity) {
        for (const P2CandidateObservation& candidate : item.candidates) out += P2CandidateJson(manifest, candidate, artifact, observation) + "\n";
      } else if (item.supportState != SupportState::Supported || item.error.family != ErrorFamily::HostStateUnknown) {
        out += P2CaseJson(manifest, item, artifact, observation) + "\n";
      }
    }
    if (out.empty() && !observation.cases.empty()) out = P2CaseJson(manifest, observation.cases.front(), artifact, observation) + "\n";
    return out;
  }
  if (artifact == ArtifactKind::CleanupResult) return P2PendingJson(manifest, observation, artifact, "observer-handle-cleanup", "OBSERVER_HANDLES_CLOSED");
  if (artifact == ArtifactKind::Leftovers) return P2PendingJson(manifest, observation, artifact, "controller-leftovers-pending", "CLEANUP_PENDING");
  if (artifact == ArtifactKind::RecoveryResult) return P2PendingJson(manifest, observation, artifact, "controller-recovery-pending", "RECOVERY_PENDING");
  return P2SummaryJson(manifest, observation, artifacts);
}

}  // namespace

EvidenceBundleResult WriteP2EvidenceBundle(const P2Manifest& manifest, P2RunObservation& observation) noexcept {
  EvidenceBundleResult result;
  constexpr std::array<ArtifactKind, 9> kinds{ArtifactKind::RunManifest, ArtifactKind::Environment,
      ArtifactKind::PrimitiveResults, ArtifactKind::HandleIdentity, ArtifactKind::Errors,
      ArtifactKind::CleanupResult, ArtifactKind::Leftovers, ArtifactKind::RecoveryResult, ArtifactKind::RunSummary};
  std::array<WinHandle, 9> handles{};
  if (!observation.evidenceSink.success || !observation.evidenceSink.handle.valid()) {
    result.error = MakeInputError(ErrorFamily::BoundaryRejected);
    return result;
  }
  try {
    result.artifacts.reserve(kinds.size());
    for (std::size_t index = 0U; index < kinds.size(); ++index) {
      OperationError error;
      if (!OpenArtifactRelative(observation.evidenceSink.handle, kinds[index], handles[index], error)) {
        result.error = error;
        CloseAll(handles, result.error);
        return result;
      }
    }
    if (!observation.evidenceSink.handle.Close()) {
      result.error = MakeWin32Error(observation.evidenceSink.handle.close_result().rawWin32Error);
      result.error.family = ErrorFamily::CleanupFailed;
      CloseAll(handles, result.error);
      return result;
    }
    std::uint64_t total = 0U;
    for (std::size_t index = 0U; index < 8U; ++index) {
      const std::string payload = P2Payload(manifest, observation, kinds[index], result.artifacts);
      const ArtifactWriteResult artifact = WriteOpenedArtifact(handles[index], kinds[index], payload, total);
      result.artifacts.push_back(artifact);
      if (!artifact.success) {
        result.error = artifact.error;
        CloseAll(handles, result.error);
        return result;
      }
    }
    const std::string summary = P2SummaryJson(manifest, observation, result.artifacts);
    const ArtifactWriteResult artifact = WriteOpenedArtifact(handles[8], ArtifactKind::RunSummary, summary, total);
    result.artifacts.push_back(artifact);
    result.totalBytes = total;
    result.success = artifact.success;
    result.error.supportState = result.success ? SupportState::Supported : SupportState::Failed;
    result.error.family = result.success ? ErrorFamily::HostStateUnknown : ErrorFamily::ArtifactIncomplete;
    return result;
  } catch (...) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    CloseAll(handles, result.error);
    return result;
  }
}
}  // namespace palguard::p0
