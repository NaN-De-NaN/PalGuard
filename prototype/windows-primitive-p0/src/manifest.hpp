#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "p0_identity.hpp"
#include "support_state.hpp"

namespace palguard::p0 {

inline constexpr std::string_view kManifestSchema = "palguard.p0.run-manifest/1";
inline constexpr std::string_view kBoundaryId = "PALGUARD-P0-LAB-V1";
inline constexpr std::string_view kExpectedRootType = "directory";
inline constexpr std::uint64_t kManifestMaximumBytes = 1'048'576ULL;
inline constexpr std::uint64_t kArtifactMaximumBytes = 8'388'608ULL;
inline constexpr std::uint64_t kRunMaximumBytes = 67'108'864ULL;
inline constexpr std::uint64_t kMaximumCases = 1ULL;
inline constexpr std::size_t kMaximumJsonDepth = 32U;
inline constexpr std::size_t kMaximumJsonNodes = 4'096U;
inline constexpr std::size_t kMaximumJsonArrayItems = 256U;
inline constexpr std::size_t kMaximumJsonObjectMembers = 256U;
inline constexpr std::size_t kMaximumJsonStringBytes = 65'536U;
inline constexpr std::size_t kMaximumJsonTotalStringBytes = 524'288U;
inline constexpr std::uint64_t kMaximumChildComponentBytes = 255ULL;

inline constexpr wchar_t kLabParentPath[] = L"C:\\PalGuard-Lab\\stage2-cne-p0";
inline constexpr std::string_view kP1ManifestSchema = "palguard.p1.run-manifest/1";
inline constexpr std::string_view kP1BoundaryId = "PALGUARD-P1-LAB-V1";
inline constexpr std::uint64_t kP1MaximumCases = 7ULL;
inline constexpr std::uint64_t kP1MaximumComponents = 2ULL;
inline constexpr std::uint64_t kP1MaximumReparseBytes = 16384ULL;
inline constexpr wchar_t kP1LabParentPath[] = L"C:\\PalGuard-Lab\\stage2-cne-p1";
inline constexpr std::string_view kP2ManifestSchema = "palguard.p2.run-manifest/1";
inline constexpr std::string_view kP2BoundaryId = "PALGUARD-P2-LAB-V1";
inline constexpr std::uint64_t kP2MaximumCases = 7ULL;
inline constexpr std::uint64_t kP2MaximumEntriesPerCase = 128ULL;
inline constexpr std::uint64_t kP2MaximumComponentBytes = 510ULL;
inline constexpr std::uint64_t kP2MaximumEnumerationBufferBytes = 1'048'576ULL;
inline constexpr std::uint64_t kP2MaximumEnumerationCallsPerCase = 128ULL;
inline constexpr std::uint64_t kP2MaximumParsedRecords = 512ULL;
inline constexpr wchar_t kP2LabParentPath[] = L"C:\\PalGuard-Lab\\stage2-cne-p2";

struct ManifestLimits final {
  std::uint64_t maxManifestBytes = 0;
  std::uint64_t maxArtifactBytes = 0;
  std::uint64_t maxRunBytes = 0;
  std::uint64_t maxCases = 0;
  std::uint64_t maxChildComponentBytes = 0;
};

struct ManifestCase final {
  std::string caseId;
  std::vector<std::string> evidenceIds;
  std::string phase;
  std::string childComponent;
  std::string expectedObjectKind;
  std::string requestedOperationProfileId;
  SupportState expectedSupportDisposition = SupportState::Unverified;
};

struct ManifestOwnership final {
  std::string controller;
  std::string observer;
  bool destructiveOperations = true;
};

struct Manifest final {
  std::string schemaVersion;
  std::string runId;
  std::string createdAt;
  std::string controllerBuildId;
  std::string environmentTupleId;
  std::string labBoundaryId;
  std::string labRoot;
  std::string labRootRef;
  std::vector<std::string> labRootRelativeComponents;
  std::string expectedRootType;
  FileIdentity expectedRootIdentity{};
  FileIdentity expectedEvidenceSinkIdentity{};
  std::vector<ManifestCase> cases;
  std::string artifactSinkRef;
  ManifestOwnership ownership{};
  ManifestLimits limits{};

  std::wstring manifestPath;
  std::wstring labRootPath;
  std::wstring evidencePath;
  std::string validatedPayload;
};

struct ManifestReadResult final {
  bool success = false;
  Manifest manifest{};
  HandleCloseResult manifestClose{};
  OperationError error{};
};
struct P2ManifestEntry final {
  std::string component;
  std::string expectedObjectKind;
  FileIdentity expectedIdentity{};
};

struct P2ManifestCase final {
  std::string caseId;
  std::vector<std::string> evidenceIds;
  std::string phase;
  std::string directoryComponent;
  FileIdentity expectedDirectoryIdentity{};
  std::vector<P2ManifestEntry> expectedEntries;
  std::string requestedOperationProfileId;
  SupportState expectedSupportDisposition = SupportState::Unverified;
};

struct P1ManifestCase final {
  std::string caseId;
  std::vector<std::string> evidenceIds;
  std::string phase;
  std::vector<std::string> components;
  std::string expectedObjectKind;
  std::string expectedReparseKind;
  std::uint32_t expectedReparseTag = 0;
  bool hasExpectedNodeIdentity = false;
  FileIdentity expectedNodeIdentity{};
  bool hasExpectedTargetIdentity = false;
  FileIdentity expectedTargetIdentity{};
  std::string requestedOperationProfileId;
  SupportState expectedSupportDisposition = SupportState::Unverified;
};

struct P1Manifest final {
  std::string schemaVersion, runId, createdAt, controllerBuildId, environmentTupleId;
  std::string labBoundaryId, labRoot, labRootRef, expectedRootType, artifactSinkRef;
  std::vector<std::string> labRootRelativeComponents;
  FileIdentity expectedRootIdentity{}, expectedEvidenceSinkIdentity{};
  std::vector<P1ManifestCase> cases;
  ManifestOwnership ownership{};
  ManifestLimits limits{};
  std::uint64_t maxComponents = 0, maxReparseBytes = 0;
  std::wstring manifestPath, labRootPath, evidencePath;
  std::string validatedPayload;
};

struct P1ManifestReadResult final {
  bool success = false;
  P1Manifest manifest{};
  HandleCloseResult manifestClose{};
  OperationError error{};
};

struct P2Manifest final {
  std::string schemaVersion, runId, createdAt, controllerBuildId, environmentTupleId;
  std::string labBoundaryId, labRoot, labRootRef, expectedRootType, artifactSinkRef;
  std::vector<std::string> labRootRelativeComponents;
  FileIdentity expectedRootIdentity{}, expectedEvidenceSinkIdentity{};
  std::vector<P2ManifestCase> cases;
  ManifestOwnership ownership{};
  ManifestLimits limits{};
  std::uint64_t maxEntriesPerCase = 0;
  std::uint64_t maxComponentBytes = 0;
  std::uint64_t maxEnumerationBufferBytes = 0;
  std::uint64_t maxEnumerationCallsPerCase = 0;
  std::uint64_t maxParsedRecords = 0;
  std::wstring manifestPath, labRootPath, evidencePath;
  std::string validatedPayload;
};

struct P2ManifestReadResult final {
  bool success = false;
  P2Manifest manifest{};
  HandleCloseResult manifestClose{};
  OperationError error{};
};
[[nodiscard]] bool ParseRunIdArgument(std::wstring_view argument, std::string& runId) noexcept;
[[nodiscard]] bool IsValidRunId(std::string_view runId) noexcept;
[[nodiscard]] bool IsValidChildComponent(std::string_view childComponent) noexcept;
[[nodiscard]] ManifestReadResult ReadAndValidateManifest(std::string_view runId) noexcept;
[[nodiscard]] ManifestReadResult ParseAndValidateManifest(std::string_view payload,
                                                           std::string_view expectedRunId) noexcept;
[[nodiscard]] std::wstring ToWideAscii(std::string_view value) noexcept;
[[nodiscard]] P1ManifestReadResult ParseAndValidateP1Manifest(std::string_view payload, std::string_view expectedRunId) noexcept;
[[nodiscard]] P1ManifestReadResult ReadAndValidateP1Manifest(std::string_view runId) noexcept;
[[nodiscard]] P2ManifestReadResult ParseAndValidateP2Manifest(std::string_view payload, std::string_view expectedRunId) noexcept;
[[nodiscard]] P2ManifestReadResult ReadAndValidateP2Manifest(std::string_view runId) noexcept;

}  // namespace palguard::p0
