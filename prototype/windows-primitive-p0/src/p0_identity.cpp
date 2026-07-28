#include "p0_identity.hpp"

#include <algorithm>

namespace palguard::p0 {

TagObservation QueryTagInfo(const HANDLE handle) noexcept {
  TagObservation result;
  FILE_ATTRIBUTE_TAG_INFO info{};
  if (!GetFileInformationByHandleEx(handle, FileAttributeTagInfo, &info, sizeof(info))) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    return result;
  }

  result.success = true;
  result.fileAttributes = info.FileAttributes;
  result.reparseTag = info.ReparseTag;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

IdentityQueryResult QueryFileIdInfo(const HANDLE handle) noexcept {
  IdentityQueryResult result;
  FILE_ID_INFO info{};
  if (!GetFileInformationByHandleEx(handle, FileIdInfo, &info, sizeof(info))) {
    const DWORD error = GetLastError();
    result.error = MakeWin32Error(error);
    return result;
  }

  result.success = true;
  result.identity.volumeSerialNumber = info.VolumeSerialNumber;
  std::copy(std::begin(info.FileId.Identifier), std::end(info.FileId.Identifier), result.identity.fileId128.begin());
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

IdentityPairResult QueryFileIdInfoTwice(const HANDLE handle) noexcept {
  IdentityPairResult result;
  const IdentityQueryResult first = QueryFileIdInfo(handle);
  if (!first.success) {
    result.error = first.error;
    return result;
  }

  const IdentityQueryResult second = QueryFileIdInfo(handle);
  if (!second.success) {
    result.error = second.error;
    return result;
  }

  result.success = true;
  result.first = first.identity;
  result.second = second.identity;
  result.identical = IdentitiesEqual(result.first, result.second);
  if (!result.identical) {
    result.error.supportState = SupportState::Failed;
    result.error.family = ErrorFamily::RootIdentityMismatch;
  } else {
    result.error.supportState = SupportState::Supported;
    result.error.family = ErrorFamily::HostStateUnknown;
  }
  return result;
}

bool IdentitiesEqual(const FileIdentity& left, const FileIdentity& right) noexcept {
  return left.volumeSerialNumber == right.volumeSerialNumber && left.fileId128 == right.fileId128;
}

}  // namespace palguard::p0
