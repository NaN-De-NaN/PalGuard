#include "evidence.hpp"

#include <algorithm>
#include <array>
#include <string_view>
#include <utility>

#include <bcrypt.h>

#include "p0_root_open.hpp"

namespace palguard::p0 {

namespace {

constexpr std::size_t kDigestSize = 32U;
constexpr std::uint64_t kMaximumHashObjectBytes = 1'048'576ULL;
constexpr std::uint64_t kMaximumHashInputChunkBytes = 1'048'576ULL;
constexpr std::uint64_t kMaximumWriteChunkBytes = 65'536ULL;
constexpr LONG kStatusNotSupported = static_cast<LONG>(0xC00000BBU);
constexpr LONG kStatusNotFound = static_cast<LONG>(0xC0000225U);

[[nodiscard]] bool IsSuccess(const NTSTATUS status) noexcept { return status >= 0; }

[[nodiscard]] bool IsKnownUnsupported(const NTSTATUS status) noexcept {
  return status == kStatusNotSupported || status == kStatusNotFound;
}

void RecordCleanupStatus(OperationError& error, const NTSTATUS status) noexcept {
  error.cleanupNtStatus = static_cast<std::int32_t>(status);
  error.hasCleanupNtStatus = true;
  if (!IsSuccess(status)) {
    error.supportState = SupportState::Failed;
    error.family = ErrorFamily::CleanupFailed;
  }
}

[[nodiscard]] std::string JsonQuote(const std::string_view value) {
  std::string output;
  output.reserve(value.size() + 2U);
  output.push_back('"');
  for (const char character : value) {
    switch (character) {
      case '"':
        output += "\\\"";
        break;
      case '\\':
        output += "\\\\";
        break;
      case '\n':
        output += "\\n";
        break;
      case '\r':
        output += "\\r";
        break;
      case '\t':
        output += "\\t";
        break;
      default:
        output.push_back(character);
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

[[nodiscard]] std::string BaseRecord(const Manifest& manifest,
                                     const std::string_view operation,
                                     const std::string_view requestedOperation) {
  return "{\"schemaVersion\":\"palguard.p0.evidence/1\",\"runId\":" + JsonQuote(manifest.runId) +
         ",\"caseId\":null,\"evidenceId\":null,\"phase\":\"BUILD_ONLY\",\"timestamp\":null,"
         "\"monotonicSequence\":null,\"operation\":" + JsonQuote(operation) +
         ",\"requestedOperation\":" + JsonQuote(requestedOperation) +
         ",\"observedResult\":null,\"supportState\":\"UNVERIFIED\",\"rawWin32Error\":null,"
         "\"rawNtStatus\":null,\"handleIdentity\":null,\"volumeIdentity\":null,\"cleanupState\":null,"
         "\"toolchainTuple\":null,\"artifactHash\":null,\"reasonCodes\":{\"runtime\":\"NOT_EXECUTED\"}}\n";
}

[[nodiscard]] std::string BuildPayload(const Manifest& manifest, const ArtifactKind kind) {
  switch (kind) {
    case ArtifactKind::RunManifest:
      return "{\"schemaVersion\":" + JsonQuote(manifest.schemaVersion) + ",\"runId\":" +
             JsonQuote(manifest.runId) + ",\"labBoundaryId\":" + JsonQuote(manifest.labBoundaryId) +
             ",\"runtime\":\"UNVERIFIED\"}\n";
    case ArtifactKind::Environment:
      return "{\"schemaVersion\":\"palguard.p0.evidence/1\",\"runId\":" + JsonQuote(manifest.runId) +
             ",\"supportState\":\"UNVERIFIED\",\"reasonCode\":\"RUNTIME_NOT_EXECUTED\"}\n";
    case ArtifactKind::PrimitiveResults:
      return BaseRecord(manifest, "primitive", "root-bootstrap-and-child-open");
    case ArtifactKind::HandleIdentity:
      return BaseRecord(manifest, "identity", "same-handle-file-id-twice");
    case ArtifactKind::Errors:
      return BaseRecord(manifest, "error", "runtime-error-observation");
    case ArtifactKind::CleanupResult:
      return BaseRecord(manifest, "cleanup", "deterministic-close");
    case ArtifactKind::Leftovers:
      return BaseRecord(manifest, "leftovers", "evidence-sink-leftover-check");
    case ArtifactKind::RecoveryResult:
      return BaseRecord(manifest, "recovery", "failure-recovery-observation");
    case ArtifactKind::RunSummary:
      return "{\"schemaVersion\":\"palguard.p0.evidence/1\",\"runId\":" + JsonQuote(manifest.runId) +
             ",\"supportState\":\"UNVERIFIED\",\"reasonCode\":\"RUNTIME_NOT_EXECUTED\",\"artifacts\":[]}\n";
  }
  return {};
}

ArtifactWriteResult WriteArtifact(const Manifest& manifest,
                                  const ArtifactKind kind,
                                  const std::string_view payload,
                                  std::uint64_t& runTotal) noexcept {
  ArtifactWriteResult result;
  result.kind = kind;
  if (payload.empty() || payload.size() > kEvidenceArtifactMaximumBytes ||
      runTotal > kEvidenceRunMaximumBytes - payload.size()) {
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    return result;
  }

  result.hash = HashSha256(payload);
  if (!result.hash.success) {
    result.error = result.hash.error;
    return result;
  }

  const std::wstring artifactPath = manifest.evidencePath + L"\\" + ArtifactFileName(kind);
  const HANDLE rawHandle = CreateFileW(artifactPath.c_str(),
                                       profile::kEvidenceCreateNewDesiredAccess,
                                       profile::kEvidenceCreateNewShareMode,
                                       nullptr,
                                       profile::kEvidenceCreateNewCreationDisposition,
                                       profile::kEvidenceCreateNewFlags,
                                       nullptr);
  if (rawHandle == INVALID_HANDLE_VALUE) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    if (error == ERROR_FILE_EXISTS) {
      result.error.family = ErrorFamily::ArtifactIncomplete;
    }
    return result;
  }

  WinHandle artifactHandle(rawHandle);
  std::size_t offset = 0;
  while (offset < payload.size()) {
    const std::size_t remaining = payload.size() - offset;
    const DWORD requested = static_cast<DWORD>(std::min<std::uint64_t>(remaining, kMaximumWriteChunkBytes));
    DWORD written = 0;
    if (!WriteFile(artifactHandle.get(), payload.data() + offset, requested, &written, nullptr)) {
      const DWORD error = GetLastError();
      result.error = MakeWin32Error(error);
      result.error.family = ErrorFamily::ArtifactIncomplete;
      if (artifactHandle.valid() && !artifactHandle.Close()) {
        result.error.family = ErrorFamily::CleanupFailed;
        result.error.cleanupWin32Error = artifactHandle.close_result().rawWin32Error;
        result.error.hasCleanupWin32Error = true;
      }
      return result;
    }
    if (written != requested) {
      result.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
      if (artifactHandle.valid() && !artifactHandle.Close()) {
        result.error.family = ErrorFamily::CleanupFailed;
        result.error.cleanupWin32Error = artifactHandle.close_result().rawWin32Error;
        result.error.hasCleanupWin32Error = true;
      }
      return result;
    }
    offset += written;
  }

  if (!FlushFileBuffers(artifactHandle.get())) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    result.error.family = ErrorFamily::ArtifactIncomplete;
    if (artifactHandle.valid() && !artifactHandle.Close()) {
      result.error.family = ErrorFamily::CleanupFailed;
      result.error.cleanupWin32Error = artifactHandle.close_result().rawWin32Error;
      result.error.hasCleanupWin32Error = true;
    }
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

}  // namespace

const wchar_t* ArtifactFileName(const ArtifactKind kind) noexcept {
  switch (kind) {
    case ArtifactKind::RunManifest:
      return L"run-manifest.json";
    case ArtifactKind::Environment:
      return L"environment.json";
    case ArtifactKind::PrimitiveResults:
      return L"primitive-results.jsonl";
    case ArtifactKind::HandleIdentity:
      return L"handle-identity.jsonl";
    case ArtifactKind::Errors:
      return L"errors.jsonl";
    case ArtifactKind::CleanupResult:
      return L"cleanup-result.json";
    case ArtifactKind::Leftovers:
      return L"leftovers.json";
    case ArtifactKind::RecoveryResult:
      return L"recovery-result.json";
    case ArtifactKind::RunSummary:
      return L"run-summary.json";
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
                              chunk,
                              0);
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
    const NTSTATUS cleanupStatus = BCryptDestroyHash(hash);
    RecordCleanupStatus(primary, cleanupStatus);
    hash = nullptr;
  }
  std::fill(objectBuffer.begin(), objectBuffer.end(), static_cast<UCHAR>(0));
  std::vector<UCHAR>().swap(objectBuffer);
  if (algorithm != nullptr) {
    const NTSTATUS cleanupStatus = BCryptCloseAlgorithmProvider(algorithm, 0);
    RecordCleanupStatus(primary, cleanupStatus);
    algorithm = nullptr;
  }

  if (primaryFailure || primary.hasCleanupNtStatus && primary.cleanupNtStatus != 0) {
    result.error = primary;
    return result;
  }
  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

EvidenceBundleResult WriteEvidenceBundle(const Manifest& manifest) noexcept {
  EvidenceBundleResult result;
  constexpr std::array<ArtifactKind, 9> kinds{
      ArtifactKind::RunManifest, ArtifactKind::Environment, ArtifactKind::PrimitiveResults,
      ArtifactKind::HandleIdentity, ArtifactKind::Errors, ArtifactKind::CleanupResult,
      ArtifactKind::Leftovers, ArtifactKind::RecoveryResult, ArtifactKind::RunSummary};

  std::uint64_t runTotal = 0;
  for (const ArtifactKind kind : kinds) {
    const std::string payload = BuildPayload(manifest, kind);
    ArtifactWriteResult artifact = WriteArtifact(manifest, kind, payload, runTotal);
    result.artifacts.push_back(artifact);
    if (!artifact.success) {
      result.error = artifact.error;
      result.totalBytes = runTotal;
      return result;
    }
  }

  result.success = true;
  result.totalBytes = runTotal;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

}  // namespace palguard::p0
