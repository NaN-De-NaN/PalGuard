#include "b1_protocol.hpp"

#include <array>
#include <iostream>
#include <string>
#include <utility>
#include <vector>

#include <windows.h>

#include "p0_identity.hpp"
#include "p0_root_open.hpp"
#include "p2_enumeration.hpp"

namespace palguard::b1 {
namespace {

using palguard::p0::B1DirectoryObservation;
using palguard::p0::B1EntryObservation;
using palguard::p0::FileIdentity;
using palguard::p0::QueryFileIdInfoTwice;
using palguard::p0::QueryTagInfo;
using palguard::p0::SupportState;
using palguard::p0::TagObservation;
using palguard::p0::WinHandle;

struct RootObservation final {
  bool contextPresent = false;
  bool success = false;
  WinHandle bootstrapParent{};
  WinHandle handle{};
  TagObservation tag{};
  palguard::p0::IdentityPairResult identity{};
};

[[nodiscard]] std::string HexId(const std::array<std::uint8_t, 16>& value) noexcept {
  constexpr char digits[] = "0123456789abcdef";
  std::string result;
  result.reserve(value.size() * 2U);
  for (const std::uint8_t byte : value) {
    result.push_back(digits[(byte >> 4U) & 0x0FU]);
    result.push_back(digits[byte & 0x0FU]);
  }
  return result;
}

[[nodiscard]] std::string HexUint64(const std::uint64_t value) noexcept {
  constexpr char digits[] = "0123456789abcdef";
  std::string result(16U, '0');
  for (std::size_t index = 0U; index < result.size(); ++index) {
    const std::size_t shift = (result.size() - index - 1U) * 4U;
    result[index] = digits[(value >> shift) & 0x0FU];
  }
  return result;
}

[[nodiscard]] std::string Escape(const std::string_view value) noexcept {
  return EscapeJsonString(value);
}

[[nodiscard]] bool RemoveExpectedDirectory(std::wstring& path,
                                           const std::wstring_view expectedName) noexcept {
  const std::size_t separator = path.find_last_of(L"\\/");
  if (separator == std::wstring::npos || path.substr(separator + 1U) != expectedName) return false;
  path.resize(separator);
  return true;
}

[[nodiscard]] bool ValidateDirectoryPrefix(const std::wstring& path) noexcept {
  const HANDLE raw = CreateFileW(path.c_str(), palguard::p0::profile::kRootBootstrapDesiredAccess,
                                 palguard::p0::profile::kRootBootstrapShareMode, nullptr,
                                 palguard::p0::profile::kRootBootstrapCreationDisposition,
                                 palguard::p0::profile::kRootBootstrapFlags | FILE_FLAG_OPEN_REPARSE_POINT,
                                 nullptr);
  if (raw == INVALID_HANDLE_VALUE) return false;
  WinHandle handle(raw);
  const TagObservation tag = QueryTagInfo(handle.get());
  const palguard::p0::IdentityPairResult identity = QueryFileIdInfoTwice(handle.get());
  const bool valid = tag.success && identity.success && identity.identical &&
                     (tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U &&
                     (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) == 0U && tag.reparseTag == 0U;
  const bool closed = handle.Close();
  return valid && closed;
}

[[nodiscard]] bool ValidateFixedAncestorChain(const std::wstring& fixtureParent) noexcept {
  if (fixtureParent.size() < 3U ||
      !((fixtureParent[0] >= L'A' && fixtureParent[0] <= L'Z') ||
        (fixtureParent[0] >= L'a' && fixtureParent[0] <= L'z')) ||
      fixtureParent[1] != L':' || fixtureParent[2] != L'\\' ||
      fixtureParent.find(L'/') != std::wstring::npos) {
    return false;
  }
  std::wstring current = fixtureParent.substr(0U, 3U);
  if (!ValidateDirectoryPrefix(current)) return false;
  std::size_t cursor = 3U;
  while (cursor < fixtureParent.size()) {
    const std::size_t separator = fixtureParent.find(L'\\', cursor);
    const std::size_t end = separator == std::wstring::npos ? fixtureParent.size() : separator;
    if (end == cursor) return false;
    const std::wstring_view component(fixtureParent.data() + cursor, end - cursor);
    if (component == L"." || component == L".." || component.find(L':') != std::wstring::npos) return false;
    if (current.back() != L'\\') current.push_back(L'\\');
    current.append(component);
    if (!ValidateDirectoryPrefix(current)) return false;
    if (separator == std::wstring::npos) break;
    cursor = separator + 1U;
    if (cursor == fixtureParent.size()) return false;
  }
  return current == fixtureParent;
}

[[nodiscard]] bool DeriveFixedFixtureParent(std::wstring& fixtureParent) noexcept {
  std::array<wchar_t, 32768> modulePath{};
  const DWORD length = GetModuleFileNameW(nullptr, modulePath.data(), static_cast<DWORD>(modulePath.size()));
  if (length == 0U || length >= modulePath.size()) return false;
  std::wstring path(modulePath.data(), length);
  const std::size_t separator = path.find_last_of(L"\\/");
  if (separator == std::wstring::npos || path.substr(separator + 1U) != L"b1_helper.exe") return false;
  path.resize(separator);
  if (!RemoveExpectedDirectory(path, L"Release") || !RemoveExpectedDirectory(path, L"b1") ||
      !RemoveExpectedDirectory(path, L"windows-primitive-p0-build") || !RemoveExpectedDirectory(path, L"tmp")) {
    return false;
  }
  fixtureParent = path + L"\\tmp\\b1-native-helper-fixture";
  const bool valid = ValidateFixedAncestorChain(fixtureParent);
  return valid;
}

[[nodiscard]] RootObservation OpenSyntheticRoot() noexcept {
  RootObservation result;
  std::array<wchar_t, 256> componentBuffer{};
  const DWORD componentLength = GetEnvironmentVariableW(L"PALGUARD_B1_SYNTHETIC_ROOT_COMPONENT",
                                                         componentBuffer.data(),
                                                         static_cast<DWORD>(componentBuffer.size()));
  if (componentLength == 0U || componentLength >= componentBuffer.size()) return result;
  const std::wstring component(componentBuffer.data(), componentLength);
  if (!palguard::p0::IsValidP2Component(component)) return result;

  std::wstring fixtureParent;
  if (!DeriveFixedFixtureParent(fixtureParent)) return result;
  const HANDLE rawParent = CreateFileW(fixtureParent.c_str(), palguard::p0::profile::kRootBootstrapDesiredAccess,
                                       palguard::p0::profile::kRootBootstrapShareMode, nullptr,
                                       palguard::p0::profile::kRootBootstrapCreationDisposition,
                                       palguard::p0::profile::kRootBootstrapFlags | FILE_FLAG_OPEN_REPARSE_POINT,
                                       nullptr);
  if (rawParent == INVALID_HANDLE_VALUE) return result;
  result.bootstrapParent = WinHandle(rawParent);
  const TagObservation parentTag = QueryTagInfo(result.bootstrapParent.get());
  const palguard::p0::IdentityPairResult parentIdentity = QueryFileIdInfoTwice(result.bootstrapParent.get());
  if (!parentTag.success || !parentIdentity.success || !parentIdentity.identical ||
      (parentTag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0U ||
      (parentTag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0U || parentTag.reparseTag != 0U) {
    static_cast<void>(result.bootstrapParent.Close());
    return result;
  }
  result.contextPresent = true;
  palguard::p0::P2DirectoryOpenResult child =
      palguard::p0::OpenP2DirectoryRelative(result.bootstrapParent, component);
  if (!child.success) {
    static_cast<void>(result.bootstrapParent.Close());
    return result;
  }
  result.handle = std::move(child.handle);
  result.tag = child.tag;
  result.identity = child.identity;
  result.success = true;
  return result;
}

[[nodiscard]] bool TryMakeSuccessResponse(const Request& request,
                                          const RootObservation& root,
                                          const B1DirectoryObservation& directory,
                                          std::string& response) noexcept {
  try {
    response.clear();
    const std::string escapedRequestId = Escape(request.requestId);
    if (escapedRequestId.empty()) return false;
    response = R"({"protocolVersion":1,"requestId":")";
    response += escapedRequestId;
    response += R"(","operation":"observe-directory","status":"ok","complete":true,"root":{"objectKind":"directory","fileAttributes":)";
    response += std::to_string(root.tag.fileAttributes);
    response += R"(,"reparseTag":)";
    response += std::to_string(root.tag.reparseTag);
    response += R"(,"identity":{"volumeSerialNumber":")";
    response += HexUint64(root.identity.first.volumeSerialNumber);
    response += R"(","fileId128":")";
    response += HexId(root.identity.first.fileId128);
    response += R"("},"identityStable":true},"entries":[)";
    for (std::size_t index = 0U; index < directory.entries.size(); ++index) {
      if (index != 0U) response.push_back(',');
      const B1EntryObservation& entry = directory.entries[index];
      const std::string escapedName = Escape(entry.component);
      if (escapedName.empty()) return false;
      response += R"({"name":")";
      response += escapedName;
      response += R"(","objectKind":")";
      response += entry.reopenedObjectKind;
      response += R"(","fileAttributes":)";
      response += std::to_string(entry.reopenedAttributes);
      response += R"(,"reparseTag":)";
      response += std::to_string(entry.reopenedReparseTag);
      response += R"(,"candidateFileId128":")";
      response += HexId(entry.candidateFileId128);
      response += R"(","parentHandleValid":true,"reopenAttempted":true,"reopenSucceeded":true,"candidateMatchesHandle":true,"childClosed":true,"pathFallback":false})";
    }
    response += "]}";
    return true;
  } catch (...) {
    response.clear();
    return false;
  }
}

[[nodiscard]] std::string ReadRequest(bool& oversized) noexcept {
  oversized = false;
  std::vector<char> buffer(kMaxRequestBytes + 1U, '\0');
  std::cin.read(buffer.data(), static_cast<std::streamsize>(buffer.size()));
  const std::streamsize count = std::cin.gcount();
  if (count < 0) return {};
  if (static_cast<std::size_t>(count) > kMaxRequestBytes) {
    oversized = true;
    return {};
  }
  return std::string(buffer.data(), static_cast<std::size_t>(count));
}

[[nodiscard]] int Emit(const std::string& response) noexcept {
  std::cout.write(response.data(), static_cast<std::streamsize>(response.size()));
  std::cout.flush();
  return 0;
}

}  // namespace
}  // namespace palguard::b1

int main() {
  using namespace palguard::b1;
  bool oversized = false;
  const std::string input = ReadRequest(oversized);
  Request request;
  ErrorCode error = ErrorCode::InvalidRequest;
  if (oversized) return Emit(MakeErrorResponse(request, ErrorCode::RequestTooLarge));
  if (!ParseRequest(input, request, error)) return Emit(MakeErrorResponse(request, error));

  RootObservation root = OpenSyntheticRoot();
  if (!root.contextPresent) return Emit(MakeErrorResponse(request, ErrorCode::InvalidRootContext));
  if (!root.success) return Emit(MakeErrorResponse(request, ErrorCode::RootObservationFailed));
  B1DirectoryObservation directory = palguard::p0::ObserveP2DirectoryBounded(root.handle, kMaxEntries);
  const bool rootClosed = root.handle.Close();
  const bool parentClosed = root.bootstrapParent.Close();
  if (!rootClosed || !parentClosed) return Emit(MakeErrorResponse(request, ErrorCode::NativeObservationFailed));
  if (!directory.success || !directory.complete) {
    const ErrorCode code = directory.error.family == palguard::p0::ErrorFamily::ObservationLimitExceeded
                               ? ErrorCode::EnumerationLimitExceeded
                               : ErrorCode::EnumerationFailed;
    return Emit(MakeErrorResponse(request, code));
  }
  std::string response;
  if (!TryMakeSuccessResponse(request, root, directory, response)) {
    return Emit(MakeErrorResponse(request, ErrorCode::InternalProtocolError));
  }
  if (response.size() > kMaxResponseBytes) return Emit(MakeErrorResponse(request, ErrorCode::ResponseLimitExceeded));
  return Emit(response);
}
