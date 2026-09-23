#pragma once

#include <cstdint>
#include <string>

namespace palguard::b5 {

enum class ErrorCode {
  RequiredObjectMissing,
  WrongObjectKind,
  ReparseRejected,
  UnsupportedFilesystem,
  UnsupportedVolumeType,
  CaseSensitiveStateRejected,
  CaseSensitiveStateUnknown,
  IdentityMismatch,
  VolumeMismatch,
  FinalNameCorrelationFailed,
  ContradictionPresent,
  ContradictionQueryFailed,
  InitialConfirmationDrift,
  TargetChangedDuringScan,
  EnumerationLimitExceeded,
  NativeApiFailure,
  FixtureContextInvalid,
  HostTupleUnsupported,
};

struct TrustedHostTuple final {
  std::uint32_t majorVersion = 0U;
  std::uint32_t minorVersion = 0U;
  std::uint32_t buildNumber = 0U;
  const char* productType = "unknown";
  const char* nativeMachine = "unknown";
};

[[nodiscard]] const char* ErrorCodeName(ErrorCode code) noexcept;

// The returned JSON fragment is the bounded success payload only.  It contains
// observation evidence and never contains an issuer context or authority.
[[nodiscard]] bool ObserveWindowsRoot(const TrustedHostTuple& host, std::string& payload,
                                      ErrorCode& error) noexcept;

// Observes one explicitly supplied DOS root using the same handle-bound B5
// invariants as the retained synthetic fixture operation. The caller owns the
// untrusted locator; this function never resolves it through a generic path API.
[[nodiscard]] bool ObservePalworldRoot(const TrustedHostTuple& host, const std::string& rootPath,
                                       std::string& payload, ErrorCode& error) noexcept;

// Derives and observes only the Palworld Workshop scope from the selected
// Palworld root. The caller supplies no external Workshop locator.
[[nodiscard]] bool ObservePalworldWorkshop(const TrustedHostTuple& host,
                                            const std::string& selectedRootPath,
                                            std::string& payload, ErrorCode& error) noexcept;

// Captures only UE4SS.dll paths from the fixed Palworld client process name.
// The paths are bounded, untrusted runtime evidence for backend correlation.
[[nodiscard]] bool ObservePalworldUe4ssRuntime(const TrustedHostTuple& host,
                                               const std::string& selectedRootPath,
                                               std::string& payload, ErrorCode& error) noexcept;

}  // namespace palguard::b5
