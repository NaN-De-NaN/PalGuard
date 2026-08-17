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
};

[[nodiscard]] std::string_view ErrorCodeName(ErrorCode code) noexcept;
[[nodiscard]] bool ParseRequest(std::string_view input, Request& request, ErrorCode& error) noexcept;
[[nodiscard]] std::string MakeErrorResponse(const Request& request, ErrorCode code) noexcept;
[[nodiscard]] std::string EscapeJsonString(std::string_view value) noexcept;

}  // namespace palguard::b1
