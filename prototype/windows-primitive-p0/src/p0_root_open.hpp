#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include <windows.h>

#ifdef max
#undef max
#endif
#ifdef min
#undef min
#endif

#include "p0_identity.hpp"
#include "support_state.hpp"
#include "win_handle.hpp"

namespace palguard::p0 {

namespace profile {

inline constexpr DWORD kManifestReadDesiredAccess = GENERIC_READ;
inline constexpr DWORD kManifestReadShareMode = FILE_SHARE_READ;
inline constexpr DWORD kManifestReadCreationDisposition = OPEN_EXISTING;
inline constexpr DWORD kManifestReadFlags = FILE_FLAG_OPEN_REPARSE_POINT;
inline constexpr std::uint64_t kManifestReadMaximumBytes = 1'048'576ULL;

inline constexpr DWORD kRootBootstrapDesiredAccess = FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE;
inline constexpr DWORD kRootBootstrapShareMode = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
inline constexpr DWORD kRootBootstrapCreationDisposition = OPEN_EXISTING;
inline constexpr DWORD kRootBootstrapFlags = FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT;

inline constexpr DWORD kEvidenceCreateNewDesiredAccess = GENERIC_WRITE;
inline constexpr DWORD kEvidenceCreateNewShareMode = 0;
inline constexpr DWORD kEvidenceCreateNewCreationDisposition = CREATE_NEW;
inline constexpr DWORD kEvidenceCreateNewFlags = FILE_ATTRIBUTE_NORMAL;
inline constexpr std::uint64_t kEvidenceArtifactMaximumBytes = 8'388'608ULL;
inline constexpr std::uint64_t kEvidenceRunMaximumBytes = 67'108'864ULL;

inline constexpr DWORD kChildDesiredAccess = FILE_READ_ATTRIBUTES | SYNCHRONIZE;
inline constexpr DWORD kChildShareAccess = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
inline constexpr ULONG kChildCreateDisposition = 0x00000001UL;  // FILE_OPEN
inline constexpr ULONG kChildCreateOptions = 0x00200000UL | 0x00000020UL;  // FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT
inline constexpr ULONG kChildObjectAttributes = 0x00000040UL | 0x00001000UL;  // OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE candidate

}  // namespace profile

inline constexpr std::uint64_t kEvidenceArtifactMaximumBytes = profile::kEvidenceArtifactMaximumBytes;
inline constexpr std::uint64_t kEvidenceRunMaximumBytes = profile::kEvidenceRunMaximumBytes;

struct RootOpenResult final {
  bool success = false;
  WinHandle handle{};
  TagObservation tag{};
  IdentityPairResult identity{};
  OperationError error{};
};

struct ChildOpenResult final {
  bool success = false;
  WinHandle handle{};
  TagObservation tag{};
  IdentityPairResult identity{};
  std::int32_t rawNtStatus = 0;
  std::int32_t rawIoStatus = 0;
  std::uint32_t displayWin32Error = 0;
  bool hasDisplayWin32Error = false;
  OperationError error{};
};

[[nodiscard]] RootOpenResult OpenRootBootstrap(const std::wstring& rootPath,
                                               const FileIdentity& expectedIdentity) noexcept;

[[nodiscard]] ChildOpenResult OpenChildRelative(const WinHandle& retainedRoot,
                                                 std::wstring_view validatedChildComponent,
                                                 std::string_view expectedObjectKind) noexcept;

}  // namespace palguard::p0
