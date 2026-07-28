#pragma once

#include <array>
#include <cstdint>

#include <windows.h>

#include "support_state.hpp"
#include "win_handle.hpp"

namespace palguard::p0 {

struct FileIdentity final {
  std::uint64_t volumeSerialNumber = 0;
  std::array<std::uint8_t, 16> fileId128{};
};

struct TagObservation final {
  bool success = false;
  std::uint32_t fileAttributes = 0;
  std::uint32_t reparseTag = 0;
  OperationError error{};
};

struct IdentityQueryResult final {
  bool success = false;
  FileIdentity identity{};
  OperationError error{};
};

struct IdentityPairResult final {
  bool success = false;
  bool identical = false;
  FileIdentity first{};
  FileIdentity second{};
  OperationError error{};
};

[[nodiscard]] TagObservation QueryTagInfo(HANDLE handle) noexcept;
[[nodiscard]] IdentityQueryResult QueryFileIdInfo(HANDLE handle) noexcept;
[[nodiscard]] IdentityPairResult QueryFileIdInfoTwice(HANDLE handle) noexcept;
[[nodiscard]] bool IdentitiesEqual(const FileIdentity& left, const FileIdentity& right) noexcept;

}  // namespace palguard::p0
