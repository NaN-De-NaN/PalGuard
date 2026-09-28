# PalGuard

Safe Palworld MOD diagnostics and manager for the Windows Steam client (Tauri 2).

- 日本語: [README_JA.md](README_JA.md)
- English: [README_EN.md](README_EN.md)
- Supported scope / サポート範囲: [docs/PALGUARD_1_0_SUPPORT_MATRIX.md](docs/PALGUARD_1_0_SUPPORT_MATRIX.md)
- Release checklist: [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md)

PalGuard never modifies Palworld save data. Every supported change is previewed, explicitly approved, backed up, verified, and rolled back on failure. Unknown or unsupported content is shown as such and never changed.

The legacy Electron application (v1.1.1 / v1.2.1) is withdrawn. Its containment sources under `src/main` and `src/preload` are kept only for the static containment tests and are not shipped.

## License and distribution

PalGuard is freeware: the official, unmodified binary may be used free of charge for personal or organizational purposes. PalGuard itself is currently proprietary and is not open source; no rights to copy, modify, or redistribute PalGuard source code are granted. Redistribution of PalGuard binaries is restricted by the [LICENSE](LICENSE); sharing the official [Releases page](https://github.com/NaN-De-NaN/PalGuard-Releases/releases) is welcome. Third-party components retain their own licenses; see [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
