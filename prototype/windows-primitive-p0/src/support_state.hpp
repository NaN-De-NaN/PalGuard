#pragma once

#include <cstdint>
#include <string_view>

namespace palguard::p0 {

enum class SupportState {
  Supported,
  SupportedLocalBaseline,
  BlockedPrivilege,
  BlockedSetup,
  Rejected,
  Unsupported,
  Unverified,
  Failed,
};

enum class ErrorFamily {
  InputInvalid,
  BoundaryRejected,
  RootIdentityMismatch,
  ObjectTypeRejected,
  CapabilityUnsupported,
  AccessDenied,
  SharingViolation,
  EntryNotFound,
  ObservationLimitExceeded,
  UnexpectedNtStatus,
  UnexpectedWin32Error,
  ArtifactIncomplete,
  HandleCloseFailed,
  CleanupFailed,
  LeftoverDetected,
  HostStateUnknown,
};

struct OperationError {
  SupportState supportState = SupportState::Unverified;
  ErrorFamily family = ErrorFamily::HostStateUnknown;
  std::uint32_t rawWin32Error = 0;
  std::int32_t rawNtStatus = 0;
  bool hasRawWin32Error = false;
  bool hasRawNtStatus = false;
  std::uint32_t cleanupWin32Error = 0;
  std::int32_t cleanupNtStatus = 0;
  bool hasCleanupWin32Error = false;
  bool hasCleanupNtStatus = false;
};

constexpr std::string_view ToString(const SupportState value) noexcept {
  switch (value) {
    case SupportState::Supported:
      return "SUPPORTED";
    case SupportState::SupportedLocalBaseline:
      return "SUPPORTED_LOCAL_BASELINE";
    case SupportState::BlockedPrivilege:
      return "BLOCKED_PRIVILEGE";
    case SupportState::BlockedSetup:
      return "BLOCKED_SETUP";
    case SupportState::Rejected:
      return "REJECTED";
    case SupportState::Unsupported:
      return "UNSUPPORTED";
    case SupportState::Unverified:
      return "UNVERIFIED";
    case SupportState::Failed:
      return "FAILED";
  }
  return "FAILED";
}

constexpr std::string_view ToString(const ErrorFamily value) noexcept {
  switch (value) {
    case ErrorFamily::InputInvalid:
      return "INPUT_INVALID";
    case ErrorFamily::BoundaryRejected:
      return "BOUNDARY_REJECTED";
    case ErrorFamily::RootIdentityMismatch:
      return "ROOT_IDENTITY_MISMATCH";
    case ErrorFamily::ObjectTypeRejected:
      return "OBJECT_TYPE_REJECTED";
    case ErrorFamily::CapabilityUnsupported:
      return "CAPABILITY_UNSUPPORTED";
    case ErrorFamily::AccessDenied:
      return "ACCESS_DENIED";
    case ErrorFamily::SharingViolation:
      return "SHARING_VIOLATION";
    case ErrorFamily::EntryNotFound:
      return "ENTRY_NOT_FOUND";
    case ErrorFamily::ObservationLimitExceeded:
      return "OBSERVATION_LIMIT_EXCEEDED";
    case ErrorFamily::UnexpectedNtStatus:
      return "UNEXPECTED_NTSTATUS";
    case ErrorFamily::UnexpectedWin32Error:
      return "UNEXPECTED_WIN32_ERROR";
    case ErrorFamily::ArtifactIncomplete:
      return "ARTIFACT_INCOMPLETE";
    case ErrorFamily::HandleCloseFailed:
      return "HANDLE_CLOSE_FAILED";
    case ErrorFamily::CleanupFailed:
      return "CLEANUP_FAILED";
    case ErrorFamily::LeftoverDetected:
      return "LEFTOVER_DETECTED";
    case ErrorFamily::HostStateUnknown:
      return "HOST_STATE_UNKNOWN";
  }
  return "HOST_STATE_UNKNOWN";
}

constexpr ErrorFamily ClassifyWin32Error(const std::uint32_t error) noexcept {
  switch (error) {
    case 5U:  // ERROR_ACCESS_DENIED
      return ErrorFamily::AccessDenied;
    case 32U:  // ERROR_SHARING_VIOLATION
      return ErrorFamily::SharingViolation;
    case 2U:  // ERROR_FILE_NOT_FOUND
    case 3U:  // ERROR_PATH_NOT_FOUND
      return ErrorFamily::EntryNotFound;
    default:
      return ErrorFamily::UnexpectedWin32Error;
  }
}

inline OperationError MakeInputError(const ErrorFamily family) noexcept {
  return OperationError{SupportState::Rejected, family};
}

inline OperationError MakeWin32Error(const std::uint32_t error) noexcept {
  OperationError result;
  result.supportState = SupportState::Failed;
  result.family = ClassifyWin32Error(error);
  result.rawWin32Error = error;
  result.hasRawWin32Error = true;
  return result;
}

inline OperationError MakeNtStatusError(const std::int32_t status) noexcept {
  OperationError result;
  result.supportState = SupportState::Failed;
  result.family = ErrorFamily::UnexpectedNtStatus;
  result.rawNtStatus = status;
  result.hasRawNtStatus = true;
  return result;
}

}  // namespace palguard::p0
