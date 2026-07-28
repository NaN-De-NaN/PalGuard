#pragma once

#include <cstdint>
#include <utility>

#include <windows.h>

namespace palguard::p0 {

struct HandleCloseResult {
  bool attempted = false;
  bool succeeded = true;
  std::uint32_t rawWin32Error = 0;
};

class WinHandle final {
 public:
  WinHandle() noexcept = default;

  explicit WinHandle(HANDLE handle) noexcept : handle_(handle == INVALID_HANDLE_VALUE ? nullptr : handle) {}

  ~WinHandle() noexcept {
    if (handle_ != nullptr) {
      static_cast<void>(Close());
    }
  }

  WinHandle(const WinHandle&) = delete;
  WinHandle& operator=(const WinHandle&) = delete;

  WinHandle(WinHandle&& other) noexcept
      : handle_(std::exchange(other.handle_, nullptr)), closeResult_(other.closeResult_) {
    other.closeResult_ = {};
  }

  WinHandle& operator=(WinHandle&& other) noexcept {
    if (this != &other) {
      if (handle_ != nullptr) {
        static_cast<void>(Close());
      }
      handle_ = std::exchange(other.handle_, nullptr);
      closeResult_ = other.closeResult_;
      other.closeResult_ = {};
    }
    return *this;
  }

  [[nodiscard]] bool valid() const noexcept { return handle_ != nullptr; }
  [[nodiscard]] HANDLE get() const noexcept { return handle_; }
  [[nodiscard]] const HandleCloseResult& close_result() const noexcept { return closeResult_; }

  bool Close() noexcept {
    if (handle_ == nullptr) {
      return true;
    }

    closeResult_.attempted = true;
    if (!CloseHandle(handle_)) {
      closeResult_.succeeded = false;
      closeResult_.rawWin32Error = GetLastError();
      handle_ = nullptr;
      return false;
    }

    handle_ = nullptr;
    closeResult_.succeeded = true;
    closeResult_.rawWin32Error = 0;
    return true;
  }

 private:
  HANDLE handle_ = nullptr;
  HandleCloseResult closeResult_{};
};

}  // namespace palguard::p0
