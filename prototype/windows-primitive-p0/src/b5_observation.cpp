#include "b5_observation.hpp"

#include <array>
#include <algorithm>
#include <cctype>
#include <climits>
#include <cstdint>
#include <cwchar>
#include <iterator>
#include <limits>
#include <string_view>
#include <vector>

#include <windows.h>
#include <tlhelp32.h>
#include <winternl.h>

#include "p0_root_open.hpp"
#include "p2_enumeration.hpp"

namespace palguard::b5 {
namespace {

using palguard::p0::FileIdentity;
using palguard::p0::IdentitiesEqual;
using palguard::p0::OpenChildRelative;
using palguard::p0::QueryFileIdInfoTwice;
using palguard::p0::QueryTagInfo;
using palguard::p0::TagObservation;
using palguard::p0::WinHandle;

constexpr NTSTATUS kStatusObjectNameNotFound = static_cast<NTSTATUS>(0xC0000034U);
constexpr NTSTATUS kStatusObjectPathNotFound = static_cast<NTSTATUS>(0xC000003AU);
constexpr NTSTATUS kStatusNoSuchFile = static_cast<NTSTATUS>(0xC000000FU);
constexpr NTSTATUS kStatusReparseEncountered = static_cast<NTSTATUS>(0xC000050BU);

struct Object final { std::string locator; FileIdentity identity{}; std::uint32_t attributes=0, reparseTag=0; };
struct Entry final {
  std::string relativePath, objectKind;
  FileIdentity identity{};
  std::uint64_t byteSize=0, lastWriteTimeUtcFileTime=0;
};
struct AreaFailure final { std::string detector, relativePath, code; };
struct Pass final {
  Object volumeRoot{}, root{}; std::vector<Object> ancestors, paks, win64;
  std::vector<Entry> paksEntries, win64Entries, modEntries;
  std::vector<AreaFailure> areaFailures;
  bool finalNameAvailable=false, finalNameMatches=false; std::vector<std::string> finalNameComponents;
};
struct Fixture final { std::wstring rootPath, driveRoot; std::vector<std::wstring> rootComponents; std::vector<std::string> rootComponentsUtf8; };
struct WorkshopChain final { std::vector<Object> objects; WinHandle finalHandle{}; };

[[nodiscard]] std::string HexId(const std::array<std::uint8_t,16>& value) noexcept;
[[nodiscard]] bool OpenObject(const WinHandle& parent,const std::wstring_view component,
                              const std::string_view expectedKind, const FileIdentity& volume,
                              Object& object,WinHandle& child,ErrorCode& error,
                              const bool missingIsAllowed) noexcept;
[[nodiscard]] bool OpenEnumerableDirectory(const WinHandle& parent,const std::wstring_view component,
                                           const FileIdentity& volume,Object& object,WinHandle& child,
                                           ErrorCode& error) noexcept;
[[nodiscard]] bool BootstrapVolume(const std::wstring& driveRoot,WinHandle& handle,
                                   Object& object,ErrorCode& error) noexcept;
[[nodiscard]] bool EnsureNonInheritable(const WinHandle& handle, ErrorCode& error) noexcept;

[[nodiscard]] bool IsNotFound(const NTSTATUS status) noexcept {
  return status==kStatusObjectNameNotFound || status==kStatusObjectPathNotFound || status==kStatusNoSuchFile;
}
[[nodiscard]] bool IsAsciiSafe(const std::wstring_view value) noexcept {
  if (value.empty() || value.size()>255U) return false;
  for (const wchar_t c:value) if (c<0x20 || c>0x7e || c==L'"' || c==L'\\') return false;
  return true;
}
[[nodiscard]] std::string Narrow(const std::wstring_view value) noexcept {
  std::string result; result.reserve(value.size());
  for (const wchar_t c:value) { if (c>=0x80) return {}; result.push_back(static_cast<char>(c)); }
  return result;
}
[[nodiscard]] std::string Escape(const std::string_view value) noexcept {
  std::string result; result.reserve(value.size()+2U);
  for (const unsigned char c:value) {
    if (c=='\\' || c=='"') { result.push_back('\\'); result.push_back(static_cast<char>(c)); }
    else if (c<0x20U) return {};
    else result.push_back(static_cast<char>(c));
  }
  return result;
}
[[nodiscard]] bool ParseRelative(const std::wstring_view path, std::vector<std::wstring>& parts) noexcept {
  parts.clear(); std::size_t cursor=0U;
  while (cursor<path.size()) {
    const std::size_t separator=path.find(L'\\',cursor); const std::size_t end=separator==std::wstring::npos?path.size():separator;
    const std::wstring_view part(path.data()+cursor,end-cursor);
    if (!IsAsciiSafe(part) || part==L"." || part==L"..") return false;
    parts.emplace_back(part);
    if (separator==std::wstring::npos) break;
    cursor=separator+1U;
  }
  return !parts.empty();
}
[[nodiscard]] bool ParseDosPath(const std::wstring_view path, std::vector<std::wstring>& components) noexcept {
  components.clear();
  if (path.size()<4U || path[1]!=L':' || path[2]!=L'\\' ||
      !((path[0]>=L'A'&&path[0]<=L'Z')||(path[0]>=L'a'&&path[0]<=L'z'))) return false;
  std::size_t cursor=3U;
  while (cursor<path.size()) {
    const std::size_t separator=path.find(L'\\',cursor); const std::size_t end=separator==std::wstring::npos?path.size():separator;
    const std::wstring_view component(path.data()+cursor,end-cursor);
    if (!IsAsciiSafe(component) || component==L"." || component==L".." || component.find(L':')!=std::wstring::npos) return false;
    components.emplace_back(component);
    if (separator==std::wstring::npos) break;
    cursor=separator+1U; if (cursor==path.size()) return false;
  }
  return !components.empty();
}
[[nodiscard]] bool RemoveExpected(std::wstring& path,const std::wstring_view name) noexcept {
  const std::size_t separator=path.find_last_of(L"\\/");
  if (separator==std::wstring::npos || path.substr(separator+1U)!=name) return false;
  path.resize(separator); return true;
}
[[nodiscard]] bool EqualsIgnoreCase(const std::wstring_view left,
                                    const std::wstring_view right) noexcept {
  if (left.size() != right.size()) return false;
  for (std::size_t index = 0U; index < left.size(); ++index) {
    const wchar_t leftChar = left[index] >= L'A' && left[index] <= L'Z'
                                 ? static_cast<wchar_t>(left[index] + (L'a' - L'A'))
                                 : left[index];
    const wchar_t rightChar = right[index] >= L'A' && right[index] <= L'Z'
                                  ? static_cast<wchar_t>(right[index] + (L'a' - L'A'))
                                  : right[index];
    if (leftChar != rightChar) return false;
  }
  return true;
}
[[nodiscard]] std::wstring JoinDosPath(const std::wstring_view driveRoot,
                                       const std::vector<std::wstring>& components) noexcept {
  std::wstring result(driveRoot);
  for (const std::wstring& component : components) {
    if (result.empty() || result.back() != L'\\') result.push_back(L'\\');
    result += component;
  }
  return result;
}
[[nodiscard]] bool DeriveWorkshopComponents(const Fixture& selected,
                                            std::vector<std::wstring>& target) noexcept {
  target.clear();
  if (selected.rootComponents.size() < 4U) return false;
  const std::size_t steamAppsIndex = selected.rootComponents.size() - 3U;
  if (!EqualsIgnoreCase(selected.rootComponents[steamAppsIndex], L"steamapps") ||
      !EqualsIgnoreCase(selected.rootComponents[steamAppsIndex + 1U], L"common") ||
      !EqualsIgnoreCase(selected.rootComponents[steamAppsIndex + 2U], L"Palworld")) {
    return false;
  }
  target.assign(selected.rootComponents.begin(), selected.rootComponents.begin() + steamAppsIndex + 1U);
  target.emplace_back(L"workshop");
  target.emplace_back(L"content");
  target.emplace_back(L"1623730");
  return true;
}
[[nodiscard]] bool OpenDirectoryChain(const Fixture& fixture,
                                      const std::vector<std::wstring>& components,
                                      const FileIdentity& volumeIdentity,
                                      const std::size_t missingFrom,
                                      WorkshopChain& chain, ErrorCode& error) noexcept {
  chain = {};
  if (components.empty()) {
    error = ErrorCode::FixtureContextInvalid;
    return false;
  }
  WinHandle parent;
  Object volumeObject{};
  if (!BootstrapVolume(fixture.driveRoot, parent, volumeObject, error)) return false;
  chain.objects.push_back(volumeObject);
  for (std::size_t index = 0U; index < components.size(); ++index) {
    Object object{};
    WinHandle child;
    const bool opened = index + 1U == components.size()
                            ? OpenEnumerableDirectory(parent, components[index], volumeIdentity,
                                                      object, child, error)
                            : OpenObject(parent, components[index], "directory", volumeIdentity,
                                         object, child, error, index >= missingFrom);
    if (!opened) {
      return false;
    }
    chain.objects.push_back(object);
    if (index + 1U == components.size()) {
      chain.finalHandle = std::move(child);
    } else {
      parent = std::move(child);
    }
  }
  return chain.finalHandle.valid();
}
[[nodiscard]] bool ValidateWorkshopVolume(const std::wstring& driveRoot,
                                          ErrorCode& error) noexcept {
  const HANDLE raw = CreateFileW(driveRoot.c_str(), FILE_READ_ATTRIBUTES | SYNCHRONIZE,
                                 FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr,
                                 OPEN_EXISTING,
                                 FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT, nullptr);
  if (raw == INVALID_HANDLE_VALUE) {
    error = ErrorCode::NativeApiFailure;
    return false;
  }
  WinHandle volume(raw);
  if (!EnsureNonInheritable(volume, error)) return false;
  wchar_t filesystem[32]{};
  DWORD serial = 0U;
  DWORD maximumComponentLength = 0U;
  DWORD flags = 0U;
  if (!GetVolumeInformationByHandleW(volume.get(), nullptr, 0U, &serial,
                                     &maximumComponentLength, &flags, filesystem,
                                     static_cast<DWORD>(std::size(filesystem)))) {
    error = ErrorCode::NativeApiFailure;
    return false;
  }
  if (CompareStringOrdinal(filesystem, -1, L"NTFS", -1, TRUE) != CSTR_EQUAL) {
    error = ErrorCode::UnsupportedFilesystem;
    return false;
  }
  if (GetDriveTypeW(driveRoot.c_str()) != DRIVE_FIXED) {
    error = ErrorCode::UnsupportedVolumeType;
    return false;
  }
  return true;
}
[[nodiscard]] std::string WorkshopEntryJson(const palguard::p0::B1EntryObservation& entry) noexcept {
  return std::string(R"({"name":")") + Escape(entry.component) + R"(","objectKind":")" +
         Escape(entry.reopenedObjectKind) + R"(","fileAttributes":)" +
         std::to_string(entry.reopenedAttributes) + R"(,"reparseTag":)" +
         std::to_string(entry.reopenedReparseTag) + R"(,"candidateFileId128":")" +
         HexId(entry.candidateFileId128) +
         R"(","parentHandleValid":true,"reopenAttempted":true,"reopenSucceeded":true,"candidateMatchesHandle":true,"childClosed":true,"pathFallback":false})";
}
[[nodiscard]] bool MakeWorkshopPayload(const Fixture& selected, const bool observed,
                                       const std::vector<palguard::p0::B1EntryObservation>& entries,
                                       std::string& payload) noexcept {
  const std::string root = Escape(Narrow(selected.rootPath));
  if (root.empty()) return false;
  payload = R"({"protocolVersion":1,"operation":"observe-palworld-workshop","status":"ok","complete":true,"rootLocator":")";
  payload += root;
  payload += R"(","scope":{"relativePath":"steamapps\\workshop\\content\\1623730","appId":"1623730","status":")";
  payload += observed ? "observed" : "unavailable";
  payload += R"(","entries":[])";
  if (observed) {
    payload.resize(payload.size() - 2U);
    payload.push_back('[');
    for (std::size_t index = 0U; index < entries.size(); ++index) {
      if (index != 0U) payload.push_back(',');
      payload += WorkshopEntryJson(entries[index]);
    }
    payload += "]";
  }
  payload += R"(}})";
  return payload.size() <= 1024U * 1024U;
}
[[nodiscard]] bool DeriveFixture(Fixture& fixture) noexcept {
  std::array<wchar_t,32768> module{}; const DWORD length=GetModuleFileNameW(nullptr,module.data(),static_cast<DWORD>(module.size()));
  if (length==0U || length>=module.size()) return false;
  std::wstring path(module.data(),length); const std::size_t separator=path.find_last_of(L"\\/");
  const std::wstring moduleName = separator == std::wstring::npos ? std::wstring{} : path.substr(separator + 1U);
  if (separator==std::wstring::npos || (moduleName!=L"b5_observer.exe" && moduleName!=L"b1_helper.exe")) return false;
  path.resize(separator);
  if (!RemoveExpected(path,L"Release") || (!RemoveExpected(path,L"b5") && !RemoveExpected(path,L"b1")) || !RemoveExpected(path,L"windows-primitive-p0-build") || !RemoveExpected(path,L"tmp")) return false;
  fixture.rootPath=path+L"\\tmp\\b5-native-observer-fixture\\approved-root";
  if (!ParseDosPath(fixture.rootPath,fixture.rootComponents) || fixture.rootComponents.size()<3U || fixture.rootComponents.back()!=L"approved-root") return false;
  fixture.driveRoot=fixture.rootPath.substr(0U,3U); fixture.rootComponentsUtf8.reserve(fixture.rootComponents.size());
  for (const std::wstring& component:fixture.rootComponents) { const std::string narrow=Narrow(component); if (narrow.empty()) return false; fixture.rootComponentsUtf8.push_back(narrow); }
  return true;
}
[[nodiscard]] bool DeriveRoot(const std::string_view locator, Fixture& fixture) noexcept {
  if (locator.empty() || locator.size() > 32768U) return false;
  std::wstring wide;
  wide.reserve(locator.size());
  for (const unsigned char character : locator) {
    if (character < 0x20U || character >= 0x80U) return false;
    wide.push_back(static_cast<wchar_t>(character));
  }
  if (!ParseDosPath(wide, fixture.rootComponents) || fixture.rootComponents.empty()) return false;
  fixture.rootPath = std::move(wide);
  fixture.driveRoot = fixture.rootPath.substr(0U, 3U);
  fixture.rootComponentsUtf8.reserve(fixture.rootComponents.size());
  for (const std::wstring& component : fixture.rootComponents) {
    const std::string narrow = Narrow(component);
    if (narrow.empty()) return false;
    fixture.rootComponentsUtf8.push_back(narrow);
  }
  return true;
}
[[nodiscard]] bool ObserveCase(const HANDLE handle,ErrorCode& error) noexcept {
  FILE_CASE_SENSITIVE_INFORMATION info{};
  if (!GetFileInformationByHandleEx(handle,FileCaseSensitiveInfo,&info,sizeof(info))) { error=ErrorCode::CaseSensitiveStateUnknown; return false; }
  if (info.Flags!=0U) { error=ErrorCode::CaseSensitiveStateRejected; return false; }
  return true;
}
[[nodiscard]] bool EnsureNonInheritable(const WinHandle& handle, ErrorCode& error) noexcept {
  DWORD flags = 0U;
  if (!GetHandleInformation(handle.get(), &flags)) { error = ErrorCode::NativeApiFailure; return false; }
  if ((flags & HANDLE_FLAG_INHERIT) != 0U) {
    if (!SetHandleInformation(handle.get(), HANDLE_FLAG_INHERIT, 0U) ||
        !GetHandleInformation(handle.get(), &flags) || (flags & HANDLE_FLAG_INHERIT) != 0U) {
      error = ErrorCode::NativeApiFailure;
      return false;
    }
  }
  return true;
}
[[nodiscard]] bool ObserveObject(const WinHandle& handle,const std::string_view locator,const std::string_view expectedKind,
                                 const FileIdentity& volume,Object& object,ErrorCode& error) noexcept {
  if (!EnsureNonInheritable(handle, error)) return false;
  const TagObservation tag=QueryTagInfo(handle.get()); if (!tag.success) { error=ErrorCode::NativeApiFailure; return false; }
  const bool directory=(tag.fileAttributes&FILE_ATTRIBUTE_DIRECTORY)!=0U;
  if ((tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U || tag.reparseTag!=0U) { error=ErrorCode::ReparseRejected; return false; }
  if ((expectedKind=="directory")!=directory) { error=ErrorCode::WrongObjectKind; return false; }
  if (!ObserveCase(handle.get(),error)) return false;
  const palguard::p0::IdentityPairResult identity=QueryFileIdInfoTwice(handle.get());
  if (!identity.success) { error=ErrorCode::NativeApiFailure; return false; }
  if (!identity.identical) { error=ErrorCode::IdentityMismatch; return false; }
  if (volume.volumeSerialNumber!=0U && identity.first.volumeSerialNumber!=volume.volumeSerialNumber) { error=ErrorCode::VolumeMismatch; return false; }
  object.locator=std::string(locator); object.identity=identity.first; object.attributes=tag.fileAttributes; object.reparseTag=tag.reparseTag; return true;
}
[[nodiscard]] bool OpenObject(const WinHandle& parent,const std::wstring_view component,const std::string_view expectedKind,
                              const FileIdentity& volume,Object& object,WinHandle& child,ErrorCode& error,const bool missingIsAllowed=false) noexcept {
  palguard::p0::ChildOpenResult opened=OpenChildRelative(parent,component,expectedKind);
  if (!opened.success) {
    if (opened.rawNtStatus==static_cast<std::int32_t>(kStatusReparseEncountered) ||
        (opened.tag.success && ((opened.tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U || opened.tag.reparseTag!=0U))) error=ErrorCode::ReparseRejected;
    else if (missingIsAllowed && IsNotFound(static_cast<NTSTATUS>(opened.rawNtStatus))) error=ErrorCode::RequiredObjectMissing;
    else if (opened.error.family==palguard::p0::ErrorFamily::ObjectTypeRejected) error=ErrorCode::WrongObjectKind;
    else error=ErrorCode::NativeApiFailure;
    return false;
  }
  child=std::move(opened.handle); return ObserveObject(child,Narrow(component),expectedKind,volume,object,error);
}
[[nodiscard]] bool OpenEnumerableDirectory(const WinHandle& parent,const std::wstring_view component,
                                           const FileIdentity& volume,Object& object,WinHandle& child,
                                           ErrorCode& error) noexcept {
  Object validated{};
  WinHandle validationHandle;
  if (!OpenObject(parent,component,"directory",volume,validated,validationHandle,error,true)) return false;
  palguard::p0::P2DirectoryOpenResult opened=palguard::p0::OpenP2DirectoryRelative(parent,component);
  if (!opened.success) {
    error=ErrorCode::NativeApiFailure;
    return false;
  }
  child=std::move(opened.handle);
  if (!ObserveObject(child,Narrow(component),"directory",volume,object,error)) return false;
  if (!IdentitiesEqual(validated.identity,object.identity)) { error=ErrorCode::IdentityMismatch; return false; }
  if (!validationHandle.Close()) { error=ErrorCode::NativeApiFailure; return false; }
  return true;
}
[[nodiscard]] bool BootstrapVolume(const std::wstring& driveRoot,WinHandle& handle,Object& object,ErrorCode& error) noexcept {
  const HANDLE raw=CreateFileW(driveRoot.c_str(),FILE_READ_ATTRIBUTES|FILE_TRAVERSE|SYNCHRONIZE,FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_BACKUP_SEMANTICS|FILE_FLAG_OPEN_REPARSE_POINT,nullptr);
  if (raw==INVALID_HANDLE_VALUE) { error=ErrorCode::NativeApiFailure; return false; }
  handle=WinHandle(raw); return ObserveObject(handle,Narrow(driveRoot.substr(0U,2U)),"directory",FileIdentity{},object,error);
}
[[nodiscard]] bool FinalPathCorrelation(const WinHandle& handle,const std::wstring& expected,Pass& pass,ErrorCode& error) noexcept {
  std::array<wchar_t,32768> buffer{}; const DWORD length=GetFinalPathNameByHandleW(handle.get(),buffer.data(),static_cast<DWORD>(buffer.size()),FILE_NAME_NORMALIZED|VOLUME_NAME_DOS);
  if (length==0U || length>=buffer.size()) { error=ErrorCode::FinalNameCorrelationFailed; return false; }
  std::wstring actual(buffer.data(),length);
  if (actual.rfind(L"\\\\?\\",0U)!=0U) { error=ErrorCode::FinalNameCorrelationFailed; return false; }
  actual.erase(0U,4U);
  if (actual.rfind(L"\\\\",0U)==0U || actual.rfind(L"\\.",0U)==0U || actual.size()<3U || actual[1]!=L':' || actual[2]!=L'\\' || actual[0]!=expected[0]) { error=ErrorCode::FinalNameCorrelationFailed; return false; }
  pass.finalNameAvailable=true; pass.finalNameMatches=CompareStringOrdinal(actual.c_str(),-1,expected.c_str(),-1,TRUE)==CSTR_EQUAL;
  std::vector<std::wstring> finalComponents;
  if (!pass.finalNameMatches || !ParseDosPath(actual,finalComponents)) { error=ErrorCode::FinalNameCorrelationFailed; return false; }
  for (const std::wstring& component : finalComponents) pass.finalNameComponents.push_back(Narrow(component));
  if (pass.finalNameComponents.size() != finalComponents.size()) { error=ErrorCode::FinalNameCorrelationFailed; return false; }
  return true;
}
[[nodiscard]] bool ObserveDirectEntries(const WinHandle& directory,
                                        const std::string_view relativeDirectory, const FileIdentity& volume,
                                        std::vector<Entry>& entries, ErrorCode& error) noexcept {
  entries.clear();
  const palguard::p0::B1DirectoryObservation listing = palguard::p0::ObserveP2DirectoryBounded(directory, 128U);
  if (!listing.success || !listing.complete || listing.entries.size() > 128U) {
    error = listing.entries.size() >= 128U ||
                    listing.error.family == palguard::p0::ErrorFamily::ObservationLimitExceeded
              ? ErrorCode::EnumerationLimitExceeded : ErrorCode::NativeApiFailure;
    return false;
  }
  for (const palguard::p0::B1EntryObservation& listed : listing.entries) {
      const std::wstring name(listed.component.begin(), listed.component.end());
      if (!IsAsciiSafe(name) || listed.reopenedObjectKind.empty()) { error = ErrorCode::NativeApiFailure; return false; }
      const std::string narrow = Narrow(name);
      const std::string_view kind = listed.reopenedObjectKind == "directory" ? "directory" : "file";
      Object object{}; WinHandle child;
      if (!OpenObject(directory, name, kind, volume, object, child, error, false)) return false;
      FILE_STANDARD_INFO standard{}; FILE_BASIC_INFO basic{};
      if (!GetFileInformationByHandleEx(child.get(), FileStandardInfo, &standard, sizeof(standard)) ||
          !GetFileInformationByHandleEx(child.get(), FileBasicInfo, &basic, sizeof(basic))) {
        error = ErrorCode::NativeApiFailure; return false;
      }
      Entry entry;
      entry.relativePath = std::string(relativeDirectory) + "\\" + narrow;
      entry.objectKind = std::string(kind);
      entry.identity = object.identity;
      entry.byteSize = standard.EndOfFile.QuadPart < 0 ? 0U : static_cast<std::uint64_t>(standard.EndOfFile.QuadPart);
      entry.lastWriteTimeUtcFileTime = basic.LastWriteTime.QuadPart < 0 ? 0U : static_cast<std::uint64_t>(basic.LastWriteTime.QuadPart);
      entries.push_back(std::move(entry));
      if (!child.Close()) { error = ErrorCode::NativeApiFailure; return false; }
  }
  std::sort(entries.begin(), entries.end(), [](const Entry& left, const Entry& right) { return left.relativePath < right.relativePath; });
  for (std::size_t index = 1U; index < entries.size(); ++index) {
    std::string left = entries[index - 1U].relativePath;
    std::string right = entries[index].relativePath;
    std::transform(left.begin(), left.end(), left.begin(), [](const char value) { return static_cast<char>(std::tolower(static_cast<unsigned char>(value))); });
    std::transform(right.begin(), right.end(), right.begin(), [](const char value) { return static_cast<char>(std::tolower(static_cast<unsigned char>(value))); });
    if (left == right) { error = ErrorCode::NativeApiFailure; return false; }
  }
  return true;
}
[[nodiscard]] bool EqualsIgnoreCase(const std::string_view left, const std::string_view right) noexcept {
  if (left.size() != right.size()) return false;
  for (std::size_t index = 0U; index < left.size(); ++index) {
    if (std::tolower(static_cast<unsigned char>(left[index])) !=
        std::tolower(static_cast<unsigned char>(right[index]))) return false;
  }
  return true;
}
[[nodiscard]] bool HasDirectoryEntry(const std::vector<Entry>& entries,
                                     const std::string_view relativePath) noexcept {
  return std::any_of(entries.begin(), entries.end(), [&](const Entry& entry) {
    return entry.objectKind == "directory" && EqualsIgnoreCase(entry.relativePath, relativePath);
  });
}
[[nodiscard]] bool AppendBoundedEntries(std::vector<Entry>& destination,
                                        std::vector<Entry>& source) noexcept {
  constexpr std::size_t kMaxNestedEntries = 128U;
  if (source.size() > kMaxNestedEntries || destination.size() > kMaxNestedEntries - source.size()) {
    return false;
  }
  destination.insert(destination.end(), source.begin(), source.end());
  return true;
}
void RecordAreaFailure(Pass& pass, const std::string_view detector,
                       const std::string_view relativePath, const ErrorCode error) {
  if (std::any_of(pass.areaFailures.begin(), pass.areaFailures.end(),
                  [&](const AreaFailure& failure) { return failure.detector == detector; })) return;
  if (pass.areaFailures.size() >= 16U) return;
  pass.areaFailures.push_back(
      {std::string(detector), std::string(relativePath), ErrorCodeName(error)});
}
[[nodiscard]] bool ObserveNestedDirectory(const WinHandle& parent,
                                          const std::wstring_view component,
                                          const std::string_view relativePath,
                                          const std::string_view detector,
                                          const FileIdentity& volume, Pass& pass,
                                          WinHandle& directory,
                                          std::vector<Entry>& observed) noexcept {
  Object object{};
  ErrorCode nestedError = ErrorCode::NativeApiFailure;
  if (!OpenEnumerableDirectory(parent, component, volume, object, directory, nestedError) ||
      !ObserveDirectEntries(directory, relativePath, volume, observed, nestedError)) {
    RecordAreaFailure(pass, detector, relativePath, nestedError);
    observed.clear();
    directory = WinHandle{};
    return false;
  }
  if (!AppendBoundedEntries(pass.modEntries, observed)) {
    RecordAreaFailure(pass, detector, relativePath, ErrorCode::EnumerationLimitExceeded);
    observed.clear();
    directory = WinHandle{};
    return false;
  }
  return true;
}
[[nodiscard]] bool ObserveKnownSdkBackendFile(const WinHandle& parent,
                                              const std::string_view relativePath,
                                              const FileIdentity& volume, Pass& pass) noexcept {
  // This is deliberately a single known member observation. Do not enumerate
  // the backend directory or discover other files beneath it.
  Object directoryObject{};
  WinHandle directory;
  ErrorCode error = ErrorCode::NativeApiFailure;
  if (!OpenObject(parent, L"UE4SS_SDK_Backends", "directory", volume,
                  directoryObject, directory, error, true)) {
    if (error == ErrorCode::RequiredObjectMissing) return true;
    RecordAreaFailure(pass, "ue4ss", std::string(relativePath), error);
    return false;
  }

  Object fileObject{};
  WinHandle file;
  if (!OpenObject(directory, L"UE4SS.json", "file", volume,
                  fileObject, file, error, true)) {
    if (error == ErrorCode::RequiredObjectMissing) return true;
    RecordAreaFailure(pass, "ue4ss", std::string(relativePath), error);
    return false;
  }
  FILE_STANDARD_INFO standard{};
  FILE_BASIC_INFO basic{};
  if (!GetFileInformationByHandleEx(file.get(), FileStandardInfo, &standard, sizeof(standard)) ||
      !GetFileInformationByHandleEx(file.get(), FileBasicInfo, &basic, sizeof(basic))) {
    RecordAreaFailure(pass, "ue4ss", std::string(relativePath), ErrorCode::NativeApiFailure);
    return false;
  }
  Entry entry;
  entry.relativePath = std::string(relativePath);
  entry.objectKind = "file";
  entry.identity = fileObject.identity;
  entry.byteSize = standard.EndOfFile.QuadPart < 0 ? 0U : static_cast<std::uint64_t>(standard.EndOfFile.QuadPart);
  entry.lastWriteTimeUtcFileTime = basic.LastWriteTime.QuadPart < 0 ? 0U : static_cast<std::uint64_t>(basic.LastWriteTime.QuadPart);
  std::vector<Entry> one{std::move(entry)};
  if (!AppendBoundedEntries(pass.modEntries, one)) {
    RecordAreaFailure(pass, "ue4ss", std::string(relativePath), ErrorCode::EnumerationLimitExceeded);
    return false;
  }
  if (!file.Close()) {
    RecordAreaFailure(pass, "ue4ss", std::string(relativePath), ErrorCode::NativeApiFailure);
    return false;
  }
  return true;
}
void ObserveModChildren(const WinHandle& modsDirectory,
                        const std::vector<Entry>& modEntries, const FileIdentity& volume,
                        Pass& pass) noexcept {
  for (const Entry& modEntry : modEntries) {
    if (modEntry.objectKind != "directory") continue;
    const std::size_t separator = modEntry.relativePath.find_last_of('\\');
    if (separator == std::string::npos) continue;
    const std::string component = modEntry.relativePath.substr(separator + 1U);
    std::wstring wide(component.begin(), component.end());
    WinHandle modDirectory;
    std::vector<Entry> children;
    constexpr std::string_view kPalSchema =
        "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema";
    const std::string_view modDetector = EqualsIgnoreCase(modEntry.relativePath, kPalSchema)
        ? std::string_view("palschema") : std::string_view("lua");
    if (!ObserveNestedDirectory(modsDirectory, wide, modEntry.relativePath, modDetector, volume,
                                pass, modDirectory, children)) continue;
    for (const std::string_view leaf : {std::string_view("Scripts"), std::string_view("dlls")}) {
      const std::string leafPath = modEntry.relativePath + "\\" + std::string(leaf);
      if (!HasDirectoryEntry(children, leafPath)) continue;
      std::wstring wideLeaf(leaf.begin(), leaf.end());
      WinHandle leafDirectory;
      std::vector<Entry> leafEntries;
      const std::string_view detector = leaf == "Scripts" ? "lua" : "ue4ss";
      (void)ObserveNestedDirectory(modDirectory, wideLeaf, leafPath, detector, volume, pass,
                                   leafDirectory, leafEntries);
    }
    const std::string palSchemaModsPath = modEntry.relativePath + "\\mods";
    if (EqualsIgnoreCase(modEntry.relativePath, kPalSchema) &&
        HasDirectoryEntry(children, palSchemaModsPath)) {
      WinHandle schemaModsDirectory;
      std::vector<Entry> categoryEntries;
      (void)ObserveNestedDirectory(modDirectory, L"mods", palSchemaModsPath, "palschema",
                                   volume, pass, schemaModsDirectory, categoryEntries);
    }
  }
}
[[nodiscard]] bool ObservePass(const Fixture& fixture,Pass& pass,std::vector<std::string>& probes,
                               const bool includeProbes, ErrorCode& error) noexcept {
  WinHandle volume; if (!BootstrapVolume(fixture.driveRoot,volume,pass.volumeRoot,error)) return false;
  const FileIdentity volumeIdentity=pass.volumeRoot.identity; pass.ancestors.push_back(pass.volumeRoot); WinHandle parent;
  for (std::size_t index=0U;index<fixture.rootComponents.size();++index) {
    Object object{}; WinHandle child; const WinHandle& base=index==0U?volume:parent;
    if (!OpenObject(base,fixture.rootComponents[index],"directory",volumeIdentity,object,child,error,true)) return false;
    if (index+1U==fixture.rootComponents.size()) { pass.root=object; if (!FinalPathCorrelation(child,fixture.rootPath,pass,error)) return false; parent=std::move(child); }
    else { pass.ancestors.push_back(object); parent=std::move(child); }
  }
  const auto openChain=[&](const std::wstring_view first,const std::wstring_view second,const std::wstring_view third,
                           std::vector<Object>& output, std::vector<Entry>& entries,
                           WinHandle& directory) noexcept {
    output.clear(); WinHandle one,two,three; Object a{},b{},c{};
    if (!OpenObject(parent,first,"directory",volumeIdentity,a,one,error,true) ||
        !OpenObject(one,second,"directory",volumeIdentity,b,two,error,true) ||
        !OpenEnumerableDirectory(two,third,volumeIdentity,c,three,error)) return false;
    a.locator=Narrow(first); b.locator=a.locator+"\\"+Narrow(second); c.locator=b.locator+"\\"+Narrow(third); output={a,b,c};
    if (!includeProbes) {
      ErrorCode areaError = ErrorCode::NativeApiFailure;
      if (!ObserveDirectEntries(three, c.locator, volumeIdentity, entries, areaError)) {
        entries.clear();
        if (c.locator == "Pal\\Content\\Paks") {
          RecordAreaFailure(pass, "manual-pak", c.locator, areaError);
          RecordAreaFailure(pass, "logic-mod", c.locator, areaError);
        } else {
          RecordAreaFailure(pass, "ue4ss", c.locator, areaError);
          RecordAreaFailure(pass, "lua", c.locator, areaError);
          RecordAreaFailure(pass, "palschema", c.locator, areaError);
        }
      }
    }
    directory = std::move(three);
    return true;
  };
  WinHandle paksDirectory, win64Directory;
  if (!openChain(L"Pal",L"Content",L"Paks",pass.paks,pass.paksEntries,paksDirectory) ||
      !openChain(L"Pal",L"Binaries",L"Win64",pass.win64,pass.win64Entries,win64Directory)) return false;
  if (!includeProbes) {
    const auto observePaksChild = [&](const std::string_view name,
                                      const std::string_view detector) noexcept {
      const std::string relativePath = "Pal\\Content\\Paks\\" + std::string(name);
      if (!HasDirectoryEntry(pass.paksEntries, relativePath)) return;
      std::wstring component(name.begin(), name.end());
      WinHandle nestedDirectory;
      std::vector<Entry> nestedEntries;
      (void)ObserveNestedDirectory(paksDirectory, component, relativePath, detector, volumeIdentity,
                                   pass, nestedDirectory, nestedEntries);
    };
    observePaksChild("LogicMods", "logic-mod");
    observePaksChild("mods", "manual-pak");

    const auto observeModsRoot = [&](const WinHandle& base,
                                     const std::vector<Entry>& baseEntries,
                                     const std::string_view basePath) noexcept {
      const std::string modsPath = std::string(basePath) + "\\Mods";
      if (!HasDirectoryEntry(baseEntries, modsPath)) return;
      WinHandle modsDirectory;
      std::vector<Entry> modsEntries;
      if (ObserveNestedDirectory(base, L"Mods", modsPath, "ue4ss", volumeIdentity, pass,
                                 modsDirectory, modsEntries)) {
        ObserveModChildren(modsDirectory, modsEntries, volumeIdentity, pass);
      }
    };
    observeModsRoot(win64Directory, pass.win64Entries, "Pal\\Binaries\\Win64");
    (void)ObserveKnownSdkBackendFile(win64Directory,
        "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json", volumeIdentity, pass);

    const std::string ue4ssPath = "Pal\\Binaries\\Win64\\ue4ss";
    if (HasDirectoryEntry(pass.win64Entries, ue4ssPath)) {
      WinHandle ue4ssDirectory;
      std::vector<Entry> ue4ssEntries;
      if (ObserveNestedDirectory(win64Directory, L"ue4ss", ue4ssPath, "ue4ss",
                                 volumeIdentity, pass, ue4ssDirectory, ue4ssEntries)) {
        observeModsRoot(ue4ssDirectory, ue4ssEntries, ue4ssPath);
        (void)ObserveKnownSdkBackendFile(ue4ssDirectory,
            "Pal\\Binaries\\Win64\\ue4ss\\UE4SS_SDK_Backends\\UE4SS.json", volumeIdentity, pass);
      }
    }
    std::sort(pass.modEntries.begin(), pass.modEntries.end(),
              [](const Entry& left, const Entry& right) {
                return left.relativePath < right.relativePath;
              });
    std::sort(pass.areaFailures.begin(), pass.areaFailures.end(),
              [](const AreaFailure& left, const AreaFailure& right) {
                if (left.detector != right.detector) return left.detector < right.detector;
                if (left.relativePath != right.relativePath) return left.relativePath < right.relativePath;
                return left.code < right.code;
              });
  }
  const auto probe=[&](const std::wstring_view path,const std::string_view expectedKind) noexcept {
    std::vector<std::wstring> parts; if (!ParseRelative(path,parts)) { error=ErrorCode::ContradictionQueryFailed; return false; }
    WinHandle current; const WinHandle* base=&parent;
    for (std::size_t index=0U;index<parts.size();++index) {
      const bool final=index+1U==parts.size(); const std::string_view kind=final?expectedKind:"directory";
      palguard::p0::ChildOpenResult opened=OpenChildRelative(*base,parts[index],kind);
      if (!opened.success) { if (IsNotFound(static_cast<NTSTATUS>(opened.rawNtStatus))) { return true; } if (opened.rawNtStatus==static_cast<std::int32_t>(kStatusReparseEncountered) || (opened.tag.success && ((opened.tag.fileAttributes&FILE_ATTRIBUTE_REPARSE_POINT)!=0U || opened.tag.reparseTag!=0U))) error=ErrorCode::ReparseRejected; else error=ErrorCode::ContradictionQueryFailed; return false; }
      current=std::move(opened.handle); Object object{}; if (!ObserveObject(current,Narrow(parts[index]),kind,volumeIdentity,object,error)) { if (error!=ErrorCode::ReparseRejected) error=ErrorCode::ContradictionQueryFailed; return false; }
      base=&current;
    }
    error=ErrorCode::ContradictionPresent; return false;
  };
  if (includeProbes) {
    if (!probe(L"PalServer.exe","file")) return false; probes.push_back("absent");
    if (!probe(L"Mods\\Workshop","directory")) return false; probes.push_back("absent");
    if (!probe(L"Mods\\ManagedMods","directory")) return false; probes.push_back("absent");
    if (!probe(L"Content\\Pal\\Binaries\\WinGDK","directory")) return false; probes.push_back("absent");
  }
  return true;
}
[[nodiscard]] std::string HexId(const std::array<std::uint8_t,16>& value) noexcept { constexpr char digits[]="0123456789abcdef"; std::string result(32U,'0'); for (std::size_t i=0U;i<value.size();++i) { result[i*2U]=digits[(value[i]>>4U)&0x0fU]; result[i*2U+1U]=digits[value[i]&0x0fU]; } return result; }
[[nodiscard]] std::string HexVolume(const std::uint64_t value) noexcept { constexpr char digits[]="0123456789abcdef"; std::string result(16U,'0'); for (std::size_t i=0U;i<result.size();++i) result[i]=digits[(value>>((15U-i)*4U))&0x0fU]; return result; }
[[nodiscard]] std::string IdentityJson(const FileIdentity& identity) noexcept { return std::string(R"({"volumeSerialNumber":")")+HexVolume(identity.volumeSerialNumber)+R"(","fileId128":")"+HexId(identity.fileId128)+R"("})"; }
[[nodiscard]] std::string ObjectJson(const Object& object) noexcept {
  return std::string(R"({"locator":")")+Escape(object.locator)+R"(","objectKind":"directory","reparse":"absent","fileAttributes":)"+
         std::to_string(object.attributes)+R"(,"reparseTag":)"+std::to_string(object.reparseTag)+R"(,"identity":)"+
         IdentityJson(object.identity)+R"(,"volumeSerialNumber":")"+HexVolume(object.identity.volumeSerialNumber)+R"(","epoch":"b5-pass-epoch-1"})";
}
[[nodiscard]] std::string SnapshotJson(const Pass& pass) noexcept {
  std::string result = R"({"epoch":"b5-pass-epoch-1","root":)";
  result += IdentityJson(pass.root.identity);
  result += R"(,"markers":{"Pal":)" + IdentityJson(pass.paks[0].identity);
  result += ",\"" + Escape("Pal\\Content") + "\":" + IdentityJson(pass.paks[1].identity);
  result += ",\"" + Escape("Pal\\Content\\Paks") + "\":" + IdentityJson(pass.paks[2].identity);
  result += ",\"" + Escape("Pal\\Binaries") + "\":" + IdentityJson(pass.win64[1].identity);
  result += ",\"" + Escape("Pal\\Binaries\\Win64") + "\":" + IdentityJson(pass.win64[2].identity);
  result += R"(}})";
  return result;
}
[[nodiscard]] std::string EntriesJson(const std::vector<Entry>& entries) noexcept {
  std::string result = "[";
  for (std::size_t index = 0U; index < entries.size(); ++index) {
    if (index != 0U) result.push_back(',');
    const Entry& entry = entries[index];
    result += R"({"relativePath":")" + Escape(entry.relativePath) + R"(","objectKind":")" +
               Escape(entry.objectKind) + R"(","byteSize":)" + std::to_string(entry.byteSize) +
               R"(,"lastWriteTimeUtcFileTime":)" + std::to_string(entry.lastWriteTimeUtcFileTime) +
               R"(,"identity":)" + IdentityJson(entry.identity) + "}";
  }
  result.push_back(']');
  return result;
}
[[nodiscard]] std::string AreaFailuresJson(const std::vector<AreaFailure>& failures) noexcept {
  std::string result = "[";
  for (std::size_t index = 0U; index < failures.size(); ++index) {
    if (index != 0U) result.push_back(',');
    const AreaFailure& failure = failures[index];
    result += R"({"detector":")" + Escape(failure.detector) + R"(","relativePath":")" +
              Escape(failure.relativePath) + R"(","code":")" + Escape(failure.code) + R"("})";
  }
  result.push_back(']');
  return result;
}
[[nodiscard]] std::string ChainJson(const std::string_view path,const std::vector<Object>& objects,const FileIdentity& root) noexcept {
  std::string result=std::string(R"({"relativePath":")")+Escape(path)+R"(","rootIdentity":)"+IdentityJson(root)+R"(,"sameRoot":true,"components":[)";
  for (std::size_t i=0U;i<objects.size();++i) { if (i!=0U) result.push_back(','); result+=ObjectJson(objects[i]); }
  result+="]}"; return result;
}
[[nodiscard]] bool SameObject(const Object& left, const Object& right) noexcept {
  return IdentitiesEqual(left.identity, right.identity) && left.attributes == right.attributes &&
         left.reparseTag == right.reparseTag;
}
[[nodiscard]] bool SameEntries(const std::vector<Entry>& left, const std::vector<Entry>& right) noexcept {
  if (left.size() != right.size()) return false;
  for (std::size_t index = 0U; index < left.size(); ++index) {
    if (left[index].relativePath != right[index].relativePath || left[index].objectKind != right[index].objectKind ||
        !IdentitiesEqual(left[index].identity, right[index].identity) ||
        left[index].byteSize != right[index].byteSize ||
        left[index].lastWriteTimeUtcFileTime != right[index].lastWriteTimeUtcFileTime) return false;
  }
  return true;
}
[[nodiscard]] bool SameAreaFailures(const std::vector<AreaFailure>& left,
                                    const std::vector<AreaFailure>& right) noexcept {
  if (left.size() != right.size()) return false;
  for (std::size_t index = 0U; index < left.size(); ++index) {
    if (left[index].detector != right[index].detector ||
        left[index].relativePath != right[index].relativePath ||
        left[index].code != right[index].code) return false;
  }
  return true;
}

constexpr std::size_t kMaximumRuntimeProcesses = 8U;
constexpr std::size_t kMaximumRuntimeModulePaths = 16U;
constexpr std::size_t kMaximumProcessEntries = 16384U;
constexpr std::size_t kMaximumModuleEntries = 4096U;
constexpr std::size_t kMaximumUe4ssModulesPerProcess = 2U;

class ToolhelpSnapshot final {
 public:
  explicit ToolhelpSnapshot(const HANDLE handle) noexcept : handle_(handle) {}
  ~ToolhelpSnapshot() { if (handle_ != INVALID_HANDLE_VALUE) static_cast<void>(CloseHandle(handle_)); }
  ToolhelpSnapshot(const ToolhelpSnapshot&) = delete;
  ToolhelpSnapshot& operator=(const ToolhelpSnapshot&) = delete;

  [[nodiscard]] HANDLE get() const noexcept { return handle_; }
  [[nodiscard]] bool Close() noexcept {
    if (handle_ == INVALID_HANDLE_VALUE) return true;
    const HANDLE handle = handle_;
    handle_ = INVALID_HANDLE_VALUE;
    return CloseHandle(handle) != FALSE;
  }

 private:
  HANDLE handle_ = INVALID_HANDLE_VALUE;
};

[[nodiscard]] bool WidePathToUtf8(const std::wstring_view value, std::string& result) {
  result.clear();
  if (value.empty() || value.size() >= MAX_PATH || value.size() > static_cast<std::size_t>(INT_MAX)) return false;
  const int wideLength = static_cast<int>(value.size());
  const int byteLength = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.data(), wideLength,
                                              nullptr, 0, nullptr, nullptr);
  if (byteLength <= 0 || byteLength > static_cast<int>(MAX_PATH * 4U)) return false;
  result.resize(static_cast<std::size_t>(byteLength));
  return WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.data(), wideLength,
                             result.data(), byteLength, nullptr, nullptr) == byteLength;
}

[[nodiscard]] bool IsUe4ssModule(const MODULEENTRY32W& module, bool& isUe4ss) noexcept {
  isUe4ss = false;
  const std::size_t nameLength = wcsnlen_s(module.szModule, std::size(module.szModule));
  if (nameLength >= std::size(module.szModule)) return false;
  const int result = CompareStringOrdinal(module.szModule, static_cast<int>(nameLength),
                                          L"UE4SS.dll", 9, TRUE);
  if (result == 0) return false;
  isUe4ss = result == CSTR_EQUAL;
  return true;
}

[[nodiscard]] bool ObserveUe4ssModules(const DWORD processId,
                                       std::vector<std::string>& allPaths) {
  HANDLE rawSnapshot = INVALID_HANDLE_VALUE;
  for (std::size_t attempt = 0U; attempt < 3U; ++attempt) {
    rawSnapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, processId);
    if (rawSnapshot != INVALID_HANDLE_VALUE) break;
    if (GetLastError() != ERROR_BAD_LENGTH || attempt == 2U) return false;
  }
  if (rawSnapshot == INVALID_HANDLE_VALUE) return false;
  ToolhelpSnapshot snapshot(rawSnapshot);
  MODULEENTRY32W module{};
  module.dwSize = sizeof(module);
  if (Module32FirstW(snapshot.get(), &module) == FALSE) {
    return false;
  }

  std::vector<std::wstring> observedPaths;
  bool complete = false;
  for (std::size_t entryIndex = 0U; entryIndex < kMaximumModuleEntries; ++entryIndex) {
    bool isUe4ss = false;
    if (!IsUe4ssModule(module, isUe4ss)) return false;
    if (isUe4ss) {
      const std::size_t pathLength = wcsnlen_s(module.szExePath, std::size(module.szExePath));
      // Tool Help uses MAX_PATH buffers. A near-full path may be truncated and
      // cannot safely be classified as a different candidate.
      if (pathLength == 0U || pathLength >= std::size(module.szExePath) - 1U ||
          observedPaths.size() >= kMaximumUe4ssModulesPerProcess) return false;
      const std::wstring_view path(module.szExePath, pathLength);
      for (const std::wstring& prior : observedPaths) {
        const int comparison = CompareStringOrdinal(prior.data(), static_cast<int>(prior.size()),
                                                    path.data(), static_cast<int>(path.size()), TRUE);
        if (comparison == 0 || comparison == CSTR_EQUAL) return false;
      }
      std::string utf8Path;
      if (!WidePathToUtf8(path, utf8Path) || allPaths.size() >= kMaximumRuntimeModulePaths) return false;
      observedPaths.emplace_back(path);
      allPaths.push_back(std::move(utf8Path));
    }

    MODULEENTRY32W next{};
    next.dwSize = sizeof(next);
    if (Module32NextW(snapshot.get(), &next) == FALSE) {
      if (GetLastError() != ERROR_NO_MORE_FILES) return false;
      complete = true;
      break;
    }
    module = next;
  }
  return complete && snapshot.Close();
}

[[nodiscard]] bool CapturePalworldRuntimeModules(std::uint32_t& processCount,
                                                std::vector<std::string>& modulePaths) {
  processCount = 0U;
  modulePaths.clear();
  ToolhelpSnapshot snapshot(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0U));
  if (snapshot.get() == INVALID_HANDLE_VALUE) return false;

  PROCESSENTRY32W process{};
  process.dwSize = sizeof(process);
  if (Process32FirstW(snapshot.get(), &process) == FALSE) return false;
  bool complete = false;
  for (std::size_t entryIndex = 0U; entryIndex < kMaximumProcessEntries; ++entryIndex) {
    const std::size_t nameLength = wcsnlen_s(process.szExeFile, std::size(process.szExeFile));
    if (nameLength >= std::size(process.szExeFile)) return false;
    const int nameComparison = CompareStringOrdinal(process.szExeFile, static_cast<int>(nameLength),
                                                    L"Palworld-Win64-Shipping.exe", 27, TRUE);
    if (nameComparison == 0) return false;
    if (nameComparison == CSTR_EQUAL) {
      if (processCount >= kMaximumRuntimeProcesses ||
          !ObserveUe4ssModules(process.th32ProcessID, modulePaths)) return false;
      ++processCount;
    }

    PROCESSENTRY32W next{};
    next.dwSize = sizeof(next);
    if (Process32NextW(snapshot.get(), &next) == FALSE) {
      if (GetLastError() != ERROR_NO_MORE_FILES) return false;
      complete = true;
      break;
    }
    process = next;
  }
  return complete && snapshot.Close();
}

}  // namespace

const char* ErrorCodeName(const ErrorCode code) noexcept {
  switch (code) {
    case ErrorCode::RequiredObjectMissing:return "REQUIRED_OBJECT_MISSING"; case ErrorCode::WrongObjectKind:return "WRONG_OBJECT_KIND"; case ErrorCode::ReparseRejected:return "REPARSE_REJECTED"; case ErrorCode::UnsupportedFilesystem:return "UNSUPPORTED_FILESYSTEM"; case ErrorCode::UnsupportedVolumeType:return "UNSUPPORTED_VOLUME_TYPE"; case ErrorCode::CaseSensitiveStateRejected:return "CASE_SENSITIVE_STATE_REJECTED"; case ErrorCode::CaseSensitiveStateUnknown:return "CASE_SENSITIVE_STATE_UNKNOWN"; case ErrorCode::IdentityMismatch:return "IDENTITY_MISMATCH"; case ErrorCode::VolumeMismatch:return "VOLUME_MISMATCH"; case ErrorCode::FinalNameCorrelationFailed:return "FINAL_NAME_CORRELATION_FAILED"; case ErrorCode::ContradictionPresent:return "CONTRADICTION_PRESENT"; case ErrorCode::ContradictionQueryFailed:return "CONTRADICTION_QUERY_FAILED"; case ErrorCode::InitialConfirmationDrift:return "INITIAL_CONFIRMATION_DRIFT"; case ErrorCode::TargetChangedDuringScan:return "TARGET_CHANGED_DURING_SCAN"; case ErrorCode::NativeApiFailure:return "NATIVE_API_FAILURE"; case ErrorCode::FixtureContextInvalid:return "FIXTURE_CONTEXT_INVALID"; case ErrorCode::HostTupleUnsupported:return "HOST_TUPLE_UNSUPPORTED";
  }
  return "NATIVE_API_FAILURE";
}

[[nodiscard]] bool ObserveWindowsRootAt(const TrustedHostTuple& host, const Fixture& fixture,
                                        const std::string_view operation, const bool includeProbes,
                                        std::string& payload,
                                        ErrorCode& error) noexcept {
  payload.clear(); error=ErrorCode::NativeApiFailure;
  try {
    if (host.majorVersion != 10U || host.minorVersion != 0U || host.buildNumber != 26300U ||
        host.productType == nullptr || host.nativeMachine == nullptr ||
        std::string_view(host.productType) != "workstation" ||
        std::string_view(host.nativeMachine) != "amd64") {
      error = ErrorCode::HostTupleUnsupported;
      return false;
    }
    WinHandle check; const HANDLE raw=CreateFileW(fixture.driveRoot.c_str(),FILE_READ_ATTRIBUTES|SYNCHRONIZE,FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_BACKUP_SEMANTICS|FILE_FLAG_OPEN_REPARSE_POINT,nullptr); if (raw==INVALID_HANDLE_VALUE) { error=ErrorCode::NativeApiFailure; return false; } check=WinHandle(raw); if (!EnsureNonInheritable(check,error)) return false;
    wchar_t filesystem[32]{}; DWORD serial=0U,maximum=0U,flags=0U; if (!GetVolumeInformationByHandleW(check.get(),nullptr,0U,&serial,&maximum,&flags,filesystem,32U)) { error=ErrorCode::NativeApiFailure; return false; }
    if (CompareStringOrdinal(filesystem,-1,L"NTFS",-1,TRUE)!=CSTR_EQUAL) { error=ErrorCode::UnsupportedFilesystem; return false; }
    if (GetDriveTypeW(fixture.driveRoot.c_str())!=DRIVE_FIXED) { error=ErrorCode::UnsupportedVolumeType; return false; }
    Pass initial,confirmation; std::vector<std::string> initialProbes,confirmationProbes;
    if (!ObservePass(fixture,initial,initialProbes,includeProbes,error)) return false; if (!ObservePass(fixture,confirmation,confirmationProbes,includeProbes,error)) return false;
    if (!SameObject(initial.root,confirmation.root)||!SameObject(initial.volumeRoot,confirmation.volumeRoot)||
        initial.ancestors.size()!=confirmation.ancestors.size()||initialProbes!=confirmationProbes||
        initial.paks.size()!=3U||confirmation.paks.size()!=3U||initial.win64.size()!=3U||confirmation.win64.size()!=3U||
        initial.finalNameAvailable!=confirmation.finalNameAvailable||initial.finalNameMatches!=confirmation.finalNameMatches||
        initial.finalNameComponents!=confirmation.finalNameComponents) { error=ErrorCode::InitialConfirmationDrift; return false; }
    for (std::size_t i=0U;i<initial.ancestors.size();++i) if (!SameObject(initial.ancestors[i],confirmation.ancestors[i])) { error=ErrorCode::InitialConfirmationDrift; return false; }
    for (std::size_t i=0U;i<3U;++i) if (!SameObject(initial.paks[i],confirmation.paks[i])||!SameObject(initial.win64[i],confirmation.win64[i])) { error=ErrorCode::InitialConfirmationDrift; return false; }
    if (!includeProbes && (!SameEntries(initial.paksEntries, confirmation.paksEntries) ||
                           !SameEntries(initial.win64Entries, confirmation.win64Entries) ||
                           !SameEntries(initial.modEntries, confirmation.modEntries) ||
                           !SameAreaFailures(initial.areaFailures, confirmation.areaFailures))) {
      error = ErrorCode::TargetChangedDuringScan;
      return false;
    }
    const std::string locator=Escape(Narrow(fixture.rootPath)); if (locator.empty()) { error=ErrorCode::FixtureContextInvalid; return false; }
    payload = R"({"protocolVersion":1,"operation":")";
    payload += operation;
    payload += R"(","status":"ok","complete":true,"host":{"majorVersion":)";
    payload += std::to_string(host.majorVersion);
    payload += R"(,"minorVersion":)" + std::to_string(host.minorVersion);
    payload += R"(,"buildNumber":)" + std::to_string(host.buildNumber);
    payload += R"(,"productType":")" + std::string(host.productType);
    payload += R"(","nativeMachine":")" + std::string(host.nativeMachine);
    payload += R"("},"rootLocator":")" + locator;
    payload += R"(","environment":{"windowsVersion":"Windows 11","architecture":"x64","driveType":"local-fixed","filesystem":"NTFS","namespace":"DOS","network":false,"caseSensitive":false},"pathEvidence":{"namespace":"DOS","drive":")";
    payload += Escape(Narrow(fixture.rootPath.substr(0U,2U)));
    payload += R"(","components":[)";
    for (std::size_t i=0U;i<fixture.rootComponentsUtf8.size();++i) { if (i!=0U) payload.push_back(','); payload+="\""+Escape(fixture.rootComponentsUtf8[i])+"\""; }
    payload+=R"(],"finalNameComponents":[)"; for (std::size_t i=0U;i<initial.finalNameComponents.size();++i) { if (i!=0U) payload.push_back(','); payload+="\""+Escape(initial.finalNameComponents[i])+"\""; }
    payload+=R"(],"finalNameAvailable":true,"finalNameMatches":true,"aliasSubstitution":false,"unicodeAmbiguity":false},"root":)"+ObjectJson(initial.root)+R"(,"ancestors":[)"; for (std::size_t i=0U;i<initial.ancestors.size();++i) { if (i!=0U) payload.push_back(','); payload+=ObjectJson(initial.ancestors[i]); }
    const std::string probeTail = R"(,"state":"absent","objectKind":"none","reparse":"absent","epoch":"b5-pass-epoch-1"})";
    const std::string contradictionProbes = includeProbes
      ? std::string("[{\"relativePath\":\"PalServer.exe\"") + probeTail + ",{\"relativePath\":\"" + Escape("Mods\\Workshop") + "\"" + probeTail + ",{\"relativePath\":\"" + Escape("Mods\\ManagedMods") + "\"" + probeTail + ",{\"relativePath\":\"" + Escape("Content\\Pal\\Binaries\\WinGDK") + "\"" + probeTail + "]"
      : "[]";
    const std::string entrySuffix = includeProbes
      ? std::string{}
      : std::string(R"(,"initialEntries":{"contentPaks":)") + EntriesJson(initial.paksEntries) +
        R"(,"binariesWin64":)" + EntriesJson(initial.win64Entries) +
        R"(,"modPaths":)" + EntriesJson(initial.modEntries) +
        R"(,"areaFailures":)" + AreaFailuresJson(initial.areaFailures) +
        R"(},"confirmationEntries":{"contentPaks":)" + EntriesJson(confirmation.paksEntries) +
        R"(,"binariesWin64":)" + EntriesJson(confirmation.win64Entries) +
        R"(,"modPaths":)" + EntriesJson(confirmation.modEntries) +
        R"(,"areaFailures":)" + AreaFailuresJson(confirmation.areaFailures) + "}";
    payload+=R"(],"requiredChains":{"palContentPaks":)"+ChainJson("Pal\\Content\\Paks",initial.paks,initial.root.identity)+R"(,"palBinariesWin64":)"+ChainJson("Pal\\Binaries\\Win64",initial.win64,initial.root.identity)+R"(},"contradictionProbes":)"+contradictionProbes+R"(,"initialSnapshot":)"+SnapshotJson(initial)+R"(,"confirmationSnapshot":)"+SnapshotJson(confirmation)+R"()"+entrySuffix+R"(,"evidenceLevel":"E1"})";
    if (payload.size()>1024U*1024U) { payload.clear(); error=ErrorCode::NativeApiFailure; return false; }
    return true;
  } catch (...) { payload.clear(); error=ErrorCode::NativeApiFailure; return false; }
}

bool ObserveWindowsRoot(const TrustedHostTuple& host, std::string& payload, ErrorCode& error) noexcept {
  Fixture fixture;
  if (!DeriveFixture(fixture)) { payload.clear(); error = ErrorCode::FixtureContextInvalid; return false; }
  return ObserveWindowsRootAt(host, fixture, "observe-windows-root", true, payload, error);
}

bool ObservePalworldWorkshop(const TrustedHostTuple& host, const std::string& selectedRootPath,
                             std::string& payload, ErrorCode& error) noexcept {
  payload.clear();
  error = ErrorCode::NativeApiFailure;
  try {
    if (host.majorVersion != 10U || host.minorVersion != 0U || host.buildNumber != 26300U ||
        host.productType == nullptr || host.nativeMachine == nullptr ||
        std::string_view(host.productType) != "workstation" ||
        std::string_view(host.nativeMachine) != "amd64") {
      error = ErrorCode::HostTupleUnsupported;
      return false;
    }

    Fixture selected;
    if (!DeriveRoot(selectedRootPath, selected)) {
      error = ErrorCode::FixtureContextInvalid;
      return false;
    }
    std::vector<std::wstring> workshopComponents;
    if (!DeriveWorkshopComponents(selected, workshopComponents)) {
      error = ErrorCode::FixtureContextInvalid;
      return false;
    }
    if (!ValidateWorkshopVolume(selected.driveRoot, error)) return false;

    WorkshopChain selectedChain;
    if (!OpenDirectoryChain(selected, selected.rootComponents, FileIdentity{},
                            std::numeric_limits<std::size_t>::max(), selectedChain, error)) {
      return false;
    }
    Pass selectedPass;
    selectedPass.root = selectedChain.objects.back();
    if (!FinalPathCorrelation(selectedChain.finalHandle, selected.rootPath, selectedPass, error)) {
      return false;
    }

    const std::size_t steamAppsIndex = selected.rootComponents.size() - 3U;
    const std::size_t workshopIndex = workshopComponents.size() - 3U;
    WorkshopChain workshopChain;
    if (!OpenDirectoryChain(selected, workshopComponents, selectedChain.objects[0].identity,
                            workshopIndex, workshopChain, error)) {
      if (error == ErrorCode::RequiredObjectMissing) {
        const bool selectedClosed = selectedChain.finalHandle.Close();
        if (!selectedClosed) error = ErrorCode::NativeApiFailure;
        if (selectedClosed && !MakeWorkshopPayload(selected, false, {}, payload)) {
          error = ErrorCode::NativeApiFailure;
          return false;
        }
        return selectedClosed;
      }
      return false;
    }

    if (!IdentitiesEqual(selectedChain.objects[0].identity, workshopChain.objects[0].identity)) {
      error = ErrorCode::VolumeMismatch;
      return false;
    }
    if (selectedChain.objects.size() <= 1U + steamAppsIndex ||
        workshopChain.objects.size() <= 1U + steamAppsIndex ||
        !IdentitiesEqual(selectedChain.objects[steamAppsIndex].identity,
                         workshopChain.objects[steamAppsIndex].identity) ||
        !IdentitiesEqual(selectedChain.objects[steamAppsIndex + 1U].identity,
                         workshopChain.objects[steamAppsIndex + 1U].identity)) {
      error = ErrorCode::IdentityMismatch;
      return false;
    }

    Pass workshopPass;
    workshopPass.root = workshopChain.objects.back();
    const std::wstring derivedPath = JoinDosPath(selected.driveRoot, workshopComponents);
    if (!FinalPathCorrelation(workshopChain.finalHandle, derivedPath, workshopPass, error)) {
      return false;
    }
    const palguard::p0::B1DirectoryObservation listing =
        palguard::p0::ObserveP2DirectoryBounded(workshopChain.finalHandle,
                                                 palguard::p0::kP2MaximumEntriesPerCase);
    const bool workshopClosed = workshopChain.finalHandle.Close();
    const bool selectedClosed = selectedChain.finalHandle.Close();
    if (!workshopClosed || !selectedClosed) {
      error = ErrorCode::NativeApiFailure;
      return false;
    }
    if (!listing.success || !listing.complete) {
      error = listing.error.family == palguard::p0::ErrorFamily::ObservationLimitExceeded
                  ? ErrorCode::EnumerationLimitExceeded
                  : ErrorCode::NativeApiFailure;
      return false;
    }
    if (!MakeWorkshopPayload(selected, true, listing.entries, payload)) {
      error = ErrorCode::NativeApiFailure;
      return false;
    }
    return true;
  } catch (...) {
    payload.clear();
    error = ErrorCode::NativeApiFailure;
    return false;
  }
}

bool ObservePalworldRoot(const TrustedHostTuple& host, const std::string& rootPath,
                         std::string& payload, ErrorCode& error) noexcept {
  Fixture fixture;
  if (!DeriveRoot(rootPath, fixture)) { payload.clear(); error = ErrorCode::FixtureContextInvalid; return false; }
  return ObserveWindowsRootAt(host, fixture, "observe-palworld-root", false, payload, error);
}

bool ObservePalworldUe4ssRuntime(const TrustedHostTuple& host, const std::string& selectedRootPath,
                                std::string& payload, ErrorCode& error) noexcept {
  payload.clear();
  error = ErrorCode::NativeApiFailure;
  try {
    if (host.majorVersion != 10U || host.minorVersion != 0U || host.buildNumber != 26300U ||
        host.productType == nullptr || host.nativeMachine == nullptr ||
        std::string_view(host.productType) != "workstation" ||
        std::string_view(host.nativeMachine) != "amd64") {
      error = ErrorCode::HostTupleUnsupported;
      return false;
    }
#if !defined(_WIN64)
    error = ErrorCode::HostTupleUnsupported;
    return false;
#endif
    Fixture selected;
    if (!DeriveRoot(selectedRootPath, selected)) {
      error = ErrorCode::FixtureContextInvalid;
      return false;
    }

    std::uint32_t processCount = 0U;
    std::vector<std::string> modulePaths;
    if (!CapturePalworldRuntimeModules(processCount, modulePaths)) {
      error = ErrorCode::NativeApiFailure;
      return false;
    }
    const std::string rootLocator = Escape(Narrow(selected.rootPath));
    if (rootLocator.empty()) {
      error = ErrorCode::FixtureContextInvalid;
      return false;
    }

    payload = R"({"protocolVersion":1,"operation":"observe-palworld-ue4ss-runtime","status":"ok","complete":true,"rootLocator":")";
    payload += rootLocator;
    payload += R"(","observedProcessCount":)";
    payload += std::to_string(processCount);
    payload += R"(,"modulePaths":[)";
    for (std::size_t index = 0U; index < modulePaths.size(); ++index) {
      const std::string escapedPath = Escape(modulePaths[index]);
      if (escapedPath.empty()) {
        payload.clear();
        error = ErrorCode::NativeApiFailure;
        return false;
      }
      if (index != 0U) payload.push_back(',');
      payload.push_back('"');
      payload += escapedPath;
      payload.push_back('"');
    }
    payload += "]}";
    if (payload.size() > 1024U * 1024U) {
      payload.clear();
      error = ErrorCode::NativeApiFailure;
      return false;
    }
    error = ErrorCode::NativeApiFailure;
    return true;
  } catch (...) {
    payload.clear();
    error = ErrorCode::NativeApiFailure;
    return false;
  }
}

}  // namespace palguard::b5
