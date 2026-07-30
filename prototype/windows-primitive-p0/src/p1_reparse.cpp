#include "p1_reparse.hpp"
#include <array>
#include <limits>
#include <winioctl.h>
#include <winternl.h>

namespace palguard::p0 {
namespace {
constexpr ULONG kOpenOptions=0x00200000UL|0x00000020UL;
constexpr ULONG kCaseInsensitive=0x00000040UL;
constexpr ULONG kDontReparse=0x00001000UL;
constexpr NTSTATUS kStatusReparseEncountered=static_cast<NTSTATUS>(0xC000050BU);
constexpr NTSTATUS kStatusNotSupported=static_cast<NTSTATUS>(0xC00000BBU);

void CloseStep(WinHandle& handle,P1ComponentObservation& step,OperationError& error) noexcept {
  if (!handle.valid()) return;
  if (!handle.Close()) {
    step.close=handle.close_result(); error.supportState=SupportState::Failed;
    error.cleanupWin32Error=step.close.rawWin32Error; error.hasCleanupWin32Error=true;
    if (error.family==ErrorFamily::HostStateUnknown) error.family=ErrorFamily::CleanupFailed;
  } else step.close=handle.close_result();
}

bool OpenOne(const WinHandle& parent,const std::string_view ascii,const bool dontReparse,
             P1ComponentObservation& step,WinHandle& handle,OperationError& error) noexcept {
  const std::wstring name=ToWideAscii(ascii);
  if (!parent.valid()||name.empty()||name.size()>std::numeric_limits<USHORT>::max()/sizeof(wchar_t)) {
    error=MakeInputError(ErrorFamily::InputInvalid); return false;
  }
  UNICODE_STRING unicode{}; unicode.Buffer=const_cast<PWSTR>(name.data());
  unicode.Length=static_cast<USHORT>(name.size()*sizeof(wchar_t)); unicode.MaximumLength=unicode.Length;
  OBJECT_ATTRIBUTES attributes{}; attributes.Length=sizeof(attributes); attributes.RootDirectory=parent.get();
  attributes.ObjectName=&unicode; attributes.Attributes=kCaseInsensitive|(dontReparse?kDontReparse:0U);
  IO_STATUS_BLOCK io{}; HANDLE raw=nullptr;
  const NTSTATUS status=NtCreateFile(&raw,FILE_READ_ATTRIBUTES|SYNCHRONIZE,&attributes,&io,nullptr,0,
      FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,1U,kOpenOptions,nullptr,0);
  if (dontReparse) {
    step.candidateAttempted=true;
    step.candidateNtStatus=static_cast<std::int32_t>(status);
    if (status==kStatusReparseEncountered) step.candidateDisposition=P1CandidateDisposition::RejectedReparse;
    else if (status==kStatusNotSupported) step.candidateDisposition=P1CandidateDisposition::Unsupported;
    else if (status<0) step.candidateDisposition=P1CandidateDisposition::Failed;
  }
  else {step.rawNtStatus=static_cast<std::int32_t>(status);step.rawIoStatus=static_cast<std::int32_t>(io.Status);}
  if (status<0) {
    const DWORD win32=RtlNtStatusToDosError(status); step.rawWin32Error=win32;step.hasRawWin32Error=true;
    error=MakeNtStatusError(static_cast<std::int32_t>(status));error.rawWin32Error=win32;error.hasRawWin32Error=true;
    if (status==kStatusNotSupported) {error.supportState=SupportState::Unsupported;error.family=ErrorFamily::CapabilityUnsupported;}
    return false;
  }
  handle=WinHandle(raw); step.opened=handle.valid();
  if (dontReparse) step.candidateDisposition=step.opened?P1CandidateDisposition::Accepted:P1CandidateDisposition::Failed;
  if (!step.opened) {error=MakeInputError(ErrorFamily::HostStateUnknown);return false;}
  return true;
}

bool ObserveOpened(WinHandle& handle,const P1ManifestCase& expected,P1ComponentObservation& step,
                   OperationError& error) noexcept {
  step.tag=QueryTagInfo(handle.get());
  if (!step.tag.success) {error=step.tag.error;return false;}
  const bool attrReparse=(step.tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U;
  if (attrReparse!=(step.tag.reparseTag!=0U)) {error=MakeInputError(ErrorFamily::ObjectTypeRejected);error.supportState=SupportState::Failed;return false;}
  step.identity=QueryFileIdInfoTwice(handle.get());
  if (!step.identity.success||!step.identity.identical) {error=step.identity.error;return false;}
  const bool expectedReparse=expected.expectedReparseTag!=0U;
  if (attrReparse!=expectedReparse || step.tag.reparseTag!=expected.expectedReparseTag) {
    error=MakeInputError(ErrorFamily::ObjectTypeRejected);error.supportState=SupportState::Failed;return false;
  }
  return true;
}


constexpr bool ValidUtf16Range(const std::uint16_t offset,const std::uint16_t length,
                     const std::uint32_t pathBufferOffset,const std::uint32_t returned,
                     const bool requireNonEmpty) noexcept {
  if ((offset%sizeof(wchar_t))!=0U||(length%sizeof(wchar_t))!=0U||
      (requireNonEmpty&&length==0U)||pathBufferOffset>returned) return false;
  const std::uint32_t capacity=returned-pathBufferOffset;
  const std::uint32_t relativeOffset=offset;
  const std::uint32_t byteLength=length;
  return relativeOffset<=capacity&&byteLength<=capacity-relativeOffset;
}
static_assert(ValidUtf16Range(0U,2U,20U,22U,true));
static_assert(!ValidUtf16Range(1U,2U,20U,24U,true));
static_assert(!ValidUtf16Range(0U,0U,20U,20U,true));
static_assert(!ValidUtf16Range(6U,2U,20U,24U,false));
static_assert(!ValidUtf16Range(2U,4U,20U,24U,false));
static_assert(!ValidUtf16Range(0U,2U,20U,19U,false));
bool ReadPayload(const HANDLE handle,const std::uint32_t expectedTag,P1ReparsePayloadObservation& out,
                 OperationError& error) noexcept {
  out.attempted=true; std::array<std::uint8_t,kP1MaximumReparseBytes> buffer{}; DWORD returned=0;
  if (!DeviceIoControl(handle,FSCTL_GET_REPARSE_POINT,nullptr,0,buffer.data(),static_cast<DWORD>(buffer.size()),&returned,nullptr)) {
    const DWORD code=GetLastError();out.rawWin32Error=code;out.hasRawWin32Error=true;error=MakeWin32Error(code);return false;
  }
  out.bytesReturned=returned;
  if (returned<8U||returned>buffer.size()) {error=MakeInputError(ErrorFamily::ObservationLimitExceeded);error.supportState=SupportState::Failed;return false;}
  const auto read16=[&](std::size_t offset){return static_cast<std::uint16_t>(buffer[offset]|(buffer[offset+1U]<<8U));};
  const auto read32=[&](std::size_t offset){return static_cast<std::uint32_t>(buffer[offset]|(buffer[offset+1U]<<8U)|(buffer[offset+2U]<<16U)|(buffer[offset+3U]<<24U));};
  out.payloadTag=read32(0);const std::uint16_t dataLength=read16(4);
  if (out.payloadTag!=expectedTag||static_cast<std::uint32_t>(dataLength)+8U!=returned) {
    error=MakeInputError(ErrorFamily::ObjectTypeRejected);error.supportState=SupportState::Failed;return false;
  }
  if (expectedTag==IO_REPARSE_TAG_SYMLINK) {
    constexpr std::uint32_t pathBufferOffset=20U;
    constexpr std::uint32_t relativeFlag=1U;
    if (returned<pathBufferOffset) {error=MakeInputError(ErrorFamily::ObservationLimitExceeded);error.supportState=SupportState::Failed;return false;}
    const std::uint16_t substituteOffset=read16(8),substituteLength=read16(10);
    const std::uint16_t printOffset=read16(12),printLength=read16(14);
    const std::uint32_t flags=read32(16);
    if (!ValidUtf16Range(substituteOffset,substituteLength,pathBufferOffset,returned,true)||
        !ValidUtf16Range(printOffset,printLength,pathBufferOffset,returned,false)||
        (flags!=0U&&flags!=relativeFlag)) {
      error=MakeInputError(ErrorFamily::ObservationLimitExceeded);error.supportState=SupportState::Failed;return false;
    }
  } else if (expectedTag==IO_REPARSE_TAG_MOUNT_POINT) {
    constexpr std::uint32_t pathBufferOffset=16U;
    if (returned<pathBufferOffset) {error=MakeInputError(ErrorFamily::ObservationLimitExceeded);error.supportState=SupportState::Failed;return false;}
    const std::uint16_t substituteOffset=read16(8),substituteLength=read16(10);
    const std::uint16_t printOffset=read16(12),printLength=read16(14);
    if (!ValidUtf16Range(substituteOffset,substituteLength,pathBufferOffset,returned,true)||
        !ValidUtf16Range(printOffset,printLength,pathBufferOffset,returned,false)) {
      error=MakeInputError(ErrorFamily::ObservationLimitExceeded);error.supportState=SupportState::Failed;return false;
    }
  } else {error=MakeInputError(ErrorFamily::ObjectTypeRejected);error.supportState=SupportState::Failed;return false;}
  out.redactedSubstituteName="REDACTED";out.validated=true;out.success=true;return true;
}

bool InspectExpected(const WinHandle& parent,const P1ManifestCase& expected,const std::size_t index,
                     P1ComponentObservation& step,OperationError& error) noexcept {
  step.componentIndex=index;step.component=expected.components[index];step.attempted=true;
  WinHandle candidate;
  if (expected.expectedReparseTag!=0U) {
    OperationError candidateError;
    if (OpenOne(parent,step.component,true,step,candidate,candidateError)) {
      CloseStep(candidate,step,candidateError);
      if (candidateError.hasCleanupWin32Error) { error=candidateError; return false; }
      step.opened=false;
    } else if (step.candidateNtStatus!=static_cast<std::int32_t>(kStatusReparseEncountered)) {
      error=candidateError;
      return false;
    }
  }
  WinHandle opened;
  if (!OpenOne(parent,step.component,false,step,opened,error)) return false;
  if (!ObserveOpened(opened,expected,step,error)) {CloseStep(opened,step,error);return false;}
  if (expected.expectedReparseTag!=0U && !ReadPayload(opened.get(),expected.expectedReparseTag,step.payload,error)) {
    CloseStep(opened,step,error);return false;
  }
  CloseStep(opened,step,error);return !error.hasCleanupWin32Error;
}
}  // namespace

P1ReparseCaseObservation ObserveP1ReparseCase(const WinHandle& root,const P1ManifestCase& expected) noexcept {
  P1ReparseCaseObservation result;result.manifestCase=expected;
  if (expected.expectedSupportDisposition==SupportState::BlockedPrivilege||expected.expectedSupportDisposition==SupportState::BlockedSetup) {
    result.observedSuccess=true;result.supportState=expected.expectedSupportDisposition;result.error.supportState=result.supportState;
    result.error.family=ErrorFamily::CapabilityUnsupported;return result;
  }
  try {
    if (expected.caseId=="LAB-P1-CONTROL-01") {
      for (std::size_t i=0;i<expected.components.size();++i) {
        P1ManifestCase ordinary=expected;ordinary.expectedReparseTag=0U;
        ordinary.expectedObjectKind=i==0U?"file":"directory";
        result.components.emplace_back();
        if (!InspectExpected(root,ordinary,i,result.components.back(),result.error)) {result.supportState=result.error.supportState;return result;}
        const bool directory=(result.components.back().tag.fileAttributes&FILE_ATTRIBUTE_DIRECTORY)!=0U;
        if (directory!=(i==1U)) {result.error=MakeInputError(ErrorFamily::ObjectTypeRejected);result.error.supportState=SupportState::Failed;result.supportState=SupportState::Failed;return result;}
      }
    } else if (expected.caseId=="LAB-REPARSE-07") {
      P1ComponentObservation parentStep;parentStep.componentIndex=0;parentStep.component=expected.components[0];parentStep.attempted=true;
      WinHandle parent;OperationError parentError;
      if (!OpenOne(root,parentStep.component,false,parentStep,parent,parentError)) {result.error=parentError;result.supportState=parentError.supportState;result.components.push_back(std::move(parentStep));return result;}
      parentStep.tag=QueryTagInfo(parent.get());parentStep.identity=QueryFileIdInfoTwice(parent.get());
      if (!parentStep.tag.success||!parentStep.identity.success||(parentStep.tag.fileAttributes&FILE_ATTRIBUTE_DIRECTORY)==0U||
          (parentStep.tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U) {result.error=MakeInputError(ErrorFamily::ObjectTypeRejected);result.error.supportState=SupportState::Failed;CloseStep(parent,parentStep,result.error);result.components.push_back(std::move(parentStep));result.supportState=SupportState::Failed;return result;}
      result.components.push_back(std::move(parentStep));result.components.emplace_back();
      if (!InspectExpected(parent,expected,1U,result.components.back(),result.error)) {CloseStep(parent,result.components[0],result.error);result.supportState=result.error.supportState;return result;}
      CloseStep(parent,result.components[0],result.error);
    } else {
      result.components.emplace_back();
      if (!InspectExpected(root,expected,0U,result.components.back(),result.error)) {result.supportState=result.error.supportState;return result;}
    }
    const P1ComponentObservation& node=result.components.back();
    if (expected.hasExpectedNodeIdentity && !IdentitiesEqual(node.identity.first,expected.expectedNodeIdentity)) {
      result.error=MakeInputError(ErrorFamily::RootIdentityMismatch);result.error.supportState=SupportState::Failed;result.supportState=SupportState::Failed;return result;
    }
    if (expected.hasExpectedTargetIdentity) {
      result.hasOpenedIdentityMatch=true;result.openedIdentityMatchesTarget=IdentitiesEqual(node.identity.first,expected.expectedTargetIdentity);
      if (result.openedIdentityMatchesTarget) {result.error=MakeInputError(ErrorFamily::RootIdentityMismatch);result.error.supportState=SupportState::Failed;result.supportState=SupportState::Failed;return result;}
    }
    result.observedSuccess=true;result.supportState=SupportState::Supported;result.error.supportState=SupportState::Supported;
    result.error.family=ErrorFamily::HostStateUnknown;return result;
  } catch (...) {result.error=MakeInputError(ErrorFamily::ObservationLimitExceeded);result.error.supportState=SupportState::Failed;result.supportState=SupportState::Failed;return result;}
}
}  // namespace palguard::p0