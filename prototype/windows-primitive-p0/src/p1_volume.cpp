#include "p1_volume.hpp"
#include <array>
#include "p0_identity.hpp"

namespace palguard::p0 {
namespace {
std::string NarrowDiagnostic(const wchar_t* value) {
  std::string out;
  if (value==nullptr) return out;
  for (;*value!=L'\0';++value) out.push_back(*value<=0x7f?static_cast<char>(*value):'?');
  return out;
}
void SetPrimary(P1VolumeObservation& out,const DWORD code) noexcept {
  if (out.error.hasRawWin32Error) return;
  out.error=MakeWin32Error(code);
}
}
P1VolumeObservation ObserveP1LocalVolume(const WinHandle& root,const std::wstring& fixedRootPath) noexcept {
  P1VolumeObservation out;out.attempted=true;
  if (!root.valid()||fixedRootPath.empty()) {out.error=MakeInputError(ErrorFamily::InputInvalid);out.supportState=out.error.supportState;return out;}
  const IdentityQueryResult id=QueryFileIdInfo(root.get());
  if (!id.success) {out.error=id.error;out.supportState=id.error.supportState;return out;}
  out.rootFileIdentity=id.identity;out.hasRootFileIdentity=true;
  std::array<wchar_t,32768> volumePath{};
  if (!GetVolumePathNameW(fixedRootPath.c_str(),volumePath.data(),static_cast<DWORD>(volumePath.size()))) {
    out.getVolumePathNameError=GetLastError();out.hasGetVolumePathNameError=true;SetPrimary(out,out.getVolumePathNameError);
  } else out.volumePath=NarrowDiagnostic(volumePath.data());
  std::array<wchar_t,64> guid{};
  if (!out.volumePath.empty() && !GetVolumeNameForVolumeMountPointW(volumePath.data(),guid.data(),static_cast<DWORD>(guid.size()))) {
    out.getVolumeNameError=GetLastError();out.hasGetVolumeNameError=true;
  } else if (!out.volumePath.empty()) out.volumeGuidPath=NarrowDiagnostic(guid.data());
  if (!out.volumeGuidPath.empty()) {
    std::array<wchar_t,32768> names{};DWORD required=0;
    if (!GetVolumePathNamesForVolumeNameW(guid.data(),names.data(),static_cast<DWORD>(names.size()),&required)) {
      out.getVolumePathNamesError=GetLastError();out.hasGetVolumePathNamesError=true;
    } else {
      const wchar_t* cursor=names.data();while (*cursor!=L'\0') {out.volumePathNames.push_back(NarrowDiagnostic(cursor));cursor+=std::char_traits<wchar_t>::length(cursor)+1U;}
    }
  }
  std::array<wchar_t,256> fs{};
  DWORD volumeSerial=0, maximumComponentLength=0, fileSystemFlags=0;
  if (!GetVolumeInformationByHandleW(root.get(),nullptr,0,&volumeSerial,&maximumComponentLength,
                                      &fileSystemFlags,fs.data(),static_cast<DWORD>(fs.size()))) {
    out.getVolumeInformationError=GetLastError();out.hasGetVolumeInformationError=true;SetPrimary(out,out.getVolumeInformationError);
  } else { out.volumeSerialNumber32=volumeSerial; out.maximumComponentLength=maximumComponentLength;
    out.fileSystemFlags=fileSystemFlags; out.fileSystemName=NarrowDiagnostic(fs.data()); }
  std::array<wchar_t,32768> finalPath{};
  const DWORD finalLength=GetFinalPathNameByHandleW(root.get(),finalPath.data(),static_cast<DWORD>(finalPath.size()),FILE_NAME_NORMALIZED|VOLUME_NAME_DOS);
  if (finalLength==0U||finalLength>=finalPath.size()) {out.getFinalPathError=GetLastError();out.hasGetFinalPathError=true;}
  else out.finalPathDiagnostic=NarrowDiagnostic(finalPath.data());
  if (out.hasGetVolumePathNameError||out.hasGetVolumeInformationError) {out.supportState=SupportState::Failed;if(!out.error.hasRawWin32Error)out.error=MakeInputError(ErrorFamily::UnexpectedWin32Error);return out;}
  if (out.volumeGuidPath.empty()||out.hasGetVolumePathNamesError) {out.supportState=SupportState::Unsupported;out.error.supportState=SupportState::Unsupported;out.error.family=ErrorFamily::CapabilityUnsupported;out.observedSuccess=true;return out;}
  out.supportState=SupportState::SupportedLocalBaseline;out.error.supportState=out.supportState;out.error.family=ErrorFamily::HostStateUnknown;out.observedSuccess=true;return out;
}
}  // namespace palguard::p0