#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <vector>

#include "manifest.hpp"
#include "support_state.hpp"

namespace palguard::p0 {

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

[[nodiscard]] const wchar_t* ArtifactFileName(ArtifactKind kind) noexcept;
[[nodiscard]] HashResult HashSha256(std::string_view payload) noexcept;
[[nodiscard]] EvidenceBundleResult WriteEvidenceBundle(const Manifest& manifest) noexcept;

}  // namespace palguard::p0
