#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <vector>

#include "manifest.hpp"
#include "support_state.hpp"
#include "p0_root_open.hpp"
#include "p1_reparse.hpp"
#include "p1_volume.hpp"

namespace palguard::p0 {

struct P2RunObservation;

enum class ArtifactKind {
  RunManifest,
  Environment,
  PrimitiveResults,
  HandleIdentity,
  Errors,
  CleanupResult,
  Leftovers,
  RecoveryResult,
  RunSummary,
};

struct HashResult final {
  bool success = false;
  std::array<std::uint8_t, 32> digest{};
  OperationError error{};
};

struct ArtifactWriteResult final {
  bool success = false;
  ArtifactKind kind = ArtifactKind::RunManifest;
  std::uint64_t bytesWritten = 0;
  HashResult hash{};
  OperationError error{};
};

struct EvidenceBundleResult final {
  bool success = false;
  std::uint64_t totalBytes = 0;
  std::vector<ArtifactWriteResult> artifacts;
  OperationError error{};
};

struct RunObservation final {
  bool evidenceSinkAttempted = false;
  bool rootAttempted = false;
  bool childAttempted = false;
  bool observationSucceeded = false;
  bool cleanupSucceeded = false;
  ManifestCase manifestCase{};
  HandleCloseResult manifestClose{};
  RootOpenResult evidenceSink{};
  RootOpenResult root{};
  ChildOpenResult child{};
  SupportState supportState = SupportState::Unverified;
  OperationError error{};
};


struct P1RunObservation final {
  HandleCloseResult manifestClose{};
  RootOpenResult evidenceSink{};
  RootOpenResult root{};
  std::vector<P1ReparseCaseObservation> reparseCases;
  P1VolumeObservation volume{};
  bool observationCompleted=false;
  bool observerHandlesClosed=false;
  SupportState supportState=SupportState::Unverified;
  OperationError error{};
};

[[nodiscard]] EvidenceBundleResult WriteP1EvidenceBundle(const P1Manifest& manifest,
                                                          P1RunObservation& observation) noexcept;
[[nodiscard]] EvidenceBundleResult WriteP2EvidenceBundle(const P2Manifest& manifest,
                                                          P2RunObservation& observation) noexcept;
[[nodiscard]] const wchar_t* ArtifactFileName(ArtifactKind kind) noexcept;
[[nodiscard]] HashResult HashSha256(std::string_view payload) noexcept;
[[nodiscard]] EvidenceBundleResult WriteEvidenceBundle(const Manifest& manifest,
                                                        RunObservation& observation) noexcept;

}  // namespace palguard::p0
