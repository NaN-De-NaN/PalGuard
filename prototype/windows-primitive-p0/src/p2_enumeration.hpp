#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include <windows.h>

#include "manifest.hpp"
#include "p0_root_open.hpp"
#include "support_state.hpp"

namespace palguard::p0 {

enum class P2EnumerationState {
  NotStarted,
  Enumerating,
  BatchAccepted,
  TerminalObserved,
  Failed,
};

constexpr std::string_view P2EnumerationStateName(const P2EnumerationState value) noexcept {
  switch (value) {
    case P2EnumerationState::NotStarted:
      return "NOT_STARTED";
    case P2EnumerationState::Enumerating:
      return "ENUMERATING";
    case P2EnumerationState::BatchAccepted:
      return "BATCH_ACCEPTED";
    case P2EnumerationState::TerminalObserved:
      return "TERMINAL_OBSERVED";
    case P2EnumerationState::Failed:
      return "FAILED";
  }
  return "FAILED";
}

struct P2ParsedDirectoryEntry final {
  std::wstring component;
  std::uint32_t candidateAttributes = 0;
  std::uint32_t candidateReparseTag = 0;
  std::array<std::uint8_t, 16> candidateFileId128{};
};

struct P2EnumerationCall final {
  std::string caseId;
  FileIdentity directoryIdentity{};
  std::uint64_t callIndex = 0;
  std::uint32_t informationClass = 0;
  bool restartRequested = false;
  std::uint64_t bufferCapacity = 0;
  bool rawSucceeded = false;
  std::uint32_t rawWin32Error = 0;
  bool hasRawWin32Error = false;
  std::uint64_t bytesObserved = 0;
  std::uint64_t recordsObserved = 0;
  std::vector<std::uint32_t> nextEntryOffsets;
  std::uint64_t finalRecordOffset = 0;
  std::vector<std::string> candidateNames;
  bool parserAccepted = false;
  bool partialRecord = false;
  bool explicitEnd = false;
  P2EnumerationState enumerationState = P2EnumerationState::NotStarted;
  SupportState supportState = SupportState::Unverified;
  std::string reasonCode = "HOST_STATE_UNKNOWN";
};

struct P2OpenAttempt final {
  std::string attemptKind;
  std::uint32_t desiredAccess = 0;
  std::uint32_t shareMode = 0;
  std::uint32_t creationDisposition = 0;
  std::uint32_t openFlags = 0;
  bool succeeded = false;
  std::uint32_t win32Error = 0;
};

struct P2CandidateObservation final {
  std::string caseId;
  std::uint64_t sequenceIndex = 0;
  std::string component;
  FileIdentity parentIdentity{};
  bool parentHandleValid = false;
  bool relativeComponentValid = false;
  bool relativeOpen = true;
  bool absolutePathFallback = false;
  std::string openApi = "NtCreateFile";
  std::uint32_t desiredAccess = FILE_READ_ATTRIBUTES | SYNCHRONIZE;
  std::uint32_t shareMode = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
  std::uint32_t creationDisposition = 1U;
  std::uint32_t openFlags = 0x00200020U;
  bool fileOpenAttempted = false;
  bool directoryOpenAttempted = false;
  bool directoryOpenSelected = false;
  bool handleCreated = false;
  bool handleInformationQueried = false;
  std::int32_t rawNtStatus = 0;
  bool hasRawNtStatus = false;
  std::uint32_t rawWin32Error = 0;
  bool hasRawWin32Error = false;
  std::uint32_t candidateAttributes = 0;
  std::uint32_t candidateReparseTag = 0;
  std::array<std::uint8_t, 16> candidateFileId128{};
  bool reopenAttempted = false;
  bool reopenSucceeded = false;
  std::string reopenedObjectKind;
  std::uint32_t reopenedAttributes = 0;
  std::uint32_t reopenedReparseTag = 0;
  bool hasReopenedFileIdInfo = false;
  FileIdentity reopenedFileIdInfo{};
  bool candidateMatchesHandle = false;
  std::vector<P2OpenAttempt> openAttempts;
  std::string failureStage;
  std::uint32_t validationWin32Error = 0;
  bool hasValidationWin32Error = false;
  HandleCloseResult handleClose{};
  SupportState supportState = SupportState::Unverified;
  std::string reasonCode = "HOST_STATE_UNKNOWN";
};

struct P2DirectoryOpenResult final {
  enum class HandleOwnerState {
    Closed,
    Open,
  };

  bool success = false;
  bool fileOpenAttempted = false;
  bool directoryOpenAttempted = false;
  bool directoryOpenSelected = false;
  bool handleCreated = false;
  bool tagQueryAttempted = false;
  bool identityQueryAttempted = false;
  std::vector<P2OpenAttempt> openAttempts;
  std::string failureStage;
  std::uint32_t validationWin32Error = 0;
  bool hasValidationWin32Error = false;
  HandleCloseResult handleClose{};
  WinHandle handle{};
  HandleOwnerState handleOwnerState = HandleOwnerState::Closed;
  TagObservation tag{};
  IdentityPairResult identity{};
  OperationError error{};

  [[nodiscard]] bool HandleIsLive() const noexcept {
    return handleOwnerState == HandleOwnerState::Open && handle.valid() && !handle.close_result().attempted;
  }

  bool CloseHandle() noexcept {
    if (handleOwnerState == HandleOwnerState::Closed) return true;
    const bool closed = handle.Close();
    handleOwnerState = HandleOwnerState::Closed;
    return closed;
  }
};

struct P2CaseObservation final {
  P2ManifestCase manifestCase{};
  P2DirectoryOpenResult directory{};
  std::vector<P2EnumerationCall> calls;
  std::vector<P2CandidateObservation> candidates;
  bool explicitEnd = false;
  bool manifestMatches = false;
  bool observationSucceeded = false;
  P2EnumerationState enumerationState = P2EnumerationState::NotStarted;
  std::string reasonCode = "HOST_STATE_UNKNOWN";
  SupportState supportState = SupportState::Unverified;
  OperationError error{};
};

struct P2RunObservation final {
  HandleCloseResult manifestClose{};
  RootOpenResult evidenceSink{};
  RootOpenResult root{};
  std::vector<P2CaseObservation> cases;
  bool observationCompleted = false;
  bool observerHandlesClosed = false;
  bool observationSucceeded = false;
  bool cleanupSucceeded = false;
  SupportState supportState = SupportState::Unverified;
  OperationError error{};
};

struct P2ParserTrace final {
  std::vector<std::uint32_t> nextEntryOffsets;
  std::uint64_t finalRecordOffset = 0;
  bool accepted = false;
  bool partialRecord = false;
};

struct B1EntryObservation final {
  std::string component;
  std::uint32_t candidateAttributes = 0;
  std::uint32_t candidateReparseTag = 0;
  std::array<std::uint8_t, 16> candidateFileId128{};
  bool parentHandleValid = false;
  bool reopenAttempted = false;
  bool reopenSucceeded = false;
  bool candidateMatchesHandle = false;
  bool childClosed = false;
  std::string reopenedObjectKind;
  std::uint32_t reopenedAttributes = 0;
  std::uint32_t reopenedReparseTag = 0;
  FileIdentity reopenedIdentity{};
  bool hasReopenedIdentity = false;
  OperationError error{};
};

struct B1DirectoryObservation final {
  bool success = false;
  bool complete = false;
  std::vector<B1EntryObservation> entries;
  OperationError error{};
};

[[nodiscard]] bool IsValidP2Component(std::wstring_view component) noexcept;
[[nodiscard]] bool ParseP2DirectoryBuffer(const std::vector<std::uint8_t>& buffer,
                                           std::vector<P2ParsedDirectoryEntry>& entries,
                                           std::uint64_t& bytesConsumed,
                                           OperationError& error,
                                           P2ParserTrace* trace = nullptr) noexcept;
[[nodiscard]] P2DirectoryOpenResult OpenP2DirectoryRelative(const WinHandle& retainedRoot,
                                                              std::wstring_view component) noexcept;
[[nodiscard]] B1DirectoryObservation ObserveP2DirectoryBounded(const WinHandle& retainedRoot,
                                                                 std::uint64_t maximumEntries) noexcept;
[[nodiscard]] P2RunObservation ObserveP2(const P2Manifest& manifest) noexcept;
[[nodiscard]] int RunP2(int argc, wchar_t* const argv[]) noexcept;

}  // namespace palguard::p0
