#pragma once
#include <cstdint>
#include <string>
#include <vector>
#include "manifest.hpp"
#include "p0_root_open.hpp"

namespace palguard::p0 {
enum class P1CandidateDisposition {
  NotApplicable,
  Accepted,
  RejectedReparse,
  Unsupported,
  Failed,
};

struct P1ReparsePayloadObservation final {
  bool attempted=false, success=false, validated=false;
  std::uint32_t bytesReturned=0, payloadTag=0, rawWin32Error=0;
  bool hasRawWin32Error=false;
  std::string redactedSubstituteName;
};

struct P1ComponentObservation final {
  std::size_t componentIndex=0;
  std::string component;
  bool attempted=false, opened=false, candidateAttempted=false;
  P1CandidateDisposition candidateDisposition=P1CandidateDisposition::NotApplicable;
  std::int32_t candidateNtStatus=0, rawNtStatus=0, rawIoStatus=0;
  std::uint32_t rawWin32Error=0;
  bool hasRawWin32Error=false;
  TagObservation tag{};
  IdentityPairResult identity{};
  HandleCloseResult close{};
  P1ReparsePayloadObservation payload{};
};

struct P1ReparseCaseObservation final {
  P1ManifestCase manifestCase{};
  std::vector<P1ComponentObservation> components;
  bool observedSuccess=false, descendantOpenAttempted=false, targetReadAttempted=false;
  bool openedIdentityMatchesTarget=false, hasOpenedIdentityMatch=false;
  SupportState supportState=SupportState::Unverified;
  OperationError error{};
};

[[nodiscard]] P1ReparseCaseObservation ObserveP1ReparseCase(const WinHandle& root,
                                                             const P1ManifestCase& manifestCase) noexcept;

}  // namespace palguard::p0