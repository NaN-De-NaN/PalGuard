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
  bool explicitEnd = false;
  SupportState supportState = SupportState::Unverified;
  std::string reasonCode = "HOST_STATE_UNKNOWN";
};

struct P2CandidateObservation final {
  std::string caseId;
  std::uint64_t sequenceIndex = 0;
  std::string component;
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
  HandleCloseResult handleClose{};
  SupportState supportState = SupportState::Unverified;
  std::string reasonCode = "HOST_STATE_UNKNOWN";
};

struct P2DirectoryOpenResult final {
  bool success = false;
  WinHandle handle{};
  TagObservation tag{};
  IdentityPairResult identity{};
  OperationError error{};
};

struct P2CaseObservation final {
  P2ManifestCase manifestCase{};
  P2DirectoryOpenResult directory{};
  std::vector<P2EnumerationCall> calls;
  std::vector<P2CandidateObservation> candidates;
  bool explicitEnd = false;
  bool manifestMatches = false;
  bool observationSucceeded = false;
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

[[nodiscard]] bool IsValidP2Component(std::wstring_view component) noexcept;
[[nodiscard]] bool ParseP2DirectoryBuffer(const std::vector<std::uint8_t>& buffer,
                                           std::vector<P2ParsedDirectoryEntry>& entries,
                                           std::uint64_t& bytesConsumed,
                                           OperationError& error) noexcept;
[[nodiscard]] P2DirectoryOpenResult OpenP2DirectoryRelative(const WinHandle& retainedRoot,
                                                              std::wstring_view component) noexcept;
[[nodiscard]] P2RunObservation ObserveP2(const P2Manifest& manifest) noexcept;
[[nodiscard]] int RunP2(int argc, wchar_t* const argv[]) noexcept;

}  // namespace palguard::p0