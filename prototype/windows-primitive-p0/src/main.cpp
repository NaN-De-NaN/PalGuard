#include <string>

#include "evidence.hpp"
#include "manifest.hpp"
#include "p0_root_open.hpp"

namespace palguard::p0 {
namespace {

[[nodiscard]] bool CloseObservedHandle(WinHandle& handle,
                                       OperationError& overallError,
                                       const bool primaryFailure) noexcept {
  if (!handle.valid()) {
    return handle.close_result().succeeded;
  }
  if (handle.Close()) {
    return true;
  }
  overallError.supportState = SupportState::Failed;
  overallError.cleanupWin32Error = handle.close_result().rawWin32Error;
  overallError.hasCleanupWin32Error = true;
  if (!primaryFailure) {
    overallError.family = ErrorFamily::CleanupFailed;
  }
  return false;
}

[[nodiscard]] int EmitEvidenceAndFinish(const Manifest& manifest,
                                        RunObservation& observation,
                                        const int failureCode) noexcept {
  const bool primaryFailure = !observation.observationSucceeded;
  if (observation.manifestClose.attempted && !observation.manifestClose.succeeded) {
    observation.error.cleanupWin32Error = observation.manifestClose.rawWin32Error;
    observation.error.hasCleanupWin32Error = true;
    observation.supportState = SupportState::Failed;
    if (!primaryFailure) {
      observation.error.family = ErrorFamily::CleanupFailed;
    }
  }

  const bool childClosed = CloseObservedHandle(observation.child.handle,
                                                observation.error, primaryFailure);
  const bool rootClosed = CloseObservedHandle(observation.root.handle,
                                               observation.error, primaryFailure);
  observation.cleanupSucceeded = observation.manifestClose.attempted &&
                                 observation.manifestClose.succeeded &&
                                 childClosed && rootClosed;
  if (!observation.cleanupSucceeded) {
    observation.supportState = SupportState::Failed;
  }

  const EvidenceBundleResult evidence = WriteEvidenceBundle(manifest, observation);
  if (!evidence.success || !observation.observationSucceeded || !observation.cleanupSucceeded) {
    return failureCode;
  }
  return 0;
}

}  // namespace

[[nodiscard]] int Run(const int argc, wchar_t* const argv[]) noexcept {
  if (argc != 2 || argv == nullptr || argv[1] == nullptr) {
    return 2;
  }

  std::string runId;
  if (!ParseRunIdArgument(argv[1], runId)) {
    return 2;
  }

  ManifestReadResult manifest = ReadAndValidateManifest(runId);
  if (!manifest.success || manifest.manifest.cases.size() != kMaximumCases) {
    return 3;
  }

  RunObservation observation;
  observation.manifestCase = manifest.manifest.cases[0];
  observation.manifestClose = manifest.manifestClose;

  observation.evidenceSinkAttempted = true;
  observation.evidenceSink = OpenRootBootstrap(manifest.manifest.evidencePath,
                                                manifest.manifest.expectedEvidenceSinkIdentity);
  if (!observation.evidenceSink.success) {
    return 4;
  }

  observation.rootAttempted = true;
  observation.root = OpenRootBootstrap(manifest.manifest.labRootPath,
                                       manifest.manifest.expectedRootIdentity);
  if (!observation.root.success) {
    observation.supportState = observation.root.error.supportState;
    observation.error = observation.root.error;
    return EmitEvidenceAndFinish(manifest.manifest, observation, 5);
  }

  const std::wstring childComponent = ToWideAscii(observation.manifestCase.childComponent);
  if (childComponent.empty()) {
    observation.supportState = SupportState::Rejected;
    observation.error = MakeInputError(ErrorFamily::InputInvalid);
    return EmitEvidenceAndFinish(manifest.manifest, observation, 5);
  }

  observation.childAttempted = true;
  observation.child = OpenChildRelative(observation.root.handle, childComponent,
                                        observation.manifestCase.expectedObjectKind);
  if (!observation.child.success) {
    observation.supportState = observation.child.error.supportState;
    observation.error = observation.child.error;
    return EmitEvidenceAndFinish(manifest.manifest, observation, 6);
  }

  observation.observationSucceeded = true;
  observation.supportState = SupportState::Supported;
  observation.error.supportState = SupportState::Supported;
  observation.error.family = ErrorFamily::HostStateUnknown;
  return EmitEvidenceAndFinish(manifest.manifest, observation, 7);
}

}  // namespace palguard::p0

int wmain(const int argc, wchar_t* const argv[]) noexcept {
  return palguard::p0::Run(argc, argv);
}
