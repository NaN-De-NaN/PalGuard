#pragma once

#include <cstdint>
#include <string>
#include <string_view>

namespace palguard::b1 {

inline constexpr std::uint32_t kProtocolVersion = 1U;
inline constexpr std::size_t kMaxRequestBytes = 64U * 1024U;
inline constexpr std::size_t kMaxResponseBytes = 1024U * 1024U;
inline constexpr std::size_t kMaxEntries = 128U;

struct Request final {
  std::uint32_t protocolVersion = 0U;
  std::string requestId;
  std::string operation;
  std::string candidateRoot;
};

enum class ErrorCode {
  InvalidRequest,
  RequestTooLarge,
  UnsupportedProtocol,
  UnsupportedOperation,
  InvalidRootContext,
  RootObservationFailed,
  EnumerationFailed,
  EnumerationLimitExceeded,
  NativeObservationFailed,
  ResponseLimitExceeded,
  InternalProtocolError,
  NativeVersionApiFailed,
  NativeArchitectureApiFailed,
  HostTupleUnsupported,
  TargetChangedDuringScan,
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
  FixtureContextInvalid,
  NativeApiFailure,
};

inline constexpr std::string_view kObserveDirectoryOperation = "observe-directory";
inline constexpr std::string_view kObserveHostTupleOperation = "observe-host-tuple";
inline constexpr std::string_view kObserveWindowsRootOperation = "observe-windows-root";
inline constexpr std::string_view kObservePalworldRootOperation = "observe-palworld-root";
inline constexpr std::string_view kObservePalworldWorkshopOperation = "observe-palworld-workshop";
inline constexpr std::string_view kObservePalworldUe4ssRuntimeOperation = "observe-palworld-ue4ss-runtime";

[[nodiscard]] std::string_view ErrorCodeName(ErrorCode code) noexcept;
[[nodiscard]] bool ParseRequest(std::string_view input, Request& request, ErrorCode& error) noexcept;
[[nodiscard]] std::string MakeErrorResponse(const Request& request, ErrorCode code) noexcept;
[[nodiscard]] std::string EscapeJsonString(std::string_view value) noexcept;

}  // namespace palguard::b1
