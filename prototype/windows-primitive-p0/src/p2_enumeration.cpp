#include "p2_enumeration.hpp"
#include "evidence.hpp"

#include <algorithm>
#include <cstddef>
#include <cstring>
#include <limits>
#include <set>
#include <utility>

#include <winternl.h>

namespace palguard::p0 {
namespace {

constexpr ULONG kFileIdExtdDirectoryInfo = 0x13U;
constexpr ULONG kFileIdExtdDirectoryRestartInfo = 0x14U;
constexpr DWORD kErrorNoMoreFiles = ERROR_NO_MORE_FILES;
constexpr DWORD kErrorInsufficientBuffer = ERROR_INSUFFICIENT_BUFFER;
constexpr DWORD kErrorMoreData = ERROR_MORE_DATA;
constexpr DWORD kErrorInvalidFunction = ERROR_INVALID_FUNCTION;
constexpr DWORD kErrorInvalidParameter = ERROR_INVALID_PARAMETER;
constexpr DWORD kErrorNotSupported = ERROR_NOT_SUPPORTED;
constexpr ULONG kFileDirectoryFile = 0x00000001UL;
constexpr ULONG kFileOpenReparsePoint = 0x00200000UL;
constexpr ULONG kFileSynchronousIoNonalert = 0x00000020UL;
constexpr ULONG kObjCaseInsensitive = 0x00000040UL;
constexpr ULONG kObjDontReparse = 0x00001000UL;
constexpr ACCESS_MASK kDirectoryDesiredAccess = FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE;
constexpr ACCESS_MASK kEntryDesiredAccess = FILE_READ_ATTRIBUTES | SYNCHRONIZE;
constexpr ULONG kShareAccess = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
constexpr ULONG kCreateDisposition = 0x00000001UL;
constexpr std::size_t kMaximumGrowths = 8U;
constexpr std::size_t kAlignment = 8U;

[[nodiscard]] bool IsSuccess(const NTSTATUS status) noexcept { return status >= 0; }

[[nodiscard]] bool IsNonZeroId(const std::array<std::uint8_t, 16>& id) noexcept {
  return std::any_of(id.begin(), id.end(), [](const std::uint8_t value) { return value != 0U; });
}

[[nodiscard]] bool IsUnsupportedWin32Error(const DWORD error) noexcept {
  return error == kErrorInvalidFunction || error == kErrorInvalidParameter || error == kErrorNotSupported;
}

[[nodiscard]] std::string ToUtf8(const std::wstring_view value) noexcept {
  if (value.empty() || value.size() > static_cast<std::size_t>(std::numeric_limits<int>::max())) return {};
  const int length = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.data(), static_cast<int>(value.size()),
                                         nullptr, 0, nullptr, nullptr);
  if (length <= 0) return {};
  std::string result(static_cast<std::size_t>(length), '\0');
  if (WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, value.data(), static_cast<int>(value.size()), result.data(),
                          length, nullptr, nullptr) != length) return {};
  return result;
}

[[nodiscard]] bool IsReservedDosName(const std::wstring_view component) noexcept {
  std::size_t end = component.find(L'.');
  if (end == std::wstring_view::npos) end = component.size();
  if (end == 0U) return false;
  std::wstring base(component.substr(0U, end));
  std::transform(base.begin(), base.end(), base.begin(), [](const wchar_t value) {
    return (value >= L'a' && value <= L'z') ? static_cast<wchar_t>(value - L'a' + L'A') : value;
  });
  if (base == L"CON" || base == L"PRN" || base == L"AUX" || base == L"NUL") return true;
  if (base.size() == 4U && (base.rfind(L"COM", 0U) == 0U || base.rfind(L"LPT", 0U) == 0U) &&
      base[3] >= L'1' && base[3] <= L'9') return true;
  return false;
}

[[nodiscard]] bool IsValidUtf16(const std::wstring_view value) noexcept {
  for (std::size_t index = 0U; index < value.size(); ++index) {
    const wchar_t unit = value[index];
    if (unit >= 0xD800 && unit <= 0xDBFF) {
      if (index + 1U >= value.size() || value[index + 1U] < 0xDC00 || value[index + 1U] > 0xDFFF) return false;
      ++index;
    } else if (unit >= 0xDC00 && unit <= 0xDFFF) {
      return false;
    }
  }
  return true;
}

[[nodiscard]] OperationError P2NtError(const NTSTATUS status) noexcept {
  OperationError error = MakeNtStatusError(static_cast<std::int32_t>(status));
  error.rawWin32Error = RtlNtStatusToDosError(status);
  error.hasRawWin32Error = true;
  if (status == static_cast<NTSTATUS>(0xC00000BBU) || status == static_cast<NTSTATUS>(0xC0000010U)) {
    error.supportState = SupportState::Unsupported;
    error.family = ErrorFamily::CapabilityUnsupported;
  }
  return error;
}

[[nodiscard]] bool IsDirectory(const TagObservation& tag) noexcept {
  return tag.success && (tag.fileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0U;
}

[[nodiscard]] bool IsOrdinary(const TagObservation& tag) noexcept {
  return tag.success && (tag.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) == 0U && tag.reparseTag == 0U;
}

[[nodiscard]] P2DirectoryOpenResult OpenP2Relative(const WinHandle& retainedRoot,
                                                     const std::wstring_view component,
                                                     const bool directoryOnly) noexcept {
  P2DirectoryOpenResult result;
  if (!retainedRoot.valid() || !IsValidP2Component(component) ||
      component.size() > std::numeric_limits<USHORT>::max() / sizeof(wchar_t)) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  UNICODE_STRING name{};
  name.Buffer = const_cast<PWSTR>(component.data());
  name.Length = static_cast<USHORT>(component.size() * sizeof(wchar_t));
  name.MaximumLength = name.Length;
  OBJECT_ATTRIBUTES attributes{};
  attributes.Length = sizeof(attributes);
  attributes.RootDirectory = retainedRoot.get();
  attributes.ObjectName = &name;
  attributes.Attributes = kObjCaseInsensitive | kObjDontReparse;
  IO_STATUS_BLOCK ioStatus{};
  HANDLE rawHandle = nullptr;
  const ULONG options = kFileOpenReparsePoint | kFileSynchronousIoNonalert |
                        (directoryOnly ? kFileDirectoryFile : 0U);
  const NTSTATUS status = NtCreateFile(&rawHandle,
                                       directoryOnly ? kDirectoryDesiredAccess : kEntryDesiredAccess,
                                       &attributes, &ioStatus, nullptr, 0U, kShareAccess, kCreateDisposition,
                                       options, nullptr, 0U);
  if (!IsSuccess(status)) {
    result.error = P2NtError(status);
    return result;
  }
  result.handle = WinHandle(rawHandle);
  if (!result.handle.valid()) {
    result.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
    return result;
  }
  result.tag = QueryTagInfo(result.handle.get());
  if (!result.tag.success) {
    result.error = result.tag.error;
    static_cast<void>(result.handle.Close());
    return result;
  }
  result.identity = QueryFileIdInfoTwice(result.handle.get());
  if (!result.identity.success || !result.identity.identical) {
    result.error = result.identity.error;
    static_cast<void>(result.handle.Close());
    return result;
  }
  if (!IsOrdinary(result.tag) || (directoryOnly && !IsDirectory(result.tag)) ||
      (!directoryOnly && !result.tag.success)) {
    result.error = MakeInputError(ErrorFamily::ObjectTypeRejected);
    static_cast<void>(result.handle.Close());
    return result;
  }
  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  return result;
}

[[nodiscard]] std::string LowerAscii(const std::string_view value) {
  std::string result(value);
  for (char& character : result) {
    if (character >= 'A' && character <= 'Z') character = static_cast<char>(character - 'A' + 'a');
  }
  return result;
}

[[nodiscard]] bool Id128Equal(const std::array<std::uint8_t, 16>& left,
                              const std::array<std::uint8_t, 16>& right) noexcept {
  return left == right;
}

[[nodiscard]] SupportState AggregateState(const std::vector<P2CaseObservation>& cases) noexcept {
  bool hasUnsupported = false;
  bool hasUnverified = false;
  for (const P2CaseObservation& item : cases) {
    if (item.supportState == SupportState::Failed) return SupportState::Failed;
    if (item.supportState == SupportState::BlockedSetup) return SupportState::BlockedSetup;
    if (item.supportState == SupportState::Unsupported) hasUnsupported = true;
    if (item.supportState == SupportState::Unverified) hasUnverified = true;
  }
  if (hasUnsupported) return SupportState::Unsupported;
  if (hasUnverified) return SupportState::Unverified;
  return SupportState::Supported;
}

[[nodiscard]] bool IsShortage(const DWORD error) noexcept {
  return error == kErrorInsufficientBuffer || error == kErrorMoreData;
}

[[nodiscard]] bool IsProtocolDot(const std::wstring_view component) noexcept {
  return component == L"." || component == L"..";
}

}  // namespace

bool IsValidP2Component(const std::wstring_view component) noexcept {
  if (component.empty() || component.size() > 255U || component.size() > kP2MaximumComponentBytes / sizeof(wchar_t) ||
      !IsValidUtf16(component) || component == L"." || component == L".." || component.front() == L'.' ||
      component.back() == L'.' || component.back() == L' ') return false;
  for (const wchar_t value : component) {
    if (value < 0x20 || value == L'\\' || value == L'/' || value == L':' || value == L'*' || value == L'?' ||
        value == L'"' || value == L'<' || value == L'>' || value == L'|') return false;
  }
  return !IsReservedDosName(component);
}

bool ParseP2DirectoryBuffer(const std::vector<std::uint8_t>& buffer,
                            std::vector<P2ParsedDirectoryEntry>& entries,
                            std::uint64_t& bytesConsumed,
                            OperationError& error) noexcept {
  entries.clear();
  bytesConsumed = 0U;
  error = {};
  try {
    const std::size_t headerSize = offsetof(FILE_ID_EXTD_DIR_INFO, FileName);
    if (buffer.size() < headerSize) {
      error = MakeInputError(ErrorFamily::ArtifactIncomplete);
      return false;
    }
    std::size_t offset = 0U;
    std::uint64_t records = 0U;
    for (;;) {
      if (records >= kP2MaximumParsedRecords || offset > buffer.size() || buffer.size() - offset < headerSize) {
        error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
        return false;
      }
      ++records;
      const auto* info = reinterpret_cast<const FILE_ID_EXTD_DIR_INFO*>(buffer.data() + offset);
      const std::uint64_t next = info->NextEntryOffset;
      const std::uint64_t nameBytes = info->FileNameLength;
      if ((nameBytes & 1U) != 0U || nameBytes == 0U || nameBytes > kP2MaximumComponentBytes ||
          nameBytes > std::numeric_limits<std::size_t>::max() - headerSize) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      const std::size_t nameEnd = offset + headerSize + static_cast<std::size_t>(nameBytes);
      if (nameEnd < offset || nameEnd > buffer.size()) {
        error = MakeInputError(ErrorFamily::ArtifactIncomplete);
        return false;
      }
      const std::size_t alignedEnd = (nameEnd + (kAlignment - 1U)) & ~(kAlignment - 1U);
      if (alignedEnd < nameEnd || alignedEnd > buffer.size()) {
        error = MakeInputError(ErrorFamily::ArtifactIncomplete);
        return false;
      }
      const std::size_t span = next == 0U ? alignedEnd - offset : static_cast<std::size_t>(next);
      if (next != 0U && (next < headerSize + nameBytes || next > buffer.size() - offset || next == 0U)) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      if (span == 0U || offset + span <= offset || offset + span > buffer.size()) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      const auto* name = reinterpret_cast<const wchar_t*>(buffer.data() + offset + headerSize);
      const std::wstring_view component(name, static_cast<std::size_t>(nameBytes / sizeof(wchar_t)));
      if (!IsValidUtf16(component)) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      std::array<std::uint8_t, 16> id{};
      std::memcpy(id.data(), info->FileId.Identifier, id.size());
      if (!IsNonZeroId(id)) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      if (IsProtocolDot(component)) {
        // Protocol entries are observable but are intentionally not candidates.
      } else {
        if (!IsValidP2Component(component)) {
          error = MakeInputError(ErrorFamily::InputInvalid);
          return false;
        }
        if (entries.size() >= kP2MaximumEntriesPerCase) {
          error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          return false;
        }
        P2ParsedDirectoryEntry entry;
        entry.component.assign(component);
        entry.candidateAttributes = info->FileAttributes;
        entry.candidateReparseTag = info->ReparsePointTag;
        entry.candidateFileId128 = id;
        entries.push_back(std::move(entry));
      }
      bytesConsumed = offset + span;
      if (next == 0U) {
        for (std::size_t tail = alignedEnd; tail < buffer.size(); ++tail) {
          if (buffer[tail] != 0U) {
            error = MakeInputError(ErrorFamily::InputInvalid);
            return false;
          }
        }
        return true;
      }
      if (static_cast<std::size_t>(next) < span || offset + static_cast<std::size_t>(next) <= offset) {
        error = MakeInputError(ErrorFamily::InputInvalid);
        return false;
      }
      offset += static_cast<std::size_t>(next);
    }
  } catch (...) {
    error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    entries.clear();
    bytesConsumed = 0U;
    return false;
  }
}

P2DirectoryOpenResult OpenP2DirectoryRelative(const WinHandle& retainedRoot,
                                               const std::wstring_view component) noexcept {
  return OpenP2Relative(retainedRoot, component, true);
}

P2RunObservation ObserveP2(const P2Manifest& manifest) noexcept {
  P2RunObservation observation;
  try {
    observation.evidenceSink = OpenRootBootstrap(manifest.evidencePath, manifest.expectedEvidenceSinkIdentity);
    if (!observation.evidenceSink.success) {
      observation.supportState = observation.evidenceSink.error.supportState;
      observation.error = observation.evidenceSink.error;
      return observation;
    }
    observation.root = OpenRootBootstrap(manifest.labRootPath, manifest.expectedRootIdentity);
    if (!observation.root.success) {
      observation.supportState = observation.root.error.supportState;
      observation.error = observation.root.error;
      static_cast<void>(observation.evidenceSink.handle.Close());
      return observation;
    }
    bool failed = false;
    for (const P2ManifestCase& manifestCase : manifest.cases) {
      P2CaseObservation current;
      current.manifestCase = manifestCase;
      current.directory = OpenP2DirectoryRelative(observation.root.handle, ToWideAscii(manifestCase.directoryComponent));
      if (!current.directory.success) {
        current.supportState = current.directory.error.supportState;
        current.error = current.directory.error;
        failed = true;
        observation.cases.push_back(std::move(current));
        continue;
      }
      if (!IdentitiesEqual(current.directory.identity.first, manifestCase.expectedDirectoryIdentity) ||
          !IsDirectory(current.directory.tag) || !IsOrdinary(current.directory.tag)) {
        current.supportState = SupportState::Failed;
        current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
        failed = true;
        static_cast<void>(current.directory.handle.Close());
        observation.cases.push_back(std::move(current));
        continue;
      }
      std::vector<P2ParsedDirectoryEntry> finalEntries;
      const bool isSmallBuffer = manifestCase.caseId == "LAB-ENUM-02";
      const bool isRestart = manifestCase.caseId == "LAB-ENUM-03";
      const std::uint64_t initialCapacity = isSmallBuffer ? 64U : (isRestart ? 256U : 4096U);
      std::uint64_t capacity = initialCapacity;
      std::size_t growths = 0U;
      std::size_t informationClass = kFileIdExtdDirectoryInfo;
      bool restartRequested = false;
      bool firstCall = true;
      std::wstring restartFirst;
      bool done = false;
      while (!done) {
        if (current.calls.size() >= kP2MaximumEnumerationCallsPerCase) {
          current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          current.supportState = SupportState::Failed;
          failed = true;
          break;
        }
        std::vector<std::uint8_t> buffer(static_cast<std::size_t>(capacity), 0U);
        P2EnumerationCall call;
        call.caseId = manifestCase.caseId;
        call.directoryIdentity = current.directory.identity.first;
        call.callIndex = current.calls.size();
        call.informationClass = static_cast<std::uint32_t>(informationClass);
        call.restartRequested = restartRequested;
        call.bufferCapacity = capacity;
        SetLastError(ERROR_SUCCESS);
        const BOOL raw = GetFileInformationByHandleEx(current.directory.handle.get(),
                                                       static_cast<FILE_INFO_BY_HANDLE_CLASS>(informationClass),
                                                       buffer.data(), static_cast<DWORD>(buffer.size()));
        const DWORD rawError = raw ? ERROR_SUCCESS : GetLastError();
        call.rawSucceeded = raw != FALSE;
        call.rawWin32Error = rawError;
        call.hasRawWin32Error = !raw;
        std::vector<P2ParsedDirectoryEntry> parsed;
        std::uint64_t consumed = 0U;
        OperationError parseError;
        if (raw == FALSE && rawError == kErrorNoMoreFiles) {
          call.explicitEnd = true;
          call.supportState = SupportState::Supported;
          call.reasonCode = "EXPLICIT_END";
          current.calls.push_back(call);
          current.explicitEnd = true;
          done = true;
          continue;
        }
        if (raw == FALSE && IsShortage(rawError)) {
          call.supportState = SupportState::Supported;
          call.reasonCode = "BOUNDED_BUFFER_GROWTH";
          current.calls.push_back(call);
          if (growths >= kMaximumGrowths || capacity >= kP2MaximumEnumerationBufferBytes) {
            current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
            current.supportState = SupportState::Unverified;
            current.error.family = ErrorFamily::ObservationLimitExceeded;
            failed = false;
            break;
          }
          ++growths;
          capacity = std::min<std::uint64_t>(kP2MaximumEnumerationBufferBytes, capacity * 2U);
          continue;
        }
        if (raw == FALSE) {
          call.supportState = IsUnsupportedWin32Error(rawError) ? SupportState::Unsupported : SupportState::Failed;
          call.reasonCode = IsUnsupportedWin32Error(rawError) ? "LAB_UNSUPPORTED_INFORMATION_CLASS" : "UNEXPECTED_WIN32_ERROR";
          current.calls.push_back(call);
          current.error = MakeWin32Error(rawError);
          current.error.supportState = call.supportState;
          if (call.supportState == SupportState::Unsupported) current.error.family = ErrorFamily::CapabilityUnsupported;
          if (call.supportState == SupportState::Failed) failed = true;
          break;
        }
        if (!ParseP2DirectoryBuffer(buffer, parsed, consumed, parseError)) {
          call.supportState = SupportState::Failed;
          call.reasonCode = "MALFORMED_DIRECTORY_RECORD";
          current.calls.push_back(call);
          current.error = parseError;
          failed = true;
          break;
        }
        call.bytesObserved = consumed;
        call.recordsObserved = parsed.size();
        call.supportState = SupportState::Supported;
        call.reasonCode = firstCall ? "RECORDS_OBSERVED" : "CONTINUATION_RECORDS";
        current.calls.push_back(call);
        if (parsed.empty()) {
          current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
          current.supportState = SupportState::Failed;
          failed = true;
          break;
        }
        if (isRestart && firstCall) {
          restartFirst = parsed.front().component;
          if (parsed.size() >= manifestCase.expectedEntries.size()) {
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.supportState = SupportState::Failed;
            failed = true;
            break;
          }
          firstCall = false;
          informationClass = kFileIdExtdDirectoryRestartInfo;
          restartRequested = true;
          capacity = 4096U;
          continue;
        }
        if (isRestart && restartRequested && finalEntries.empty() && parsed.front().component != restartFirst) {
          current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
          current.error.family = ErrorFamily::UnexpectedWin32Error;
          current.supportState = SupportState::Failed;
          failed = true;
          break;
        }
        finalEntries.insert(finalEntries.end(), parsed.begin(), parsed.end());
        if (finalEntries.size() > kP2MaximumEntriesPerCase) {
          current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          current.supportState = SupportState::Failed;
          failed = true;
          break;
        }
        firstCall = false;
      }
      if (!failed && current.error.supportState == SupportState::Unverified && !current.explicitEnd &&
          current.supportState == SupportState::Unverified) {
        if (!current.calls.empty() && current.calls.back().rawSucceeded && current.calls.back().recordsObserved > 0U) {
          // A bounded unsupported/unknown status is retained as UNVERIFIED; no retry-to-success is attempted.
        }
      }
      if (!failed && current.supportState != SupportState::Unsupported && current.error.family != ErrorFamily::ObservationLimitExceeded) {
        std::set<std::string> names;
        for (const P2ParsedDirectoryEntry& entry : finalEntries) {
          const std::string component = ToUtf8(entry.component);
          if (component.empty() || !names.insert(LowerAscii(component)).second) {
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.error.family = ErrorFamily::UnexpectedWin32Error;
            current.supportState = SupportState::Failed;
            failed = true;
            break;
          }
        }
      }
      if (!failed && current.supportState != SupportState::Unsupported && current.error.family != ErrorFamily::ObservationLimitExceeded) {
        if (finalEntries.size() != manifestCase.expectedEntries.size()) {
          current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
          current.error.family = ErrorFamily::ArtifactIncomplete;
          current.supportState = SupportState::Failed;
          failed = true;
        }
      }
      if (!failed && current.supportState != SupportState::Unsupported && current.error.family != ErrorFamily::ObservationLimitExceeded) {
        for (std::size_t index = 0U; index < finalEntries.size(); ++index) {
          const P2ParsedDirectoryEntry& entry = finalEntries[index];
          const std::string component = ToUtf8(entry.component);
          const auto expected = std::find_if(manifestCase.expectedEntries.begin(), manifestCase.expectedEntries.end(),
                                             [&](const P2ManifestEntry& item) { return item.component == component; });
          if (expected == manifestCase.expectedEntries.end()) {
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.error.family = ErrorFamily::ArtifactIncomplete;
            current.supportState = SupportState::Failed;
            failed = true;
            break;
          }
          P2CandidateObservation candidate;
          candidate.caseId = manifestCase.caseId;
          candidate.sequenceIndex = index;
          candidate.component = component;
          candidate.candidateAttributes = entry.candidateAttributes;
          candidate.candidateReparseTag = entry.candidateReparseTag;
          candidate.candidateFileId128 = entry.candidateFileId128;
          candidate.reopenAttempted = true;
          P2DirectoryOpenResult reopened = OpenP2Relative(current.directory.handle, entry.component, false);
          if (!reopened.success) {
            candidate.supportState = reopened.error.supportState;
            candidate.reasonCode = "LAB_ENTRY_DISAPPEARED";
            current.candidates.push_back(candidate);
            current.error = reopened.error;
            current.error.family = ErrorFamily::EntryNotFound;
            current.supportState = SupportState::Failed;
            failed = true;
            break;
          }
          candidate.reopenSucceeded = true;
          candidate.reopenedAttributes = reopened.tag.fileAttributes;
          candidate.reopenedReparseTag = reopened.tag.reparseTag;
          candidate.hasReopenedFileIdInfo = reopened.identity.success;
          candidate.reopenedFileIdInfo = reopened.identity.first;
          const bool directory = IsDirectory(reopened.tag);
          candidate.reopenedObjectKind = directory ? "directory" : "file";
          candidate.candidateMatchesHandle = reopened.identity.success && reopened.identity.identical &&
              reopened.identity.first.volumeSerialNumber == current.directory.identity.first.volumeSerialNumber &&
              Id128Equal(entry.candidateFileId128, reopened.identity.first.fileId128) &&
              IsOrdinary(reopened.tag) && IdentitiesEqual(reopened.identity.first, expected->expectedIdentity) &&
              candidate.reopenedObjectKind == expected->expectedObjectKind;
          candidate.supportState = candidate.candidateMatchesHandle ? SupportState::Supported : SupportState::Failed;
          candidate.reasonCode = candidate.candidateMatchesHandle ? "HANDLE_OBSERVATION_MATCH" : "LAB_ENUM_IDENTITY_MISMATCH";
          if (!reopened.handle.Close()) {
            candidate.handleClose = reopened.handle.close_result();
            candidate.supportState = SupportState::Failed;
            candidate.reasonCode = "HANDLE_CLOSE_FAILED";
          } else {
            candidate.handleClose = reopened.handle.close_result();
          }
          current.candidates.push_back(candidate);
          if (candidate.supportState != SupportState::Supported) {
            current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
            current.supportState = SupportState::Failed;
            failed = true;
            break;
          }
        }
      }
      if (!current.directory.handle.Close()) {
        current.error = MakeWin32Error(current.directory.handle.close_result().rawWin32Error);
        current.error.family = ErrorFamily::CleanupFailed;
        current.supportState = SupportState::Failed;
        failed = true;
      }
      if (!failed && current.supportState != SupportState::Unsupported && current.supportState != SupportState::Unverified) {
        current.manifestMatches = current.candidates.size() == manifestCase.expectedEntries.size();
        current.observationSucceeded = current.manifestMatches && current.explicitEnd;
        current.supportState = current.observationSucceeded ? SupportState::Supported : SupportState::Failed;
        if (!current.observationSucceeded) {
          current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
          failed = true;
        } else {
          current.error.supportState = SupportState::Supported;
          current.error.family = ErrorFamily::HostStateUnknown;
        }
      }
      if (current.supportState == SupportState::Unverified && current.error.family == ErrorFamily::HostStateUnknown) {
        current.error.supportState = SupportState::Unverified;
        current.error.family = ErrorFamily::ObservationLimitExceeded;
      }
      observation.cases.push_back(std::move(current));
    }
    if (!observation.root.handle.Close()) {
      observation.error = MakeWin32Error(observation.root.handle.close_result().rawWin32Error);
      observation.error.family = ErrorFamily::CleanupFailed;
      failed = true;
    }
    observation.observerHandlesClosed = observation.root.handle.close_result().succeeded && true;
    for (const P2CaseObservation& item : observation.cases) {
      if (item.directory.handle.close_result().attempted && !item.directory.handle.close_result().succeeded) observation.observerHandlesClosed = false;
      for (const P2CandidateObservation& candidate : item.candidates) {
        if (!candidate.handleClose.attempted || !candidate.handleClose.succeeded) observation.observerHandlesClosed = false;
      }
    }
    if (!observation.observerHandlesClosed) failed = true;
    observation.observationCompleted = true;
    observation.observationSucceeded = !failed;
    observation.supportState = failed ? SupportState::Failed : AggregateState(observation.cases);
    observation.error.supportState = observation.supportState;
    if (!failed) observation.error.family = observation.supportState == SupportState::Supported ? ErrorFamily::HostStateUnknown : ErrorFamily::CapabilityUnsupported;
    return observation;
  } catch (...) {
    observation.supportState = SupportState::Failed;
    observation.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    return observation;
  }
}

int RunP2(const int argc, wchar_t* const argv[]) noexcept {
  if (argc != 3 || argv == nullptr || argv[1] == nullptr || argv[2] == nullptr ||
      std::wstring_view(argv[1]) != L"--phase=P2") return 2;
  std::string runId;
  if (!ParseRunIdArgument(argv[2], runId)) return 2;
  P2ManifestReadResult manifest = ReadAndValidateP2Manifest(runId);
  if (!manifest.success || manifest.manifest.cases.size() != kP2MaximumCases) return 3;
  P2RunObservation observation = ObserveP2(manifest.manifest);
  observation.manifestClose = manifest.manifestClose;
  if (!manifest.manifestClose.succeeded) {
    observation.observationSucceeded = false;
    observation.supportState = SupportState::Failed;
    observation.error = MakeInputError(ErrorFamily::CleanupFailed);
  }
  const EvidenceBundleResult evidence = WriteP2EvidenceBundle(manifest.manifest, observation);
  if (!evidence.success || !observation.observationSucceeded || !observation.observerHandlesClosed) return 8;
  return 0;
}

}  // namespace palguard::p0