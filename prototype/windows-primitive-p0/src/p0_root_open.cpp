#include "p0_root_open.hpp"

#include <limits>

#include <winternl.h>

namespace palguard::p0 {

namespace {

void CloseAfterFailure(WinHandle& handle, OperationError& error) noexcept {
  if (handle.valid() && !handle.Close()) {
    error.supportState = SupportState::Failed;
    error.cleanupWin32Error = handle.close_result().rawWin32Error;
    error.hasCleanupWin32Error = true;
  }
}

bool IsAcceptedRoot(const TagObservation& tag,
                    const IdentityPairResult& identity,
                    const FileIdentity& expected) noexcept {
  return tag.success && (tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U &&
         (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) == 0U && tag.reparseTag == 0U &&
         identity.success && identity.identical && IdentitiesEqual(identity.first, expected);
}

}  // namespace

RootOpenResult OpenRootBootstrap(const std::wstring& rootPath,
                                 const FileIdentity& expectedIdentity) noexcept {
  RootOpenResult result;
  const HANDLE rawHandle = CreateFileW(rootPath.c_str(),
                                       profile::kRootBootstrapDesiredAccess,
                                       profile::kRootBootstrapShareMode,
                                       nullptr,
                                       profile::kRootBootstrapCreationDisposition,
                                       profile::kRootBootstrapFlags,
                                       nullptr);
  if (rawHandle == INVALID_HANDLE_VALUE) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    return result;
  }

  result.handle = WinHandle(rawHandle);
  result.tag = QueryTagInfo(result.handle.get());
  if (!result.tag.success) {
    result.error = result.tag.error;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  result.identity = QueryFileIdInfoTwice(result.handle.get());
  if (!result.identity.success) {
    result.error = result.identity.error;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  if (!IsAcceptedRoot(result.tag, result.identity, expectedIdentity)) {
    result.error.supportState = SupportState::Rejected;
    result.error.family = (result.tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0U
                              ? ErrorFamily::ObjectTypeRejected
                              : ErrorFamily::RootIdentityMismatch;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

ChildOpenResult OpenChildRelative(const WinHandle& retainedRoot,
                                  const std::wstring_view validatedChildComponent,
                                  const std::string_view expectedObjectKind) noexcept {
  ChildOpenResult result;
  if (!retainedRoot.valid() || validatedChildComponent.empty() ||
      validatedChildComponent.size() > (std::numeric_limits<USHORT>::max() / sizeof(wchar_t)) ||
      (expectedObjectKind != "file" && expectedObjectKind != "directory")) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }

  UNICODE_STRING childName{};
  childName.Buffer = const_cast<PWSTR>(validatedChildComponent.data());
  childName.Length = static_cast<USHORT>(validatedChildComponent.size() * sizeof(wchar_t));
  childName.MaximumLength = childName.Length;

  OBJECT_ATTRIBUTES objectAttributes{};
  objectAttributes.Length = sizeof(objectAttributes);
  objectAttributes.RootDirectory = retainedRoot.get();
  objectAttributes.Attributes = profile::kChildObjectAttributes;
  objectAttributes.ObjectName = &childName;

  IO_STATUS_BLOCK ioStatus{};
  HANDLE rawHandle = nullptr;
  const NTSTATUS status = NtCreateFile(&rawHandle,
                                       profile::kChildDesiredAccess,
                                       &objectAttributes,
                                       &ioStatus,
                                       nullptr,
                                       0,
                                       profile::kChildShareAccess,
                                       profile::kChildCreateDisposition,
                                       profile::kChildCreateOptions,
                                       nullptr,
                                       0);
  result.rawNtStatus = static_cast<std::int32_t>(status);
  result.rawIoStatus = static_cast<std::int32_t>(ioStatus.Status);
  if (status < 0) {
    result.displayWin32Error = RtlNtStatusToDosError(status);
    result.hasDisplayWin32Error = true;
    result.error = MakeNtStatusError(result.rawNtStatus);
    return result;
  }

  result.handle = WinHandle(rawHandle);
  if (!result.handle.valid()) {
    result.error = MakeInputError(ErrorFamily::HostStateUnknown);
    return result;
  }

  result.tag = QueryTagInfo(result.handle.get());
  if (!result.tag.success) {
    result.error = result.tag.error;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  result.identity = QueryFileIdInfoTwice(result.handle.get());
  if (!result.identity.success || !result.identity.identical) {
    result.error = result.identity.error;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  const bool isDirectory = (result.tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U;
  const bool expectedDirectory = expectedObjectKind == "directory";
  if ((result.tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U ||
      result.tag.reparseTag != 0U || isDirectory != expectedDirectory) {
    result.error.supportState = SupportState::Rejected;
    result.error.family = ErrorFamily::ObjectTypeRejected;
    CloseAfterFailure(result.handle, result.error);
    return result;
  }

  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

}  // namespace palguard::p0
