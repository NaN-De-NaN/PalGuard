#include <string>

#include "evidence.hpp"
#include "manifest.hpp"
#include "p0_root_open.hpp"

namespace palguard::p0 {

[[nodiscard]] int Run(const int argc, wchar_t* const argv[]) noexcept {
  if (argc != 2 || argv == nullptr || argv[1] == nullptr) {
    return 2;
  }

  std::string runId;
  if (!ParseRunIdArgument(argv[1], runId)) {
    return 2;
  }

  const ManifestReadResult manifest = ReadAndValidateManifest(runId);
  if (!manifest.success || manifest.manifest.cases.empty()) {
    return 3;
  }

  RootOpenResult root = OpenRootBootstrap(manifest.manifest.labRootPath,
                                          manifest.manifest.expectedRootIdentity);
  if (!root.success) {
    return 4;
  }

  const std::wstring childComponent = ToWideAscii(manifest.manifest.cases.front().childComponent);
  if (childComponent.empty()) {
    root.handle.Close();
    return 4;
  }
  ChildOpenResult child = OpenChildRelative(root.handle, childComponent);
  if (!child.success) {
    root.handle.Close();
    return 5;
  }

  const bool childClosed = child.handle.Close();
  const bool rootClosed = root.handle.Close();
  if (!childClosed || !rootClosed) {
    return 6;
  }

  const EvidenceBundleResult evidence = WriteEvidenceBundle(manifest.manifest);
  return evidence.success ? 0 : 7;
}

}  // namespace palguard::p0

int wmain(const int argc, wchar_t* const argv[]) noexcept {
  return palguard::p0::Run(argc, argv);
}
