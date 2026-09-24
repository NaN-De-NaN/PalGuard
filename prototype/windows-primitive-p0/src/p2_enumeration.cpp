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
constexpr DWORD kErrorBadLength = ERROR_BAD_LENGTH;
constexpr NTSTATUS kStatusFileIsDirectory = static_cast<NTSTATUS>(0xC00000BAU);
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
                                                     const bool directoryOnly,
                                                     const std::string_view attemptKind) noexcept {
  P2DirectoryOpenResult result;
  if (!retainedRoot.valid() || !IsValidP2Component(component) ||
      component.size() > std::numeric_limits<USHORT>::max() / sizeof(wchar_t)) {
    result.failureStage = attemptKind == "DIRECTORY_RETRY" ? "DIRECTORY_RETRY" : "INITIAL_OPEN";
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
  result.fileOpenAttempted = !directoryOnly;
  result.directoryOpenAttempted = directoryOnly;
  const ULONG options = kFileOpenReparsePoint | kFileSynchronousIoNonalert |
                        (directoryOnly ? kFileDirectoryFile : 0U);
  P2OpenAttempt attempt;
  attempt.attemptKind = std::string(attemptKind);
  attempt.desiredAccess = directoryOnly ? kDirectoryDesiredAccess : kEntryDesiredAccess;
  attempt.shareMode = kShareAccess;
  attempt.creationDisposition = kCreateDisposition;
  attempt.openFlags = options;
  const NTSTATUS status = NtCreateFile(&rawHandle,
                                       directoryOnly ? kDirectoryDesiredAccess : kEntryDesiredAccess,
                                       &attributes, &ioStatus, nullptr, 0U, kShareAccess, kCreateDisposition,
                                       options, nullptr, 0U);
  if (!IsSuccess(status)) {
    result.error = P2NtError(status);
    attempt.succeeded = false;
    attempt.win32Error = result.error.rawWin32Error;
    result.openAttempts.push_back(attempt);
    result.failureStage = attemptKind == "DIRECTORY_RETRY" ? "DIRECTORY_RETRY" : "INITIAL_OPEN";
    return result;
  }

  attempt.succeeded = true;
  attempt.win32Error = 0U;
  result.openAttempts.push_back(attempt);
  result.directoryOpenSelected = directoryOnly;
  result.handle = WinHandle(rawHandle);
  result.handleCreated = result.handle.valid();
  result.handleOwnerState = result.handle.valid() ? P2DirectoryOpenResult::HandleOwnerState::Open
                                                  : P2DirectoryOpenResult::HandleOwnerState::Closed;
  if (!result.handle.valid()) {
    result.failureStage = "POST_OPEN_VALIDATION";
    result.validationWin32Error = 0U;
    result.hasValidationWin32Error = false;
    result.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
    return result;
  }
  result.tagQueryAttempted = true;
  result.tag = QueryTagInfo(result.handle.get());
  if (!result.tag.success) {
    result.failureStage = "POST_OPEN_VALIDATION";
    result.validationWin32Error = result.tag.error.hasRawWin32Error ? result.tag.error.rawWin32Error : 0U;
    result.hasValidationWin32Error = true;
    result.error = result.tag.error;
    static_cast<void>(result.CloseHandle());
    result.handleClose = result.handle.close_result();
    if (!result.handleClose.succeeded) result.failureStage = "HANDLE_CLOSE";
    return result;
  }
  result.identityQueryAttempted = true;
  result.identity = QueryFileIdInfoTwice(result.handle.get());
  if (!result.identity.success || !result.identity.identical) {
    result.failureStage = "POST_OPEN_VALIDATION";
    result.validationWin32Error = result.identity.error.hasRawWin32Error ? result.identity.error.rawWin32Error : 0U;
    result.hasValidationWin32Error = result.identity.error.hasRawWin32Error;
    result.error = result.identity.error;
    static_cast<void>(result.CloseHandle());
    result.handleClose = result.handle.close_result();
    if (!result.handleClose.succeeded) result.failureStage = "HANDLE_CLOSE";
    return result;
  }
  if (!IsOrdinary(result.tag) || (directoryOnly && !IsDirectory(result.tag)) ||
      (!directoryOnly && !result.tag.success)) {
    result.failureStage = "POST_OPEN_VALIDATION";
    result.validationWin32Error = 0U;
    result.hasValidationWin32Error = false;
    result.error = MakeInputError(ErrorFamily::ObjectTypeRejected);
    static_cast<void>(result.CloseHandle());
    result.handleClose = result.handle.close_result();
    if (!result.handleClose.succeeded) result.failureStage = "HANDLE_CLOSE";
    return result;
  }
  result.success = true;
  result.error.supportState = SupportState::Supported;
  result.error.family = ErrorFamily::HostStateUnknown;
  result.error.rawWin32Error = 0U;
  result.error.hasRawWin32Error = true;
  return result;
}
[[nodiscard]] bool IsDirectoryOpenProbeFailure(const OperationError& error) noexcept {
  return error.hasRawNtStatus && error.rawNtStatus == static_cast<std::int32_t>(kStatusFileIsDirectory);
}

[[nodiscard]] P2DirectoryOpenResult OpenP2CandidateRelative(const WinHandle& retainedRoot,
                                                            const std::wstring_view component) noexcept {
  P2DirectoryOpenResult fileResult = OpenP2Relative(retainedRoot, component, false, "INITIAL");
  if (fileResult.success || !IsDirectoryOpenProbeFailure(fileResult.error)) return fileResult;

  P2DirectoryOpenResult directoryResult = OpenP2Relative(retainedRoot, component, true, "DIRECTORY_RETRY");
  directoryResult.openAttempts.insert(directoryResult.openAttempts.begin(), fileResult.openAttempts.begin(),
                                      fileResult.openAttempts.end());
  directoryResult.fileOpenAttempted = fileResult.fileOpenAttempted;
  directoryResult.directoryOpenAttempted = true;
  directoryResult.directoryOpenSelected = directoryResult.success;
  return directoryResult;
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
  return error == kErrorInsufficientBuffer || error == kErrorMoreData || error == kErrorBadLength;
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
                            OperationError& error,
                            P2ParserTrace* trace) noexcept {
  entries.clear();
  bytesConsumed = 0U;
  error = {};
  if (trace != nullptr) *trace = {};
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
      if (trace != nullptr) trace->nextEntryOffsets.push_back(static_cast<std::uint32_t>(next));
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
        if (trace != nullptr) {
          trace->finalRecordOffset = offset;
          trace->accepted = true;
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
  return OpenP2Relative(retainedRoot, component, true, "INITIAL");
}

B1DirectoryObservation ObserveP2DirectoryBounded(const WinHandle& retainedRoot,
                                                  const std::uint64_t maximumEntries) noexcept {
  B1DirectoryObservation result;
  if (!retainedRoot.valid() || maximumEntries == 0U || maximumEntries > kP2MaximumEntriesPerCase) {
    result.error = MakeInputError(ErrorFamily::InputInvalid);
    return result;
  }
  try {
    std::uint64_t capacity = 4096U;
    std::size_t growths = 0U;
    std::size_t enumerationCalls = 0U;
    std::vector<P2ParsedDirectoryEntry> parsedEntries;
    for (;;) {
      if (enumerationCalls >= kP2MaximumEnumerationCallsPerCase) {
        result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
        return result;
      }
      ++enumerationCalls;
      if (capacity > 1'048'576U) {
        result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
        return result;
      }
      std::vector<std::uint8_t> buffer(static_cast<std::size_t>(capacity), 0U);
      SetLastError(ERROR_SUCCESS);
      const BOOL raw = GetFileInformationByHandleEx(
          retainedRoot.get(), static_cast<FILE_INFO_BY_HANDLE_CLASS>(kFileIdExtdDirectoryInfo),
          buffer.data(), static_cast<DWORD>(buffer.size()));
      const DWORD rawError = raw ? ERROR_SUCCESS : GetLastError();
      if (raw == FALSE && rawError == kErrorNoMoreFiles) {
        result.entries.reserve(parsedEntries.size());
        for (const P2ParsedDirectoryEntry& entry : parsedEntries) {
          B1EntryObservation observed;
          observed.component = ToUtf8(entry.component);
          observed.candidateAttributes = entry.candidateAttributes;
          observed.candidateReparseTag = entry.candidateReparseTag;
          observed.candidateFileId128 = entry.candidateFileId128;
          observed.parentHandleValid = retainedRoot.valid() && IsValidP2Component(entry.component);
          observed.reopenAttempted = observed.parentHandleValid;
          if (!observed.parentHandleValid) {
            observed.error = MakeInputError(ErrorFamily::InputInvalid);
            result.entries.push_back(std::move(observed));
            result.error = observed.error;
            return result;
          }
          P2DirectoryOpenResult reopened = OpenP2CandidateRelative(retainedRoot, entry.component);
          observed.reopenedAttributes = reopened.tag.fileAttributes;
          observed.reopenedReparseTag = reopened.tag.reparseTag;
          observed.hasReopenedIdentity = reopened.identity.success;
          observed.reopenedIdentity = reopened.identity.first;
          if (reopened.tag.success) {
            observed.reopenedObjectKind = IsDirectory(reopened.tag) ? "directory" : "file";
          }
          observed.reopenSucceeded = reopened.success;
          observed.candidateMatchesHandle = reopened.success && reopened.identity.success &&
              reopened.identity.identical && Id128Equal(entry.candidateFileId128, reopened.identity.first.fileId128) &&
              IsOrdinary(reopened.tag);
          observed.error = reopened.error;
          if (reopened.handle.valid()) {
            observed.childClosed = reopened.CloseHandle();
          } else {
            observed.childClosed = reopened.handle.close_result().succeeded;
          }
          if (!observed.reopenSucceeded || !observed.candidateMatchesHandle || !observed.childClosed) {
            if (observed.childClosed) {
              observed.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
            } else {
              observed.error = MakeWin32Error(reopened.handle.close_result().rawWin32Error);
              observed.error.family = ErrorFamily::HandleCloseFailed;
            }
            result.entries.push_back(std::move(observed));
            result.error = result.entries.back().error;
            return result;
          }
          result.entries.push_back(std::move(observed));
        }
        result.success = true;
        result.complete = true;
        result.error.supportState = SupportState::Supported;
        result.error.family = ErrorFamily::HostStateUnknown;
        return result;
      }
      if (raw == FALSE && IsShortage(rawError)) {
        if (growths >= 8U || capacity >= 1'048'576U) {
          result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          return result;
        }
        ++growths;
        capacity = std::min<std::uint64_t>(1'048'576U, capacity * 2U);
        continue;
      }
      if (raw == FALSE) {
        result.error = MakeWin32Error(rawError);
        return result;
      }
      std::vector<P2ParsedDirectoryEntry> batch;
      std::uint64_t consumed = 0U;
      OperationError parseError;
      if (!ParseP2DirectoryBuffer(buffer, batch, consumed, parseError)) {
        result.error = parseError;
        return result;
      }
      if (batch.empty()) {
        // ParseP2DirectoryBuffer accepts an empty parsed batch only when the
        // native records were the protocol dot entries ("." and/or "..").
        // Keep querying the same handle until it yields ordinary entries or
        // the explicit end-of-enumeration result; malformed/zero-filled
        // buffers still fail parsing above.
        continue;
      }
      if (parsedEntries.size() > maximumEntries - std::min<std::uint64_t>(maximumEntries, batch.size())) {
        result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
        return result;
      }
      parsedEntries.insert(parsedEntries.end(), batch.begin(), batch.end());
      if (parsedEntries.size() > maximumEntries) {
        result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
        return result;
      }
    }
  } catch (...) {
    result.entries.clear();
    result.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
    return result;
  }
}

#ifndef PALGUARD_B1_HELPER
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

    bool fatalFailure = false;
    for (const P2ManifestCase& manifestCase : manifest.cases) {
      P2CaseObservation current;
      current.manifestCase = manifestCase;
      current.directory = OpenP2DirectoryRelative(observation.root.handle, ToWideAscii(manifestCase.directoryComponent));
      if (!current.directory.success) {
        current.supportState = current.directory.error.supportState;
        current.error = current.directory.error;
        current.reasonCode = ToString(current.error.family);
        fatalFailure = true;
        observation.cases.push_back(std::move(current));
        continue;
      }
      if (!IdentitiesEqual(current.directory.identity.first, manifestCase.expectedDirectoryIdentity) ||
          !IsDirectory(current.directory.tag) || !IsOrdinary(current.directory.tag)) {
        current.supportState = SupportState::Failed;
        current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
        current.reasonCode = "ROOT_IDENTITY_MISMATCH";
        fatalFailure = true;
        static_cast<void>(current.directory.CloseHandle());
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
      bool restartCompleted = false;
      std::wstring restartFirst;
      P2EnumerationState state = P2EnumerationState::NotStarted;
      bool done = false;
      bool caseFatal = false;
      bool caseUnverified = false;
      const auto closeParent = [&]() noexcept {
        if (current.directory.CloseHandle()) return true;
        current.error = MakeWin32Error(current.directory.handle.close_result().rawWin32Error);
        current.error.family = ErrorFamily::CleanupFailed;
        current.reasonCode = "CLEANUP_FAILED";
        current.supportState = SupportState::Failed;
        caseFatal = true;
        fatalFailure = true;
        return false;
      };

      while (!done) {
        if (current.calls.size() >= kP2MaximumEnumerationCallsPerCase) {
          current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          current.error.supportState = SupportState::Unverified;
          current.supportState = SupportState::Unverified;
          current.reasonCode = "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
          state = P2EnumerationState::Failed;
          caseUnverified = true;
          break;
        }
        if (state == P2EnumerationState::NotStarted) state = P2EnumerationState::Enumerating;
        std::vector<std::uint8_t> buffer(static_cast<std::size_t>(capacity), 0U);
        P2EnumerationCall call;
        call.caseId = manifestCase.caseId;
        call.directoryIdentity = current.directory.identity.first;
        call.callIndex = current.calls.size();
        call.informationClass = static_cast<std::uint32_t>(informationClass);
        call.restartRequested = restartRequested;
        call.bufferCapacity = capacity;
        call.enumerationState = state;
        SetLastError(ERROR_SUCCESS);
        const BOOL raw = GetFileInformationByHandleEx(current.directory.handle.get(),
                                                       static_cast<FILE_INFO_BY_HANDLE_CLASS>(informationClass),
                                                       buffer.data(), static_cast<DWORD>(buffer.size()));
        const DWORD rawError = raw ? ERROR_SUCCESS : GetLastError();
        call.rawSucceeded = raw != FALSE;
        call.rawWin32Error = rawError;
        call.hasRawWin32Error = true;
        std::vector<P2ParsedDirectoryEntry> parsed;
        std::uint64_t consumed = 0U;
        OperationError parseError;
        P2ParserTrace trace;

        if (raw == FALSE && rawError == kErrorNoMoreFiles && !restartRequested &&
            (state == P2EnumerationState::Enumerating || state == P2EnumerationState::BatchAccepted)) {
          call.explicitEnd = true;
          call.enumerationState = P2EnumerationState::TerminalObserved;
          call.supportState = SupportState::Supported;
          call.reasonCode = "TERMINAL_CANDIDATE";
          current.supportState = SupportState::Supported;
          current.calls.push_back(std::move(call));
          state = P2EnumerationState::TerminalObserved;
          current.explicitEnd = true;
          done = true;
          continue;
        }
        if (raw == FALSE && IsShortage(rawError)) {
          call.enumerationState = P2EnumerationState::Enumerating;
          call.supportState = SupportState::Supported;
          call.reasonCode = "BOUNDED_BUFFER_GROWTH";
          current.calls.push_back(std::move(call));
          if (growths >= kMaximumGrowths || capacity >= kP2MaximumEnumerationBufferBytes) {
            current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
            current.error.supportState = SupportState::Unverified;
            current.supportState = SupportState::Unverified;
            current.reasonCode = "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
            state = P2EnumerationState::Failed;
            caseUnverified = true;
            break;
          }
          ++growths;
          capacity = std::min<std::uint64_t>(kP2MaximumEnumerationBufferBytes, capacity * 2U);
          continue;
        }
        if (raw == FALSE) {
          call.enumerationState = P2EnumerationState::Failed;
          call.supportState = IsUnsupportedWin32Error(rawError) ? SupportState::Unsupported : SupportState::Unverified;
          call.reasonCode = IsUnsupportedWin32Error(rawError)
                                ? "ENUMERATION_INFORMATION_CLASS_UNSUPPORTED"
                                : "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
          current.calls.push_back(std::move(call));
          current.error = MakeWin32Error(rawError);
          current.error.supportState = IsUnsupportedWin32Error(rawError) ? SupportState::Unsupported : SupportState::Unverified;
          current.supportState = current.error.supportState;
          current.reasonCode = "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
          state = P2EnumerationState::Failed;
          caseUnverified = true;
          break;
        }
        if (!ParseP2DirectoryBuffer(buffer, parsed, consumed, parseError, &trace)) {
          call.enumerationState = P2EnumerationState::Failed;
          call.parserAccepted = trace.accepted;
          call.partialRecord = trace.partialRecord;
          call.nextEntryOffsets = std::move(trace.nextEntryOffsets);
          call.finalRecordOffset = trace.finalRecordOffset;
          call.supportState = SupportState::Failed;
          call.reasonCode = "MALFORMED_DIRECTORY_RECORD";
          current.calls.push_back(std::move(call));
          current.error = parseError;
          current.reasonCode = "MALFORMED_DIRECTORY_RECORD";
          current.supportState = SupportState::Failed;
          state = P2EnumerationState::Failed;
          caseFatal = true;
          break;
        }
        call.bytesObserved = consumed;
        call.recordsObserved = parsed.size();
        call.parserAccepted = trace.accepted;
        call.partialRecord = trace.partialRecord;
        call.nextEntryOffsets = std::move(trace.nextEntryOffsets);
        call.finalRecordOffset = trace.finalRecordOffset;
        call.candidateNames.reserve(parsed.size());
        for (const P2ParsedDirectoryEntry& entry : parsed) {
          call.candidateNames.push_back(ToUtf8(entry.component));
        }
        if (parsed.empty()) {
          call.enumerationState = P2EnumerationState::Enumerating;
          call.supportState = SupportState::Supported;
          call.reasonCode = restartRequested ? "RESTART_BATCH_WITHOUT_CANDIDATE" : "EMPTY_BATCH_CONTINUE";
          current.calls.push_back(std::move(call));
          if (restartRequested) {
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.error.supportState = SupportState::Unverified;
            current.supportState = SupportState::Unverified;
            current.reasonCode = "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
            state = P2EnumerationState::Failed;
            caseUnverified = true;
            break;
          }
          continue;
        }

        state = P2EnumerationState::BatchAccepted;
        call.enumerationState = state;
        call.supportState = SupportState::Supported;
        call.reasonCode = restartRequested ? "RESTART_RECORDS" :
                           (finalEntries.empty() ? "RECORDS_OBSERVED" : "CONTINUATION_RECORDS");
        current.calls.push_back(std::move(call));
        if (isRestart && !restartRequested && !restartCompleted) {
          restartFirst = parsed.front().component;
          restartRequested = true;
          informationClass = kFileIdExtdDirectoryRestartInfo;
          capacity = 4096U;
          continue;
        }
        if (isRestart && restartRequested) {
          if (parsed.front().component != restartFirst) {
            current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
            current.error.family = ErrorFamily::UnexpectedWin32Error;
            current.reasonCode = "RESTART_FIRST_ENTRY_MISMATCH";
            current.supportState = SupportState::Failed;
            state = P2EnumerationState::Failed;
            caseFatal = true;
            break;
          }
          restartRequested = false;
          restartCompleted = true;
          informationClass = kFileIdExtdDirectoryInfo;
        }
        finalEntries.insert(finalEntries.end(), parsed.begin(), parsed.end());
        if (finalEntries.size() > kP2MaximumEntriesPerCase) {
          current.error = MakeInputError(ErrorFamily::ObservationLimitExceeded);
          current.reasonCode = "OBSERVATION_LIMIT_EXCEEDED";
          current.supportState = SupportState::Failed;
          state = P2EnumerationState::Failed;
          caseFatal = true;
          break;
        }
      }

      current.enumerationState = state;

      if (caseFatal) {
        fatalFailure = true;
        static_cast<void>(closeParent());
        observation.cases.push_back(std::move(current));
        continue;
      }
      if (caseUnverified || current.supportState == SupportState::Unsupported ||
          current.supportState == SupportState::Unverified || state != P2EnumerationState::TerminalObserved ||
          restartRequested) {
        current.error.supportState = current.supportState == SupportState::Unsupported
                                         ? SupportState::Unsupported : SupportState::Unverified;
        current.reasonCode = "ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED";
        current.supportState = current.error.supportState;
        static_cast<void>(closeParent());
        observation.cases.push_back(std::move(current));
        continue;
      }

      std::set<std::string> names;
      for (const P2ParsedDirectoryEntry& entry : finalEntries) {
        const std::string component = ToUtf8(entry.component);
        if (component.empty() || !names.insert(LowerAscii(component)).second) {
          current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
          current.error.family = ErrorFamily::UnexpectedWin32Error;
          current.reasonCode = "DUPLICATE_OR_INVALID_ENTRY";
          current.supportState = SupportState::Failed;
          fatalFailure = true;
          caseFatal = true;
          break;
        }
      }
      if (!caseFatal && finalEntries.size() != manifestCase.expectedEntries.size()) {
        current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
        current.reasonCode = "ENTRY_SET_MISMATCH";
        current.supportState = SupportState::Failed;
        fatalFailure = true;
        caseFatal = true;
      }
      if (!caseFatal) {
        for (std::size_t index = 0U; index < finalEntries.size(); ++index) {
          const P2ParsedDirectoryEntry& entry = finalEntries[index];
          const std::string component = ToUtf8(entry.component);
          const auto expected = std::find_if(manifestCase.expectedEntries.begin(), manifestCase.expectedEntries.end(),
                                             [&](const P2ManifestEntry& item) { return item.component == component; });
          if (expected == manifestCase.expectedEntries.end()) {
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.reasonCode = "UNEXPECTED_ENTRY";
            current.supportState = SupportState::Failed;
            fatalFailure = true;
            caseFatal = true;
            break;
          }
          P2CandidateObservation candidate;
          candidate.caseId = manifestCase.caseId;
          candidate.sequenceIndex = index;
          candidate.component = component;
          candidate.candidateAttributes = entry.candidateAttributes;
          candidate.candidateReparseTag = entry.candidateReparseTag;
          candidate.candidateFileId128 = entry.candidateFileId128;
          candidate.parentIdentity = current.directory.identity.first;
          candidate.relativeComponentValid = IsValidP2Component(entry.component);
          candidate.parentHandleValid = current.directory.HandleIsLive() && current.directory.identity.success &&
              current.directory.identity.identical && candidate.relativeComponentValid;
          if (!candidate.parentHandleValid) {
            candidate.failureStage = "PRECONDITION";
            candidate.reasonCode = "PARENT_HANDLE_NOT_LIVE";
            candidate.supportState = SupportState::Failed;
            current.candidates.push_back(candidate);
            current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
            current.reasonCode = candidate.reasonCode;
            current.supportState = SupportState::Failed;
            fatalFailure = true;
            caseFatal = true;
            break;
          }
          candidate.reopenAttempted = true;
          P2DirectoryOpenResult reopened = OpenP2CandidateRelative(current.directory.handle, entry.component);
          candidate.fileOpenAttempted = reopened.fileOpenAttempted;
          candidate.directoryOpenAttempted = reopened.directoryOpenAttempted;
          candidate.directoryOpenSelected = reopened.directoryOpenSelected;
          candidate.openAttempts = reopened.openAttempts;
          candidate.failureStage = reopened.failureStage.empty() ? std::string{} : reopened.failureStage;
          candidate.validationWin32Error = reopened.validationWin32Error;
          candidate.hasValidationWin32Error = reopened.hasValidationWin32Error;
          if (!candidate.openAttempts.empty()) {
            const P2OpenAttempt& finalAttempt = candidate.openAttempts.back();
            candidate.desiredAccess = finalAttempt.desiredAccess;
            candidate.shareMode = finalAttempt.shareMode;
            candidate.creationDisposition = finalAttempt.creationDisposition;
            candidate.openFlags = finalAttempt.openFlags;
            candidate.rawWin32Error = finalAttempt.win32Error;
            candidate.hasRawWin32Error = true;
          }
          candidate.handleCreated = reopened.handleCreated;
          candidate.handleInformationQueried = reopened.tagQueryAttempted || reopened.identityQueryAttempted;
          candidate.hasRawNtStatus = reopened.error.hasRawNtStatus;
          candidate.rawNtStatus = reopened.error.rawNtStatus;
          candidate.reopenedAttributes = reopened.tag.fileAttributes;
          candidate.reopenedReparseTag = reopened.tag.reparseTag;
          candidate.hasReopenedFileIdInfo = reopened.identity.success;
          candidate.reopenedFileIdInfo = reopened.identity.first;
          if (reopened.tag.success) {
            candidate.reopenedObjectKind = IsDirectory(reopened.tag) ? "directory" : "file";
          }
          if (!reopened.success) {
            candidate.supportState = reopened.error.supportState == SupportState::Unverified
                                         ? SupportState::Unverified
                                         : SupportState::Failed;
            if (candidate.failureStage == "HANDLE_CLOSE") {
              candidate.reasonCode = "HANDLE_CLOSE_FAILED";
            } else if (candidate.failureStage == "POST_OPEN_VALIDATION") {
              candidate.reasonCode = "CANDIDATE_POST_OPEN_VALIDATION_FAILED";
            } else {
              candidate.reasonCode = candidate.rawWin32Error == ERROR_FILE_NOT_FOUND ||
                                            candidate.rawWin32Error == ERROR_PATH_NOT_FOUND
                                        ? "LAB_ENTRY_DISAPPEARED"
                                        : "CANDIDATE_REOPEN_FAILED";
            }
            candidate.handleClose = reopened.handleClose;
            current.candidates.push_back(candidate);
            current.error = reopened.error;
            if (candidate.failureStage == "HANDLE_CLOSE") {
              current.error = MakeWin32Error(candidate.handleClose.rawWin32Error);
              current.error.family = ErrorFamily::HandleCloseFailed;
            }
            current.reasonCode = candidate.reasonCode;
            current.supportState = SupportState::Failed;
            fatalFailure = true;
            caseFatal = true;
            break;
          }
          candidate.reopenSucceeded = true;
          candidate.candidateMatchesHandle = reopened.identity.success && reopened.identity.identical &&
              reopened.identity.first.volumeSerialNumber == current.directory.identity.first.volumeSerialNumber &&
              Id128Equal(entry.candidateFileId128, reopened.identity.first.fileId128) &&
              IsOrdinary(reopened.tag) && IdentitiesEqual(reopened.identity.first, expected->expectedIdentity) &&
              candidate.reopenedObjectKind == expected->expectedObjectKind;
          candidate.supportState = candidate.candidateMatchesHandle ? SupportState::Supported : SupportState::Failed;
          candidate.reasonCode = candidate.candidateMatchesHandle ? "HANDLE_OBSERVATION_MATCH" : "LAB_ENUM_IDENTITY_MISMATCH";
          if (!candidate.candidateMatchesHandle) {
            candidate.failureStage = "POST_OPEN_VALIDATION";
            candidate.reopenSucceeded = false;
          }
          if (!reopened.CloseHandle()) {
            candidate.handleClose = reopened.handle.close_result();
            candidate.failureStage = "HANDLE_CLOSE";
            candidate.reopenSucceeded = false;
            candidate.supportState = SupportState::Failed;
            candidate.reasonCode = "HANDLE_CLOSE_FAILED";
          } else {
            candidate.handleClose = reopened.handle.close_result();
          }
          current.candidates.push_back(candidate);
          if (candidate.supportState != SupportState::Supported) {
            if (candidate.failureStage == "HANDLE_CLOSE") {
              current.error = MakeWin32Error(candidate.handleClose.rawWin32Error);
              current.error.family = ErrorFamily::HandleCloseFailed;
            } else {
              current.error = MakeInputError(ErrorFamily::RootIdentityMismatch);
            }
            current.reasonCode = candidate.reasonCode;
            current.supportState = SupportState::Failed;
            fatalFailure = true;
            caseFatal = true;
            break;
          }
        }
      }
      if (!caseFatal) {
        current.manifestMatches = current.candidates.size() == manifestCase.expectedEntries.size();
        current.observationSucceeded = current.manifestMatches && current.explicitEnd;
        current.supportState = current.observationSucceeded ? SupportState::Supported : SupportState::Failed;
        if (!current.observationSucceeded) {
          current.error = MakeInputError(ErrorFamily::ArtifactIncomplete);
          current.reasonCode = "ARTIFACT_INCOMPLETE";
          fatalFailure = true;
        } else {
          current.error.supportState = SupportState::Supported;
          current.error.family = ErrorFamily::HostStateUnknown;
          current.reasonCode = "EXPLICIT_END";
        }
      }
      if (caseFatal) fatalFailure = true;
      static_cast<void>(closeParent());
      observation.cases.push_back(std::move(current));
    }
    if (!observation.root.handle.Close()) {
      observation.error = MakeWin32Error(observation.root.handle.close_result().rawWin32Error);
      observation.error.family = ErrorFamily::CleanupFailed;
      fatalFailure = true;
    }
    observation.observerHandlesClosed = observation.root.handle.close_result().succeeded;
    for (const P2CaseObservation& item : observation.cases) {
      if (item.directory.handle.close_result().attempted && !item.directory.handle.close_result().succeeded) {
        observation.observerHandlesClosed = false;
      }
      for (const P2CandidateObservation& candidate : item.candidates) {
        if (!candidate.handleClose.attempted || !candidate.handleClose.succeeded) observation.observerHandlesClosed = false;
      }
    }
    if (!observation.observerHandlesClosed) fatalFailure = true;
    observation.observationCompleted = true;
    observation.observationSucceeded = !fatalFailure;
    observation.supportState = fatalFailure ? SupportState::Failed : AggregateState(observation.cases);
    observation.error.supportState = observation.supportState;
    if (!fatalFailure) {
      observation.error.family = observation.supportState == SupportState::Supported
                                    ? ErrorFamily::HostStateUnknown : ErrorFamily::CapabilityUnsupported;
    }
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
#endif

}  // namespace palguard::p0
