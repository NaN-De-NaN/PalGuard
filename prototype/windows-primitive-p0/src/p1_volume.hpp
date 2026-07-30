#pragma once
#include <cstdint>
#include <string>
#include <vector>
#include "manifest.hpp"
#include "win_handle.hpp"

namespace palguard::p0 {
struct P1VolumeObservation final {
  bool attempted=false, observedSuccess=false;
  std::string volumePath, volumeGuidPath, fileSystemName, finalPathDiagnostic;
  std::vector<std::string> volumePathNames;
  std::uint32_t volumeSerialNumber32=0, maximumComponentLength=0, fileSystemFlags=0;
  FileIdentity rootFileIdentity{};
  bool hasRootFileIdentity=false;
  std::uint32_t getVolumePathNameError=0,getVolumeNameError=0,getVolumePathNamesError=0;
  std::uint32_t getVolumeInformationError=0,getFinalPathError=0;
  bool hasGetVolumePathNameError=false,hasGetVolumeNameError=false,hasGetVolumePathNamesError=false;
  bool hasGetVolumeInformationError=false,hasGetFinalPathError=false;
  SupportState supportState=SupportState::Unverified;
  OperationError error{};
};
[[nodiscard]] P1VolumeObservation ObserveP1LocalVolume(const WinHandle& root,
                                                        const std::wstring& fixedRootPath) noexcept;
}  // namespace palguard::p0