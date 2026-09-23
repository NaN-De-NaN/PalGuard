#include "b1_protocol.hpp"

#include <cctype>
#include <limits>

namespace palguard::b1 {
namespace {

[[nodiscard]] bool IsValidRequestId(const std::string_view value) noexcept {
  if (value.empty() || value.size() > 128U) return false;
  for (const char character : value) {
    const bool alpha = (character >= 'A' && character <= 'Z') || (character >= 'a' && character <= 'z');
    const bool digit = character >= '0' && character <= '9';
    if (!alpha && !digit && character != '.' && character != '_' && character != ':' && character != '-') return false;
  }
  return true;
}

class FixedRequestParser final {
 public:
  explicit FixedRequestParser(const std::string_view input) : input_(input) {}

  bool Parse(Request& request) noexcept {
    SkipWhitespace();
    if (!Consume('{')) return false;
    bool protocolSeen = false;
    bool requestIdSeen = false;
    bool operationSeen = false;
    bool candidateSeen = false;
    SkipWhitespace();
    if (Consume('}')) return false;
    for (;;) {
      std::string key;
      if (!ParseString(key)) return false;
      SkipWhitespace();
      if (!Consume(':')) return false;
      if (key == "protocolVersion") {
        if (protocolSeen || !ParseUnsigned(request.protocolVersion)) return false;
        protocolSeen = true;
      } else if (key == "requestId") {
        if (requestIdSeen || !ParseString(request.requestId)) return false;
        requestIdSeen = true;
      } else if (key == "operation") {
        if (operationSeen || !ParseString(request.operation)) return false;
        operationSeen = true;
      } else if (key == "candidateRoot") {
        if (candidateSeen || !ParseString(request.candidateRoot, 32768U, true)) return false;
        candidateSeen = true;
      } else {
        return false;
      }
      SkipWhitespace();
      if (Consume('}')) break;
      if (!Consume(',')) return false;
      SkipWhitespace();
    }
    SkipWhitespace();
    return position_ == input_.size() && protocolSeen && requestIdSeen && operationSeen &&
           IsValidRequestId(request.requestId) &&
           (((request.operation == kObservePalworldRootOperation ||
              request.operation == kObservePalworldWorkshopOperation ||
              request.operation == kObservePalworldUe4ssRuntimeOperation) && candidateSeen && !request.candidateRoot.empty()) ||
            ((request.operation == kObserveDirectoryOperation ||
              request.operation == kObserveHostTupleOperation ||
              request.operation == kObserveWindowsRootOperation) && !candidateSeen));
  }

 private:
  void SkipWhitespace() noexcept {
    while (position_ < input_.size() && (input_[position_] == ' ' || input_[position_] == '\t' ||
                                         input_[position_] == '\r' || input_[position_] == '\n')) {
      ++position_;
    }
  }

  bool Consume(const char expected) noexcept {
    if (position_ >= input_.size() || input_[position_] != expected) return false;
    ++position_;
    return true;
  }

  bool ParseString(std::string& value, const std::size_t maximum = 128U,
                   const bool allowEscapedBackslash = false) noexcept {
    value.clear();
    if (!Consume('"')) return false;
    while (position_ < input_.size()) {
      const unsigned char character = static_cast<unsigned char>(input_[position_++]);
      if (character == '"') return !value.empty() && value.size() <= maximum;
      if (character == '\\') {
        if (!allowEscapedBackslash || position_ >= input_.size() || input_[position_] != '\\') return false;
        ++position_;
        value.push_back('\\');
        if (value.size() > maximum) return false;
        continue;
      }
      if (character < 0x20U || character >= 0x80U) return false;
      value.push_back(static_cast<char>(character));
      if (value.size() > maximum) return false;
    }
    return false;
  }

  bool ParseUnsigned(std::uint32_t& value) noexcept {
    SkipWhitespace();
    if (position_ >= input_.size() || input_[position_] < '0' || input_[position_] > '9') return false;
    if (input_[position_] == '0' && position_ + 1U < input_.size() &&
        input_[position_ + 1U] >= '0' && input_[position_ + 1U] <= '9') return false;
    std::uint64_t parsed = 0U;
    while (position_ < input_.size() && input_[position_] >= '0' && input_[position_] <= '9') {
      parsed = parsed * 10U + static_cast<unsigned>(input_[position_] - '0');
      if (parsed > std::numeric_limits<std::uint32_t>::max()) return false;
      ++position_;
    }
    value = static_cast<std::uint32_t>(parsed);
    return true;
  }

  std::string_view input_;
  std::size_t position_ = 0U;

};

}  // namespace

std::string_view ErrorCodeName(const ErrorCode code) noexcept {
  switch (code) {
    case ErrorCode::InvalidRequest: return "INVALID_REQUEST";
    case ErrorCode::RequestTooLarge: return "REQUEST_TOO_LARGE";
    case ErrorCode::UnsupportedProtocol: return "UNSUPPORTED_PROTOCOL";
    case ErrorCode::UnsupportedOperation: return "UNSUPPORTED_OPERATION";
    case ErrorCode::InvalidRootContext: return "INVALID_ROOT_CONTEXT";
    case ErrorCode::RootObservationFailed: return "ROOT_OBSERVATION_FAILED";
    case ErrorCode::EnumerationFailed: return "ENUMERATION_FAILED";
    case ErrorCode::EnumerationLimitExceeded: return "ENUMERATION_LIMIT_EXCEEDED";
    case ErrorCode::NativeObservationFailed: return "NATIVE_OBSERVATION_FAILED";
    case ErrorCode::ResponseLimitExceeded: return "RESPONSE_LIMIT_EXCEEDED";
    case ErrorCode::InternalProtocolError: return "INTERNAL_PROTOCOL_ERROR";
    case ErrorCode::NativeVersionApiFailed: return "NATIVE_VERSION_API_FAILED";
    case ErrorCode::NativeArchitectureApiFailed: return "NATIVE_ARCHITECTURE_API_FAILED";
    case ErrorCode::HostTupleUnsupported: return "HOST_TUPLE_UNSUPPORTED";
    case ErrorCode::TargetChangedDuringScan: return "TARGET_CHANGED_DURING_SCAN";
    case ErrorCode::RequiredObjectMissing: return "REQUIRED_OBJECT_MISSING";
    case ErrorCode::WrongObjectKind: return "WRONG_OBJECT_KIND";
    case ErrorCode::ReparseRejected: return "REPARSE_REJECTED";
    case ErrorCode::UnsupportedFilesystem: return "UNSUPPORTED_FILESYSTEM";
    case ErrorCode::UnsupportedVolumeType: return "UNSUPPORTED_VOLUME_TYPE";
    case ErrorCode::CaseSensitiveStateRejected: return "CASE_SENSITIVE_STATE_REJECTED";
    case ErrorCode::CaseSensitiveStateUnknown: return "CASE_SENSITIVE_STATE_UNKNOWN";
    case ErrorCode::IdentityMismatch: return "IDENTITY_MISMATCH";
    case ErrorCode::VolumeMismatch: return "VOLUME_MISMATCH";
    case ErrorCode::FinalNameCorrelationFailed: return "FINAL_NAME_CORRELATION_FAILED";
    case ErrorCode::ContradictionPresent: return "CONTRADICTION_PRESENT";
    case ErrorCode::ContradictionQueryFailed: return "CONTRADICTION_QUERY_FAILED";
    case ErrorCode::InitialConfirmationDrift: return "INITIAL_CONFIRMATION_DRIFT";
    case ErrorCode::FixtureContextInvalid: return "FIXTURE_CONTEXT_INVALID";
    case ErrorCode::NativeApiFailure: return "NATIVE_API_FAILURE";
  }
  return "INTERNAL_PROTOCOL_ERROR";
}

bool ParseRequest(const std::string_view input, Request& request, ErrorCode& error) noexcept {
  request = {};
  error = ErrorCode::InvalidRequest;
  FixedRequestParser parser(input);
  if (!parser.Parse(request)) {
    if (request.protocolVersion != 0U && request.protocolVersion != kProtocolVersion) {
      error = ErrorCode::UnsupportedProtocol;
    } else if (!request.operation.empty() && request.operation != kObserveDirectoryOperation &&
               request.operation != kObserveHostTupleOperation &&
               request.operation != kObserveWindowsRootOperation &&
               request.operation != kObservePalworldRootOperation &&
               request.operation != kObservePalworldWorkshopOperation &&
               request.operation != kObservePalworldUe4ssRuntimeOperation) {
      error = ErrorCode::UnsupportedOperation;
    }
    return false;
  }
  if (request.protocolVersion != kProtocolVersion) {
    error = ErrorCode::UnsupportedProtocol;
    return false;
  }
  return true;
}

std::string EscapeJsonString(const std::string_view value) noexcept {
  std::string result;
  result.reserve(value.size() + 2U);
  for (const unsigned char character : value) {
    if (character == '"' || character == '\\') {
      result.push_back('\\');
      result.push_back(static_cast<char>(character));
    } else if (character < 0x20U) {
      return {};
    } else {
      result.push_back(static_cast<char>(character));
    }
  }
  return result;
}

std::string MakeErrorResponse(const Request& request, const ErrorCode code) noexcept {
  const std::string requestId = EscapeJsonString(request.requestId);
  if (!request.requestId.empty() && !IsValidRequestId(request.requestId)) {
    return R"({"protocolVersion":1,"requestId":"","operation":"observe-directory","status":"error","complete":false,"error":{"code":"INVALID_REQUEST"}})";
  }
  const std::string_view operation = request.operation == kObserveHostTupleOperation
                                         ? kObserveHostTupleOperation
                                         : request.operation == kObserveWindowsRootOperation
                                             ? kObserveWindowsRootOperation
                                             : request.operation == kObservePalworldRootOperation
                                                 ? kObservePalworldRootOperation
                                             : request.operation == kObservePalworldWorkshopOperation
                                                 ? kObservePalworldWorkshopOperation
                                                 : request.operation == kObservePalworldUe4ssRuntimeOperation
                                                     ? kObservePalworldUe4ssRuntimeOperation
                                                     : kObserveDirectoryOperation;
  std::string response = R"({"protocolVersion":1,"requestId":")";
  response += requestId;
  response += R"(","operation":")";
  response += operation;
  response += R"(","status":"error","complete":false,"error":{"code":")";
  response += ErrorCodeName(code);
  response += R"("}})";
  return response;
}

}  // namespace palguard::b1
