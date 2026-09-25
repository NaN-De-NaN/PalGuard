# PalGuard

Safe Palworld MOD diagnostics and manager for the Windows Steam client (Tauri 2).

- 日本語: [README_JA.md](README_JA.md)
- English: [README_EN.md](README_EN.md)
- Supported scope / サポート範囲: [docs/PALGUARD_1_0_SUPPORT_MATRIX.md](docs/PALGUARD_1_0_SUPPORT_MATRIX.md)
- Release checklist: [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md)

PalGuard never modifies Palworld save data. Every supported change is previewed, explicitly approved, backed up, verified, and rolled back on failure. Unknown or unsupported content is shown as such and never changed.

The legacy Electron application (v1.1.1 / v1.2.1) is withdrawn. Its containment sources under `src/main` and `src/preload` are kept only for the static containment tests and are not shipped.
