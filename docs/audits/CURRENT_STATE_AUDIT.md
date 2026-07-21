# PalGuard Current State Audit

## 1. Audit Metadata

- Audit: PalGuard Stage 0 — current repository and safety foundation audit
- Repository: `NaN-De-NaN/PalGuard`
- Audit date: 2026-07-21 (Asia/Tokyo)
- Branch: `main`
- HEAD / audit base commit: `bf76e5b083ffe450443827cdd5fd6d157aed98da`
- `origin/main`: `bf76e5b083ffe450443827cdd5fd6d157aed98da`
- HEAD decoration: `tag: 1.2.1`
- Scope: current working tree source, with pre-existing user changes preserved
- Safety boundary: no Palworld installation, save data, MOD data, or external MOD was accessed; no dependency installation or update was run; no source code was changed

The worktree was already dirty before this audit:

- Unstaged: `README_EN.md`, `README_JA.md`
- Staged: `package.json` (adds a Windows ZIP target)
- Untracked: `AGENTS.md`

The only audit-created repository file is this report. The build generated or refreshed ignored build output under `out/`; it did not add tracked changes. `npm run build` also ran the existing `version-sync` script, which rewrote the same version text in the already-modified README files; the pre-existing worktree status remained unchanged.

## 2. Executive Summary

### Evidence

- The application is a small Electron/React/TypeScript app with one Main Process IPC module, one preload bridge, a Zustand renderer store, a heuristic PAK reader, and a network update monitor.
- Nine application-specific `ipcMain.handle` channels and nine corresponding `window.api` `ipcRenderer.invoke` methods were found. Separately, `window.electron` exposes the broader `@electron-toolkit/preload` `electronAPI`, including generic IPC methods and selected Electron/WebFrame/process APIs.
- The local `@electron-toolkit/preload` v3.0.2 package is identified by its dependency metadata `node_modules/@electron-toolkit/preload/package.json:1-3`. Its implementation exposes `ipcRenderer.send`, `sendSync`, `invoke`, `on`, `once`, `removeListener`, and `removeAllListeners`, plus `webFrame`, `webUtils.getPathForFile`, and `process.platform`, `process.versions`, and `process.env` through `window.electron` `node_modules/@electron-toolkit/preload/dist/index.cjs:5-81`; the exported shape is declared as `ElectronAPI` `node_modules/@electron-toolkit/preload/dist/index.d.ts:191-198`.
- The Main Process contains 39 synchronous `fs.*Sync` calls.
- The current implementation can scan and rename files under `Pal/Content/Paks`, read `Pal/Saved/Logs` and `UE4SS.log`, and edit/create `Pal/Binaries/Win64/Mods/mods.txt`.
- The mutating IPC handlers accept raw paths supplied by the Renderer and do not perform canonical containment, ownership, symlink/junction, or running-process checks.
- There is no backup, durable operation journal, transaction state, rollback implementation, quarantine implementation, or atomic state-file update in the source tree.
- Unsupported PAK input becomes an empty asset list, and PAK parse exceptions are logged without being returned as a structured unsupported/error state.
- The Main conflict model returns MOD objects while the Renderer checks those objects as if they were strings.
- `sandbox: false` is explicit, and external URLs are passed to `shell.openExternal` without an application-level protocol/host allowlist.
- No test script, test fixture, CI workflow, or tracked lockfile was found.

### Inference

The current application is suitable only as a legacy filename-based MOD utility with read-only log display and best-effort conflict hints. It is not yet a safe desired-state or transaction-based MOD manager. The highest-risk boundaries are the path-taking IPC surface, the absence of game-owned PAK/MOD ownership separation, and the broader `window.electron` bridge; code-level reachability is sufficient for arbitrary matching-file mutations even though no exploit was executed.

### Unknown

This audit does not determine whether the fixed PAK footer offsets happen to match any particular Palworld build, whether the current electron-builder configuration file wins over the `package.json` build block in every packaging invocation, or whether the hard-coded external endpoints are currently correct. Those require dedicated follow-up verification.

### Finding totals

| Severity | Count |
| --- | ---: |
| P0 | 2 |
| P1 | 6 |
| P2 | 6 |
| P3 | 1 |
| Finding total | 15 |

### Highest Risks

1. `PG-S0-001`: Renderer-origin paths can reach arbitrary local reads, writes, and renames through the application-specific IPC handlers.
2. `PG-S0-003`: The recursive `.pak` scan has no ownership boundary, so game-owned PAKs can enter MOD rename/reset flows and risk game-file corruption.
3. The `window.electron` bridge exposes generic IPC and other privileged Electron-adjacent APIs in addition to the narrow `window.api`; this widens the Renderer/Main boundary and must be included in IPC hardening.

## 3. Repository Structure

Tracked source structure at the audit base is compact:

```text
src/
  main/
    index.ts          Electron bootstrap and BrowserWindow creation
    ipc.ts            IPC registration and filesystem operations
    pakReader.ts      synchronous heuristic PAK reader
    store.ts          electron-store instance
    updateMonitor.ts  external update requests and cache
  preload/
    index.ts          contextBridge API
    index.d.ts        global Window declaration
  renderer/
    index.html        local HTML shell and CSP meta tag
    src/
      App.tsx
      components/     Sidebar, update banner, versions display
      pages/          MOD list, logs, settings
      store/          Zustand state and persistence
      i18n/           Japanese/English translation object
scripts/
  sync-version.js     README version replacement used by build/dev
```

There is no `src/shared`, domain layer, application layer, infrastructure adapter layer, worker/utility-process layer, test directory, `.github` directory, or tracked CI configuration. The `docs` directory was empty before this audit report was created.

## 4. Current Feature Inventory

| Feature | UI entry | Renderer path | Preload / IPC | Main behavior and target | Success / failure behavior | Tests |
| --- | --- | --- | --- | --- | --- | --- |
| Installation folder selection | Settings button [`Settings.tsx:17-22`](../../src/renderer/src/pages/Settings.tsx#L17-L22) | Calls `window.api.selectFolder()` | `selectFolder` → `select-folder` [`preload/index.ts:6`](../../src/preload/index.ts#L6) | Directory dialog; stores selected path [`ipc.ts:9-18`](../../src/main/ipc.ts#L9-L18) | Cancel returns `null`; any selected directory is accepted; no marker validation or typed error | None found |
| Settings load | Settings effect [`Settings.tsx:9-15`](../../src/renderer/src/pages/Settings.tsx#L9-L15) | Copies Main value into Zustand state | `getSettings` → `get-settings` [`preload/index.ts:7`](../../src/preload/index.ts#L7) | Reads `palworldInstallPath` from electron-store [`ipc.ts:21-25`](../../src/main/ipc.ts#L21-L25) | Missing value is effectively empty; no migration or invalid-data recovery | None found |
| MOD scan | Dashboard refresh [`ModList.tsx:16-28`](../../src/renderer/src/pages/ModList.tsx#L16-L28) | Calls scan, stores MOD list, then starts conflict scan | `scanMods(path)` → `scan-mods` [`preload/index.ts:8`](../../src/preload/index.ts#L8) | Recursively scans `installPath/Pal/Content/Paks`; scans immediate subdirectories under `installPath/Pal/Binaries/Win64/Mods` [`ipc.ts:31-108`](../../src/main/ipc.ts#L31-L108) | Missing directories return an empty successful result; filesystem failures are caught only in some nested reads or surface as rejected IPC | None found |
| PAK enable/disable | MOD row toggle [`ModList.tsx:149-157`](../../src/renderer/src/pages/ModList.tsx#L149-L157) | Sends the displayed full path | `toggleMod(path, enabled)` → `toggle-mod` [`preload/index.ts:9-10`](../../src/preload/index.ts#L9-L10) | Renames `.pak` ↔ `.pak.disabled` [`ipc.ts:204-231`](../../src/main/ipc.ts#L204-L231) | Missing path may return `false`; rename exceptions are not converted to a transaction result; no backup or collision preflight | None found |
| UE4SS/script toggle | Same MOD row toggle | Same Renderer path and IPC channel | Same `toggle-mod` handler | Rewrites or creates parent `mods.txt` [`ipc.ts:234-277`](../../src/main/ipc.ts#L234-L277) | Catches write failure and returns `false`; direct non-atomic overwrite; no preservation guarantee for line endings/comments | None found |
| Load-order move | Up/down buttons [`ModList.tsx:40-51`](../../src/renderer/src/pages/ModList.tsx#L40-L51) | Reorders an in-memory mixed MOD list, then sends enabled PAK paths | `setLoadOrder(paths)` → `set-load-order` [`preload/index.ts:13`](../../src/preload/index.ts#L13) | Two-pass rename through `__temp_*` then `z_###_*` [`ipc.ts:321-359`](../../src/main/ipc.ts#L321-L359) | Logs individual failures and returns `true`; temporary or partial states can remain | None found |
| Load-order reset | Red reset button [`ModList.tsx:72-83`](../../src/renderer/src/pages/ModList.tsx#L72-L83) | Sends every scanned PAK path, not only positively identified MODs | `resetLoadOrder(paths)` → `reset-load-order` [`preload/index.ts:14`](../../src/preload/index.ts#L14) | Removes a leading `z_###_` by rename [`ipc.ts:151-164`](../../src/main/ipc.ts#L151-L164) | Catches rename errors but always returns `true`; no rollback or collision plan | None found |
| Conflict scan | Automatically after MOD scan [`ModList.tsx:19-22`](../../src/renderer/src/pages/ModList.tsx#L19-L22) | Stores `any[]` and computes conflict/winner badges | `scanConflicts(mods)` → `scan-conflicts` [`preload/index.ts:11`](../../src/preload/index.ts#L11) | Reads enabled PAK paths using `PakReader` and emits assets with more than one MOD [`ipc.ts:167-201`](../../src/main/ipc.ts#L167-L201) | Parser failure is logged and omitted; unsupported/no-assets are indistinguishable; returned object shape does not match Renderer comparisons | None found |
| Log analysis | Logs page and five-second poll [`Logs.tsx:11-27`](../../src/renderer/src/pages/Logs.tsx#L11-L27) | Displays raw tail and four string-pattern diagnoses [`Logs.tsx:29-51`](../../src/renderer/src/pages/Logs.tsx#L29-L51) | `readLogs(path)` → `read-logs` [`preload/index.ts:12`](../../src/preload/index.ts#L12) | Reads latest `Pal-Trace*` tail from `Pal/Saved/Logs` and `Pal/Binaries/Win64/UE4SS.log` [`ipc.ts:111-148`](../../src/main/ipc.ts#L111-L148) | Reads at most 50 KiB per log and returns empty arrays on many errors; read-only in the observed path | None found |
| Update monitoring | `UpdateNotification` mounts from `App` [`App.tsx:13-19`](../../src/renderer/src/App.tsx#L13-L19) | Displays received data; does not compare against local versions [`UpdateNotification.tsx:19-22`](../../src/renderer/src/components/UpdateNotification.tsx#L19-L22) | `checkUpdates()` → `check-updates` [`preload/index.ts:15`](../../src/preload/index.ts#L15) | Fetches SteamCMD, UE4SS GitHub, and PalSchema data; caches for 12 hours [`updateMonitor.ts:11-35`](../../src/main/updateMonitor.ts#L11-L35) | Each endpoint failure collapses to `latest: 'unknown'`; no runtime schema or timeout | None found |
| Japanese/English UI | `translations.ts` is imported by all main feature components | `Language` is a union, and Zustand stores language | No IPC | Static translation object [`translations.ts:1-124`](../../src/renderer/src/i18n/translations.ts#L1-L124) | Basic two-language coverage exists, but several visible strings remain hard-coded in components | None found |
| Version display | Sidebar displays `__APP_VERSION__` [`Sidebar.tsx:19-23`](../../src/renderer/src/components/Sidebar.tsx#L19-L23) | Build-time `__APP_VERSION__` from electron-vite config [`electron.vite.config.ts:15-17`](../../electron.vite.config.ts#L15-L17) | None | `Versions.tsx` separately exposes Electron/Chromium/Node versions but is not imported by `App` | Build-time version is present; separate component appears unused | None found |
| Packaging / installer | No UI entry | Build scripts only | npm/electron-builder | NSIS and ZIP targets in `package.json`; conflicting YAML also exists | `npm run build` passed; Windows packaging was not run | None found |

Not found in the runtime source: Steam library discovery, installation kind classification, Workshop package discovery, `Info.json`, `InstallRules`, `PalModSettings.ini`, `ActiveModList`, `InstallManifest.json`, profiles, dependency graph, compatibility states, ownership records, backups, quarantine, rollback, or operation journals.

## 5. Runtime Architecture

1. `src/main/index.ts` creates a `BrowserWindow`, loads the preload, registers IPC, and loads either the development renderer URL or local HTML [`index.ts:7-59`](../../src/main/index.ts#L7-L59).
2. `src/preload/index.ts` exposes a narrow custom `api` object as `window.api`, but also exposes the broader imported `electronAPI` as `window.electron` through `contextBridge` when context isolation is active [`preload/index.ts:5-29`](../../src/preload/index.ts#L5-L29). The local dependency implements generic IPC, `webFrame`, `webUtils`, and selected `process` properties `node_modules/@electron-toolkit/preload/dist/index.cjs:5-81`.
3. `src/renderer/src/App.tsx` selects Settings, MOD List, or Logs from Zustand state [`App.tsx:8-20`](../../src/renderer/src/App.tsx#L8-L20).
4. `src/main/ipc.ts` owns all observed filesystem reads and mutations, but handlers perform synchronous work directly in the Main Process.
5. There is no shared contract package. The preload implementation, `src/preload/index.d.ts`, and `src/renderer/src/env.d.ts` provide separate declarations rather than one runtime-validated contract.

The separation is adequate as a legacy Electron skeleton, but the current Main module combines IPC routing, path resolution, scanning, parsing orchestration, configuration editing, and mutation. No worker, Utility Process, bounded queue, progress channel, or cancellation channel was found.

## 6. IPC Inventory

All nine `ipcMain.handle` registrations are in `src/main/ipc.ts`; all nine custom invokes are in `src/preload/index.ts`. Each handler ignores the event parameter as `_`; no sender or frame validation was found.

| Channel | Input | Output | Handler / file work | Runtime validation | Risk |
| --- | --- | --- | --- | --- | --- |
| `select-folder` | None | `string \| null` | Dialog; stores raw path [`ipc.ts:9-18`](../../src/main/ipc.ts#L9-L18) | None | Any directory can become the trusted install path |
| `get-settings` | None | Object with store value | Reads electron-store [`ipc.ts:21-25`](../../src/main/ipc.ts#L21-L25) | None | Invalid persisted value is returned as if valid |
| `check-updates` | None | Untyped update object | Network requests and cache [`ipc.ts:27-29`](../../src/main/ipc.ts#L27-L29) | None | Remote data shape and URLs are trusted |
| `scan-mods` | `installPath: string` | `any[]` | Recursive directory reads [`ipc.ts:31-108`](../../src/main/ipc.ts#L31-L108) | None | Renderer controls the root of filesystem reads |
| `read-logs` | `installPath: string` | `{ pal: string[]; ue4ss: string[] }` | Reads log files [`ipc.ts:111-148`](../../src/main/ipc.ts#L111-L148) | None | Renderer controls the read root; errors are lossy |
| `reset-load-order` | `modPaths: string[]` | `boolean` | Renames supplied paths [`ipc.ts:151-165`](../../src/main/ipc.ts#L151-L165) | None | Renderer controls mutation targets; true can mean partial failure |
| `scan-conflicts` | `mods: any[]` | `any[]` | Opens supplied PAK paths [`ipc.ts:167-201`](../../src/main/ipc.ts#L167-L201) | None | Renderer controls parser input and data shape |
| `toggle-mod` | `modPath: string`, `isEnabled: boolean` | `boolean` | Renames PAKs or writes parent `mods.txt` [`ipc.ts:204-278`](../../src/main/ipc.ts#L204-L278) | None | Direct arbitrary-path write/rename surface |
| `set-load-order` | `modPaths: string[]` | `boolean` | Two-pass rename [`ipc.ts:280-362`](../../src/main/ipc.ts#L280-L362) | None | Direct arbitrary-path mutation and partial failure |

There is also a legacy `ipcMain.on('ping')` event in `src/main/index.ts:54-55`; no renderer use was found. `window.api` is a method-level custom API, but `window.electron` is not limited to those nine application-specific channels: `contextBridge.exposeInMainWorld('electron', electronAPI)` publishes the toolkit object [`preload/index.ts:18-21`](../../src/preload/index.ts#L18-L21). In the locally installed `@electron-toolkit/preload` v3.0.2, the object contains the following exposed surfaces:

| `window.electron` surface | Local dependency evidence | Exposed |
| --- | --- | --- |
| `ipcRenderer.send` | `node_modules/@electron-toolkit/preload/dist/index.cjs:7-9` | Yes |
| `ipcRenderer.sendSync` | `node_modules/@electron-toolkit/preload/dist/index.cjs:20-22` | Yes |
| `ipcRenderer.invoke` | `node_modules/@electron-toolkit/preload/dist/index.cjs:29-31` | Yes |
| `ipcRenderer.on` | `node_modules/@electron-toolkit/preload/dist/index.cjs:32-37` | Yes |
| `ipcRenderer.once` | `node_modules/@electron-toolkit/preload/dist/index.cjs:38-42` | Yes |
| `ipcRenderer.removeListener` | `node_modules/@electron-toolkit/preload/dist/index.cjs:44-47` | Yes |
| `ipcRenderer.removeAllListeners` | `node_modules/@electron-toolkit/preload/dist/index.cjs:48-50` | Yes |
| `webFrame` | `node_modules/@electron-toolkit/preload/dist/index.cjs:52-65` | Yes |
| `webUtils.getPathForFile` | `node_modules/@electron-toolkit/preload/dist/index.cjs:67-71` | Yes |
| `process.platform` | `node_modules/@electron-toolkit/preload/dist/index.cjs:72-75` | Yes |
| `process.versions` | `node_modules/@electron-toolkit/preload/dist/index.cjs:76-78` | Yes |
| `process.env` | `node_modules/@electron-toolkit/preload/dist/index.cjs:79-81` | Yes; returned as a shallow copy |

This is a generic IPC capability surface, not a direct exposure of the raw Electron module object. The distinction is material: the custom `window.api` names nine application operations, while `window.electron.ipcRenderer.*` accepts arbitrary channel names and arguments subject only to the toolkit wrapper and Electron serialization.

## 7. Filesystem Operation Inventory

| Location | Operations | Input / target | Path and ownership checks | Backup / rollback / partial failure |
| --- | --- | --- | --- | --- |
| `scripts/sync-version.js:8-23` | `readFileSync`, `existsSync`, `writeFileSync` | Repository `package.json`, `README_JA.md`, `README_EN.md` | Fixed repository-relative paths; no transaction | No backup; direct write; invoked by `dev` and `build` |
| `ipc.ts:40-65` | `existsSync`, `readdirSync`, `statSync` | Renderer `installPath` → recursive `Pal/Content/Paks` | No canonicalization or containment; no ownership | Read-only; synchronous and unbounded recursion |
| `ipc.ts:67-105` | `existsSync`, `readdirSync`, `readFileSync`, `statSync` | Renderer `installPath` → `Pal/Binaries/Win64/Mods` and `mods.txt` | No validation or ownership | Read-only scan, except same raw path later feeds mutations |
| `ipc.ts:117-145` | `existsSync`, `readdirSync`, `statSync`, `openSync`, `readSync`, `closeSync` | Renderer `installPath` → `Pal/Saved/Logs` and `UE4SS.log` | No containment; symlink/reparse handling not checked | Read-only; file descriptors are not closed in a `finally` if a read throws |
| `ipc.ts:151-164` | `renameSync` | Renderer-supplied `modPaths` | Only existence and filename regex; no ownership or root check | Per-file errors logged; handler still returns `true` |
| `ipc.ts:204-231` | `renameSync` | Renderer-supplied `modPath` ending in `.pak`/`.pak.disabled` | Extension check only; no root, owner, symlink, process, or collision check | No backup or rollback; exceptions can reject IPC |
| `ipc.ts:240-277` | `readFileSync`, `writeFileSync` | Parent of raw `modPath` → `mods.txt` | No validation; MOD name is interpolated into a regex | Direct overwrite/create; no atomic replacement or rollback |
| `ipc.ts:321-359` | `renameSync` | Renderer-supplied enabled PAK paths → `__temp_*` → `z_###_*` | Extension check only; no canonical containment or owner check | Two-pass rename is not a durable transaction; failures leave temp/partial state |
| `pakReader.ts:25-36,43-101` | `openSync`, `statSync`, `readSync`, `closeSync`, `Buffer.alloc` | Renderer-derived PAK path during conflict scan | No independent path validation; numeric bounds not validated | Parser exception is caught by IPC and omitted from result |
| `updateMonitor.ts:16-35` | `store.get`, `store.set` | `updateCache` | No schema validation or migration | Cache failure state is persisted for up to 12 hours |
| `ipc.ts:17,23` / `store.ts:1-7` | `store.set`, `store.get` | `palworldInstallPath` | No schema or marker validation | No recovery or migration |

No use of `copyFile`, `unlink`, `rm`, `mkdir`, `createWriteStream`, `child_process`, shell/PowerShell execution, or external parser process was found in the tracked runtime source. The only `shell.openExternal` use is `src/main/index.ts:26-28`.

## 8. MOD Ownership and Path Safety

### Observed path reachability

- `Pal/Content/Paks`: explicitly constructed and recursively traversed [`ipc.ts:34,40-65`](../../src/main/ipc.ts#L34-L65). A `.pak` below any scanned subdirectory is classified as a PAK MOD candidate, including files in a nested directory if present.
- `Pal/Content/Paks/LogicMods`: not explicitly constructed, but reachable indirectly through the recursive PAK scan if it is below `Pal/Content/Paks`.
- `Pal/Binaries/Win64/Mods`: explicitly constructed and scanned for immediate subdirectories [`ipc.ts:35,67-105`](../../src/main/ipc.ts#L35-L105).
- `Pal/Saved/Logs`: explicitly read for `Pal-Trace*` logs [`ipc.ts:112-130`](../../src/main/ipc.ts#L112-L130).
- `Pal/Binaries/Win64/UE4SS.log`: explicitly read [`ipc.ts:113,135-145`](../../src/main/ipc.ts#L113-L145).
- `Pal/Saved` and `Pal/Saved/SaveGames`: no general traversal or write was found. Save data is not accessed through the observed constructed paths.
- Root `Mods`, `Mods/Workshop`, `Mods/ManagedMods`, and `Mods/NativeMods`: no source-level path construction or discovery was found.

The last group must not be interpreted as safe against arbitrary IPC input: `scan-mods`, `read-logs`, `toggle-mod`, `reset-load-order`, and `set-load-order` accept raw absolute paths or path arrays from the Renderer.

### Ownership and MOD identification

- `.pak` or `.pak.disabled` suffix is the only PAK candidate condition [`ipc.ts:49-58`](../../src/main/ipc.ts#L49-L58).
- There is no game-owned PAK exclusion, PalGuard ownership record, import record, hash-based identity, external-manager distinction, or unknown-file read-only state.
- `.pak.disabled` is recognized as disabled by suffix. Case variants are not handled by the case-sensitive checks.
- `z_###_` is treated as a legacy filename prefix by load-order reset and set operations [`ipc.ts:156-160,289-300`](../../src/main/ipc.ts#L156-L160).
- The reset UI sends all scanned PAK paths, not a positively identified MOD subset [`ModList.tsx:75-78`](../../src/renderer/src/pages/ModList.tsx#L75-L78).
- Collision and same-name preflight is absent for toggle/reset. Set-load-order attempts a two-pass rename but does not build a validated ownership/target plan before the first rename.
- A MOD directory name is inserted into a dynamically constructed regular expression without escaping [`ipc.ts:243-250`](../../src/main/ipc.ts#L243-L250).

This creates a credible P0/P1 path from the UI/IPC to game-owned or unknown files. No real file was touched during this audit.

## 9. PAK Parser and Conflict Detection

### Parser assumptions directly visible in code

- Magic is hard-coded as `0x5A6F12E1` [`pakReader.ts:3-4`](../../src/main/pakReader.ts#L3-L4).
- The reader uses the last 256 bytes and comments that the expected format is probably version 11 [`pakReader.ts:48-56`](../../src/main/pakReader.ts#L48-L56).
- It reads fixed offsets for version, index offset, and index size [`pakReader.ts:63-72`](../../src/main/pakReader.ts#L63-L72). The comments and code use different relative offsets: the comments state `magic - 37/-33/-25`, while the code reads `magicOffset - 33/-29/-21`.
- The offset and size are read as signed `bigint` values and converted to `number` for file reads and allocation [`pakReader.ts:70-76`](../../src/main/pakReader.ts#L70-L76).
- The full declared index is allocated in one `Buffer.alloc(Number(info.indexSize))` call [`pakReader.ts:96-101`](../../src/main/pakReader.ts#L96-L101).
- The index is not parsed into PAK entries. It is decoded as Latin-1 and regex-scanned for `/Pal/Content/...` paths ending in `.uasset`, `.umap`, or `.uexp` [`pakReader.ts:88-115`](../../src/main/pakReader.ts#L88-L115).

### Missing validation and formats

The reader does not visibly validate non-negative values, safe integer conversion, footer/index bounds, `indexOffset + indexSize <= fileSize`, read lengths, memory limits, encryption state, index hash, compression/index variants, IoStore (`.utoc`/`.ucas`), cancellation, or parser version/capability. It does not provide a cache or parser confidence result.

### Failure-state collapse

- Magic mismatch returns `null` [`pakReader.ts:58-61`](../../src/main/pakReader.ts#L58-L61).
- `getAssetPaths()` converts that to `[]` [`pakReader.ts:92-95`](../../src/main/pakReader.ts#L92-L95).
- Other parser exceptions are caught by `scan-conflicts`, logged, and omitted from the returned conflict list [`ipc.ts:170-201`](../../src/main/ipc.ts#L170-L201).

Therefore, unsupported, unreadable, corrupt, encrypted, non-matching, and genuinely empty results are not represented as distinct states. The audit does not adjudicate the external PAK specification; it records the implementation assumptions and the unsafe ambiguity.

### Conflict and winner behavior

Main stores `{ name, path }` objects in `conflict.mods` [`ipc.ts:168-182`](../../src/main/ipc.ts#L168-L182). Renderer checks `conflict.mods.includes(m.name)` in both winner calculation and row association [`ModList.tsx:53-61,106-110`](../../src/renderer/src/pages/ModList.tsx#L53-L61). Since the array contains objects rather than strings, the comparisons are not shape-compatible. The conflict array is typed as `any[]`, so typecheck does not catch this. No authoritative game load-order proof is produced.

## 10. Persistence and Configuration

- Main persistence is an untyped `electron-store` instance with one default key, `palworldInstallPath` [`store.ts:1-7`](../../src/main/store.ts#L1-L7). The file begins with `// @ts-nocheck`.
- `updateCache` is dynamically added with `{ timestamp, data }` and has no runtime schema, migration, or corruption recovery [`updateMonitor.ts:16-35`](../../src/main/updateMonitor.ts#L16-L35).
- Renderer persistence uses Zustand `persist` under `palguard-storage` and persists the full app state [`useStore.ts:27-44`](../../src/renderer/src/store/useStore.ts#L27-L44).
- That state includes the selected absolute `palworldPath` and every MOD's absolute `path` [`useStore.ts:5-19`](../../src/renderer/src/store/useStore.ts#L5-L19).
- Main and Renderer therefore hold duplicate, independently mutable path state. The Renderer state is also used as the source of path arguments to privileged IPC calls.
- No version field, migration function, schema validation, backup-before-migration, invalid-state quarantine, or separation of preferences from discovered runtime state was found.
- `deleteAppDataOnUninstall: true` is configured in the NSIS package block [`package.json:42-47`](../../package.json#L42-L47); the repository has no state export/recovery workflow.

## 11. Network and Update Monitoring

- `checkUpdates` reads a 12-hour cache and fetches three sources in parallel [`updateMonitor.ts:11-35`](../../src/main/updateMonitor.ts#L11-L35).
- The endpoints are hard-coded to `api.steamcmd.net`, `UE4SS-RE/RE-UE4SS`, and `Okaetsu/PalSchema` [`updateMonitor.ts:25-29,41-57`](../../src/main/updateMonitor.ts#L25-L57).
- The request includes a fixed `User-Agent` [`updateMonitor.ts:74-80`](../../src/main/updateMonitor.ts#L74-L80).
- `fetchJson` has no visible timeout, cancellation, response-size limit, redirect validation, or rate-limit handling [`updateMonitor.ts:73-96`](../../src/main/updateMonitor.ts#L73-L96).
- JSON is parsed without a runtime schema. GitHub response fields and nested Steam fields are accessed through unvalidated values [`updateMonitor.ts:41-69,83-94`](../../src/main/updateMonitor.ts#L41-L94).
- Endpoint failures are reduced to `{ latest: 'unknown' }` and can be cached for 12 hours [`updateMonitor.ts:47-52,65-70`](../../src/main/updateMonitor.ts#L47-L70).
- The Renderer places `info.url` into an external anchor [`UpdateNotification.tsx:40-60`](../../src/renderer/src/components/UpdateNotification.tsx#L40-L60). The component intentionally displays any received data rather than comparing a local version [`UpdateNotification.tsx:19-22`](../../src/renderer/src/components/UpdateNotification.tsx#L19-L22).

The URLs visible in source use HTTPS, but endpoint correctness and current API contracts were not externally verified in this Stage.

## 12. Electron Security

### BrowserWindow and navigation

- `sandbox: false` is explicit [`index.ts:16-19`](../../src/main/index.ts#L16-L19).
- `nodeIntegration`, `contextIsolation`, and `webSecurity` are not explicitly set in the BrowserWindow options [`index.ts:9-20`](../../src/main/index.ts#L9-L20). The application therefore relies on Electron defaults for those settings while explicitly disabling sandboxing.
- A CSP meta tag exists in `src/renderer/index.html:5-9`: `default-src 'self'`, `script-src 'self'`, `style-src 'self' 'unsafe-inline'`, and `img-src 'self' data:`. No `connect-src` or navigation policy is declared there.
- New-window requests are denied but sent directly to `shell.openExternal(details.url)` [`index.ts:26-29`](../../src/main/index.ts#L26-L29). No protocol or host allowlist is applied.
- The production path loads local HTML; the development path trusts `ELECTRON_RENDERER_URL` [`index.ts:31-36`](../../src/main/index.ts#L31-L36).

### Preload and IPC boundary

- The custom `window.api` is narrow in method count, but methods accept raw filesystem paths and `any[]` data [`preload/index.ts:5-16`](../../src/preload/index.ts#L5-L16). Separately, `window.electron` exposes the toolkit's generic IPC methods, `webFrame`, `webUtils.getPathForFile`, and `process.platform`, `process.versions`, and `process.env` `node_modules/@electron-toolkit/preload/dist/index.cjs:5-81`.
- `src/preload/index.d.ts` declares `window.api: unknown` [`preload/index.d.ts:3-7`](../../src/preload/index.d.ts#L3-L7), while `src/renderer/src/env.d.ts` declares a separate `IAPI` shape and `window.electron: any` [`env.d.ts:3-20`](../../src/renderer/src/env.d.ts#L3-L20).
- All Main handlers use `_` for the event parameter; no sender frame, origin, or expected local document validation is visible.
- No runtime validation library or `safeParse`-style validation was found.

## 13. Type Safety and Error Handling

Measured source counts:

- 16 `any` token matches in `src` (15 code uses plus one comment match)
- 3 `@ts-*` directive matches
- 39 synchronous filesystem calls in `src/main`

Important uses include:

- `src/main/store.ts:1` uses `@ts-nocheck`.
- `src/main/ipc.ts:37,167,192` uses `any[]` for MODs and conflicts.
- `src/preload/index.ts:8,11,15` returns or accepts `any`.
- `src/preload/index.ts:26-29` uses `@ts-ignore` in the non-isolated fallback.
- `src/renderer/src/env.d.ts:18` declares `window.electron: any`.
- `src/renderer/src/pages/ModList.tsx:8` uses `any[]` for conflicts, hiding the object/string mismatch.
- `src/renderer/src/components/UpdateNotification.tsx:46` casts the update object to `any`.
- `src/renderer/src/pages/Settings.tsx:58` casts the language value to `any`.

Error handling is mostly console-only or lossy:

- `mods.txt` read failures are logged and scanning continues [`ipc.ts:71-83`](../../src/main/ipc.ts#L71-L83).
- Log read failures are logged and empty/default output remains [`ipc.ts:121-148`](../../src/main/ipc.ts#L121-L148).
- PAK failures are logged and removed from conflict evidence [`ipc.ts:184-187`](../../src/main/ipc.ts#L184-L187).
- Load-order failures are logged while handlers return `true` [`ipc.ts:151-164,347-361`](../../src/main/ipc.ts#L151-L164).
- Renderer operations generally catch only to `console.error`, with no typed user-facing error, retryability, rollback availability, or partial-failure report [`ModList.tsx:16-37`](../../src/renderer/src/pages/ModList.tsx#L16-L37).

`npm run typecheck` passes because the TypeScript boundaries are permissive; that pass is not evidence of runtime IPC shape safety.

## 14. Performance Risks

- MOD discovery uses recursive synchronous directory reads with no depth, file-count, byte, cancellation, or generation limit [`ipc.ts:40-65`](../../src/main/ipc.ts#L40-L65).
- Main Process log reads and PAK reads are synchronous [`ipc.ts:117-145`](../../src/main/ipc.ts#L117-L145; `pakReader.ts:25-101`).
- Conflict scans parse enabled PAKs sequentially on every refresh, with no cache or bounded worker queue [`ipc.ts:170-190`](../../src/main/ipc.ts#L170-L190).
- `Buffer.alloc(Number(info.indexSize))` can allocate the entire declared PAK index without a safety limit [`pakReader.ts:96-101`](../../src/main/pakReader.ts#L96-L101).
- The Logs page polls every five seconds [`Logs.tsx:11-18`](../../src/renderer/src/pages/Logs.tsx#L11-L18), which can overlap with other Main Process work.
- `setLoadOrder`, `resetLoadOrder`, and toggle flows call `refresh()` without awaiting it in some paths [`ModList.tsx:30-50,73-79`](../../src/renderer/src/pages/ModList.tsx#L30-L50).

These are code-level freeze, stale-result, and contention risks. No performance benchmark was run, so measured latency or memory impact is unknown.

## 15. Build, Dependency, and Release State

### Package metadata and scripts

- Current `package.json` reports version `1.2.1`, author `PalGuard Dev`, and placeholder homepage `https://github.com/example/palguard` [`package.json:2-7`](../../package.json#L2-L7).
- Its build block uses `com.palguard.app` and `PalGuard` [`package.json:8-10`](../../package.json#L8-L10). The staged pre-existing change adds a Windows ZIP target [`package.json:25-39`](../../package.json#L25-L39).
- Runtime also sets `com.palguard.app` [`src/main/index.ts:43-46`](../../src/main/index.ts#L43-L46).
- `electron-builder.yml` conflicts with this: `com.electron.app`, product `y`, executable `y`, and generic update URL `https://example.com/auto-updates` [`electron-builder.yml:1-2,14-15,41-43`](../../electron-builder.yml#L1-L2).
- Root `README.md` remains an Electron template headed `# y` [`README.md:1-34`](../../README.md#L1-L34).
- `scripts/sync-version.js` writes localized READMEs during `dev` and `build` [`scripts/sync-version.js:8-23`](../../scripts/sync-version.js#L8-L23; `package.json:56-63`).
- `package-lock.json` exists locally but is ignored by `.gitignore:6`; it currently has root package name `y` and version `1.0.0`, which conflicts with `package.json`.
- NSIS is configured with `deleteAppDataOnUninstall: true` [`package.json:42-47`](../../package.json#L42-L47).

### Dependencies

The application uses Electron, electron-vite, React, TypeScript, Zustand, electron-store, Tailwind, ESLint, Prettier, and electron-builder. No dependency change was made or requested in this Stage. The lockfile is not tracked, so the declared semver ranges are not a reproducible repository installation contract.

## 16. Test and Verification State

No `test` script exists in `package.json:49-63`. No test file, parser fixture, temporary-directory integration test, UI test, or tracked CI workflow was found in the repository file inventory. `docs` contained no test procedure before this report.

Validation executed without dependency changes:

| Command | Result | Evidence / note |
| --- | --- | --- |
| `git status --short --branch` | PASS | Baseline was `main...origin/main` with the pre-existing changes listed in Section 1 |
| `git branch --show-current` | PASS | `main` |
| `git rev-parse HEAD` | PASS | `bf76e5b083ffe450443827cdd5fd6d157aed98da` |
| `git rev-parse origin/main` | PASS | Same SHA as HEAD |
| `git log -5 --oneline --decorate` | PASS | HEAD is tag `1.2.1`; no checkout/pull/reset was performed |
| `git ls-files` | PASS | Used to inventory tracked source/config; no tests or CI workflow present |
| `git grep` filesystem / type patterns | PASS | Used to enumerate operations, `any`, `@ts-*`, TODO/FIXME |
| `npm run lint` | FAIL | ESLint exited 1: 42 errors and 1314 warnings; errors include `require()` imports and missing return type in `scripts/sync-version.js`, `any`/`prefer-const` issues in runtime code, with extensive CRLF/Prettier warnings |
| `npm run typecheck` | PASS | Node and web TypeScript projects both completed successfully |
| `npm run build` | PASS | `version-sync`, typecheck, and electron-vite production build completed successfully; no package install occurred |
| `git diff --check` | FAIL | Pre-existing CRLF changes in `README_EN.md` and `README_JA.md` are reported as trailing whitespace; files were not altered by the audit |
| `git diff --cached --check` | PASS | Pre-existing staged `package.json` change passes this check |
| `git status --short` after validation | PASS | Still only the pre-existing files plus this audit report are changed/untracked |

`npm run build:unpack` and `npm run build:win` were not run. They are packaging operations and are not required to establish the source/type/build facts above; the latter also risks producing additional ignored artifacts.

## 17. Findings

### PG-S0-001 — Renderer-controlled raw paths can reach arbitrary local mutations

- Severity: P0
- Confidence: High
- Category: Filesystem safety / IPC boundary
- Evidence:
  - `src/preload/index.ts:8-14` accepts raw `path` and `modPaths` values.
  - `src/preload/index.ts:20-21` publishes `electronAPI` as `window.electron`; the local dependency exposes generic `ipcRenderer` methods and other Electron-adjacent APIs `node_modules/@electron-toolkit/preload/dist/index.cjs:5-81`.
  - `src/main/ipc.ts:31-35,111-113,151-164,204-231,280-361` accepts those values and constructs or mutates filesystem paths.
  - `src/main/ipc.ts:222,228,259,268,339,355` performs direct rename/write operations.
- Current Behavior: The Main Process trusts Renderer-supplied paths. Extension checks and `existsSync` checks are the only guards on the mutating handlers.
- Risk: A compromised Renderer, stale manipulated persisted state, or malformed IPC caller can request rename/write operations outside a verified Palworld root, including unknown or game-owned files.
- Failure Scenario: A `toggle-mod` call supplies an absolute path ending in `.pak`; the handler renames it to `.pak.disabled` without checking that it belongs to a tracked MOD under the selected installation.
- Recommendation: Make the next filesystem-security audit replace raw path authority with Main-owned opaque identities, canonical containment, ownership classification, reparse-point handling, and explicit approved roots before any mutation.
- Implementation Required Now: No
- Requires Sol Review: Yes

### PG-S0-002 — Multi-file rename operations have no rollback and can report false success

- Severity: P1
- Confidence: High
- Category: Transaction integrity / data safety
- Evidence:
  - `src/main/ipc.ts:321-359` performs a two-pass rename through temporary names and catches failures without reversing completed work.
  - `src/main/ipc.ts:347-361` logs temp/final rename failures and returns `true`.
  - `src/main/ipc.ts:151-164` similarly catches reset failures and returns `true`.
- Current Behavior: A multi-file operation is applied directly. Temporary paths are not journaled, preflighted, validated after each phase, or rolled back. The boolean result can be successful after partial failure.
- Risk: MODs can be left with temporary names, missing intended load-order prefixes, or a partially applied order while the UI treats the operation as complete.
- Failure Scenario: Pass 1 renames several PAKs, pass 2 fails on one destination, and the handler returns `true`; the user restarts the game with a mixed set of temporary and final names.
- Recommendation: Treat load-order and toggle operations as explicit dry-run plans with durable journal, backup/quarantine policy, postcondition validation, and automatic rollback in a dedicated transaction audit.
- Implementation Required Now: No
- Requires Sol Review: Yes

### PG-S0-003 — `.pak` filename detection has no game-owned or unknown-file ownership boundary

- Severity: P0
- Confidence: High
- Category: MOD ownership / game-file protection
- Evidence:
  - `src/main/ipc.ts:49-58` classifies every `.pak` and `.pak.disabled` found under the recursive PAK root as a MOD record.
  - `src/renderer/src/pages/ModList.tsx:75-78` sends all scanned PAK paths to reset-load-order.
  - `src/main/ipc.ts:207-231` toggles any supplied PAK path by suffix alone.
- Current Behavior: The scanner does not distinguish a Palworld base PAK, a user MOD, an external-manager file, or an unknown file. No PalGuard ownership record or positive import identity exists.
- Risk: Game-owned or unknown PAKs can appear as MODs and reach rename operations, risking game corruption and false MOD state.
- Failure Scenario: A base game PAK is returned by the recursive scanner and the user presses reset; the UI sends it with the other PAKs because there is no ownership filter.
- Recommendation: Make ownership classification and safe read-only treatment of unknown files a prerequisite for any future mutation work; do not infer ownership from extension, filename, or successful parsing.
- Implementation Required Now: No
- Requires Sol Review: Yes

### PG-S0-004 — Unsupported or malformed PAKs collapse into empty asset results

- Severity: P1
- Confidence: High
- Category: PAK parsing / conflict detection
- Evidence:
  - `src/main/pakReader.ts:48-72` assumes a fixed footer layout and reads fixed offsets.
  - `src/main/pakReader.ts:70-76,96-101` converts signed `bigint` offsets/sizes to `number` and allocates the declared index without bounds or memory validation.
  - `src/main/pakReader.ts:58-60,92-95` maps magic mismatch to `null`, then to `[]`.
  - `src/main/ipc.ts:184-201` logs parser errors and returns only accumulated conflicts.
- Current Behavior: No capability, confidence, `unsupported`, `corrupt`, or `parse-failed` state is returned. The parser regex-scans binary data rather than parsing entries, and `.utoc`/`.ucas` handling is absent.
- Risk: A corrupt, encrypted, newer, unsupported, or maliciously sized PAK can be presented as conflict-free or can cause excessive allocation/blocking.
- Failure Scenario: A PAK has a valid file but an unsupported footer/magic; `getAssetPaths()` returns an empty list, so the conflict map records no evidence and the UI shows no conflict for that file.
- Recommendation: Conduct a dedicated parser-capability audit with synthetic fixtures and preserve failure states separately from empty asset lists before relying on conflict results.
- Implementation Required Now: No
- Requires Sol Review: Yes

### PG-S0-005 — Main/Renderer conflict data shapes are incompatible

- Severity: P1
- Confidence: High
- Category: IPC contract / conflict UI
- Evidence:
  - `src/main/ipc.ts:168-182` stores `conflict.mods` as objects containing `name` and `path`.
  - `src/renderer/src/pages/ModList.tsx:53-61,106-110` uses `conflict.mods.includes(m.name)` as if the array contained strings.
  - `src/renderer/src/pages/ModList.tsx:8` types conflicts as `any[]`.
- Current Behavior: The returned conflict structure is not represented by a shared typed contract, and UI association/winner logic compares different value types.
- Risk: Conflicts may not attach to MOD rows and Winner badges may be wrong or absent; the UI can misstate load-order evidence.
- Failure Scenario: Main returns `[{ name: 'A.pak', path: '...' }]`; Renderer calls `includes('A.pak')`, which does not match the object.
- Recommendation: Define one typed conflict contract and test Main-to-Renderer serialization and winner calculation with synthetic records.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-006 — IPC has no runtime payload or sender/frame validation

- Severity: P1
- Confidence: High
- Category: Electron IPC security / input validation
- Evidence:
  - `src/main/ipc.ts:31,111,151,167,204,280` accepts handler inputs while ignoring the IPC event as `_`.
  - `src/preload/index.ts:8-15` exposes raw path and `any[]` arguments.
  - `src/preload/index.ts:20-21` also publishes `window.electron`; `@electron-toolkit/preload` exposes generic `ipcRenderer.send`, `sendSync`, `invoke`, `on`, `once`, `removeListener`, and `removeAllListeners`, plus `webFrame`, `webUtils`, and selected `process` values `node_modules/@electron-toolkit/preload/dist/index.cjs:5-81`.
  - `src/preload/index.d.ts:3-7` declares `api` as `unknown`, while `src/renderer/src/env.d.ts:3-20` declares a separate contract.
  - No schema validator, `safeParse`, sender-frame check, or origin check was found in the tracked source.
- Current Behavior: TypeScript declarations are the only apparent shape guidance; Main handlers operate directly on untrusted runtime values.
- Risk: Malformed or unexpected payloads can reach filesystem and parser code, and unauthorized frames are not rejected by an explicit policy.
- Failure Scenario: A caller sends an object where a path string is expected or sends a path array containing unrelated files; handler behavior is determined by ad hoc string methods and filesystem calls.
- Recommendation: Make shared runtime-validated request/response contracts and sender/frame validation a separate IPC hardening gate before expanding functionality.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-007 — Electron sandbox and external URL handling do not meet the target security posture

- Severity: P1
- Confidence: High
- Category: Electron security
- Evidence:
  - `src/main/index.ts:16-19` explicitly sets `sandbox: false`.
  - `src/main/index.ts:26-29` passes `details.url` directly to `shell.openExternal`.
  - `src/renderer/src/components/UpdateNotification.tsx:46,51-54` uses update response data as an external link.
  - `src/renderer/index.html:5-9` contains a CSP, but no URL allowlist or navigation policy is visible in source.
- Current Behavior: New-window creation is denied, but the URL is still opened externally without protocol/host validation. Browser security options are partly implicit and sandboxing is disabled.
- Risk: A future or malformed untrusted URL can leave the application boundary through the external opener; a renderer compromise has a weaker isolation boundary.
- Failure Scenario: A remote response supplies a non-allowlisted `html_url`, the Renderer creates a target-blank link, and the Main window-open handler opens it without parsing or validating the destination.
- Recommendation: Run an Electron security audit covering explicit webPreferences, navigation policy, URL parsing/allowlists, sender validation, and sandbox migration.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-008 — Update monitoring trusts unbounded, unvalidated network responses

- Severity: P1
- Confidence: High
- Category: Network / update metadata
- Evidence:
  - `src/main/updateMonitor.ts:73-96` concatenates response chunks without a size limit, has no visible timeout, and calls `JSON.parse` without schema validation.
  - `src/main/updateMonitor.ts:41-69` accesses remote fields and returns URL fields without runtime validation.
  - `src/main/updateMonitor.ts:47-52,65-70` reduces endpoint failures to `latest: 'unknown'` and caches the result.
- Current Behavior: HTTPS-looking constants are used, but response size, redirect behavior, JSON shape, URL host, and stale/error distinction are not enforced in code.
- Risk: Malformed responses can cause memory growth or misleading update links/status; failures are cached as if they were ordinary unknown version data.
- Failure Scenario: An endpoint returns a very large body or a structurally valid JSON object with an unexpected URL; the monitor accepts it and the UI renders the URL.
- Recommendation: Isolate update monitoring from safety-critical operations and audit its timeout, bounded response, schema, URL allowlist, cache, and error-state contracts.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-009 — Privileged paths and discovered MOD records are duplicated into Renderer persistence

- Severity: P2
- Confidence: High
- Category: Persistence / state authority
- Evidence:
  - `src/main/ipc.ts:17-23` stores and reads the install path through electron-store.
  - `src/renderer/src/store/useStore.ts:5-19,27-44` persists `palworldPath` and MOD records containing absolute `path` values.
- Current Behavior: Main and Renderer persist overlapping path state without schema, version, migration, or authoritative reconciliation.
- Risk: Stale or user-modified Renderer storage can feed obsolete paths back into privileged IPC operations and can make UI state disagree with actual deployment state.
- Failure Scenario: A moved installation leaves a stale serialized MOD path; a later action sends that stale path to `toggle-mod` and the Main Process acts on whatever file now exists there.
- Recommendation: Treat Main-owned installation/MOD identity as authoritative and scope Renderer persistence to non-privileged preferences after a persistence/migration audit.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-010 — Synchronous, unbounded Main Process work can freeze the application

- Severity: P2
- Confidence: High
- Category: Performance / availability
- Evidence:
  - `src/main/ipc.ts:40-65` recursively uses synchronous directory operations.
  - `src/main/ipc.ts:117-145` synchronously reads log tails.
  - `src/main/pakReader.ts:25-52,96-101` synchronously opens/reads and allocates the complete declared index.
  - `src/renderer/src/pages/Logs.tsx:11-18` polls every five seconds.
- Current Behavior: Scans, log reads, PAK parsing, and mutations run in or are called by the Main Process without worker isolation, bounded concurrency, cancellation, or progress events.
- Risk: Large directories, large PAK indexes, or malformed inputs can block the event loop, reduce responsiveness, and amplify overlapping scans.
- Failure Scenario: A refresh scans a large recursive PAK tree while conflict parsing allocates a large index; the Main Process cannot service the UI promptly.
- Recommendation: Perform a bounded performance audit using synthetic directories/fixtures and define worker, cancellation, progress, and scan-generation requirements before implementation.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-011 — Permissive types and console-only errors hide safety-relevant failures

- Severity: P2
- Confidence: High
- Category: Type safety / diagnostics
- Evidence:
  - `src/main/store.ts:1` uses `@ts-nocheck`.
  - `src/main/ipc.ts:37,167,192`, `src/preload/index.ts:8,11,15`, `src/renderer/src/env.d.ts:18`, and `src/renderer/src/pages/ModList.tsx:8` use `any`.
  - `src/preload/index.ts:26-29` uses `@ts-ignore`.
  - `src/main/ipc.ts:80-82,131,145,184-187,261-273` and `src/renderer/src/pages/ModList.tsx:23-24` primarily log errors or reduce them to booleans/empty arrays.
- Current Behavior: Runtime shapes, partial operations, parse capability, and affected paths are not represented by stable error/result contracts.
- Risk: Typecheck can pass while contract mismatches and partial failures reach the UI without actionable recovery information.
- Failure Scenario: An IPC operation fails after changing some files; the console contains an exception, but the Renderer receives `true` or performs a refresh with no partial-failure state.
- Recommendation: Make typed result/error contracts and structured diagnostics part of the test-foundation audit; preserve user-safe details, recoverability, and rollback availability.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-012 — Build, installer, repository, and update identities conflict

- Severity: P2
- Confidence: High
- Category: Build / release configuration
- Evidence:
  - `package.json:7-10` uses placeholder homepage but PalGuard app identity.
  - `electron-builder.yml:1-2,14-15,41-43` uses template app ID/product/executable/update URL values.
  - `src/main/index.ts:43-46` sets `com.palguard.app` at runtime.
  - `README.md:1` is still headed `# y`.
  - `.gitignore:6` ignores `package-lock.json`; the local lock root is `y@1.0.0` while `package.json` is `pal-guard@1.2.1`.
- Current Behavior: Multiple configuration sources describe different products and update destinations. The actual precedence during every packaging route was not established in this Stage.
- Risk: Installers, shortcuts, executable names, update publishing, app identity, and uninstall behavior may not match the intended PalGuard product or may break state continuity.
- Failure Scenario: A Windows packaging invocation selects YAML values and emits an executable named `y` with a template app ID despite the runtime and package metadata using PalGuard values.
- Recommendation: Run a dedicated packaging/configuration audit to establish one source of truth, verify builder precedence, and reconcile updater/product metadata before release work.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-013 — No automated regression, parser, transaction, UI, or CI coverage exists

- Severity: P2
- Confidence: High
- Category: Verification foundation
- Evidence:
  - `package.json:49-63` contains lint, typecheck, build, and packaging scripts but no `test` script.
  - `git ls-files` found no test directory, fixture, or workflow file; `.github` is absent.
  - The source contains no temporary-directory, rollback, parser fixture, IPC contract, or UI test implementation.
- Current Behavior: `npm run typecheck` and `npm run build` can pass without exercising filesystem safety, parser failure states, or UI contract correctness.
- Risk: P0/P1 regressions can be introduced without automated detection, especially in rename, ownership, parser, and Main/Renderer contract paths.
- Failure Scenario: A future change modifies the conflict object shape or rename error result; build still passes because the boundary is typed with `any` and no behavioral test fails.
- Recommendation: Prioritize a test-foundation audit with generated fixtures and temporary directories; do not use build success as evidence of safety.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-014 — Update and conflict UX can overstate certainty and contains hard-coded strings

- Severity: P3
- Confidence: High
- Category: UX / localization / diagnostics
- Evidence:
  - `src/renderer/src/components/UpdateNotification.tsx:19-22` states that the banner currently shows data if received rather than a detected newer version.
  - `src/renderer/src/pages/ModList.tsx:99,167` contains hard-coded `MOD名` and `Winner` text outside the translation object.
  - `src/renderer/src/pages/Settings.tsx:61-62` hard-codes language option labels.
  - `src/renderer/src/components/Versions.tsx:3-15` is not imported by `App.tsx`.
- Current Behavior: Japanese/English translation tables exist, but some visible strings and certainty labels are component-local; update and conflict views do not expose unsupported/unknown states.
- Risk: Users may interpret informational data as a verified update or conflict winner, and language completeness can drift.
- Failure Scenario: A failed endpoint returns `unknown`, the banner still appears, and the UI presents the result under an update-information heading without a distinct failure state.
- Recommendation: Include certainty, partial-failure, accessibility, and localization completeness in the later UX audit after the safety model is established.
- Implementation Required Now: No
- Requires Sol Review: No

### PG-S0-015 — MOD directory names are interpolated into a dynamic regular expression

- Severity: P2
- Confidence: High
- Category: Configuration integrity / input handling
- Evidence:
  - `src/main/ipc.ts:238-247` derives `modName` from the Renderer-supplied path and interpolates it into a `RegExp` pattern.
  - `src/main/ipc.ts:247` constructs `new RegExp` with the template pattern `^\\s*${name}\\s*:\\s*([01])\\s*$` without escaping the name.
  - The source expression is:

    ```ts
    new RegExp(`^\\s*${name}\\s*:\\s*([01])\\s*$`, 'i')
    ```

  - `src/main/ipc.ts:248-259` uses the match to rewrite the parent directory's `mods.txt` line.
- Current Behavior: Script-MOD toggling treats the directory name as regular-expression syntax while matching `mods.txt`; names containing regex metacharacters are not handled as literal identifiers.
- Risk: `[` or `(` can make `RegExp` construction throw; `.`, `+`, `*`, or `?` can overmatch another MOD line and cause an unintended `mods.txt` rewrite. Extreme input may also increase matching cost.
- Scope: The evidence supports a configuration-integrity risk limited to this `mods.txt` matching/rewrite path. The dynamic expression alone does not establish an additional arbitrary filesystem target beyond the raw-path issues already covered by `PG-S0-001`.
- Failure Scenario: A MOD directory named `A[` causes the generated expression to fail during toggle, while a name such as `A.*` may match and rewrite a different line whose name fits that pattern.
- Recommendation: Match names as literal data or escape the generated pattern, then add generated-name fixtures for regex metacharacters and preserve a typed failure result when the configuration cannot be updated.
- Implementation Required Now: No
- Requires Sol Review: No

## 18. Reuse / Refactor / Replace Classification

| Component | Classification | Audit basis |
| --- | --- | --- |
| `src/main/index.ts` | REFACTOR | Electron bootstrap and window lifecycle are reusable; security options, navigation, and external URL handling need a hardened boundary. |
| `src/main/ipc.ts` | ISOLATE | Basic feature routing is reusable as orchestration, but direct path-taking mutators must be isolated behind ownership and transaction services before reuse. |
| `src/main/pakReader.ts` | REPLACE | Fixed-layout heuristic parsing, unbounded allocation, regex extraction, and empty-on-failure semantics are unsafe as a long-term parser contract. |
| `src/main/store.ts` | REFACTOR | A Main-owned store adapter can be retained, but it needs typed schema, migration, recovery, and no `@ts-nocheck`. |
| `src/main/updateMonitor.ts` | ISOLATE | Useful non-core monitoring feature, but endpoint data, timeout, size, URL, and cache semantics require an independently validated adapter. |
| `src/preload/index.ts` | REFACTOR | The method-level `window.api` shape is useful, but the same preload also publishes the broader `window.electron` `electronAPI` with generic IPC, `webFrame`, `webUtils`, and process properties; raw paths, `any`, fallback exposure, and duplicated declarations need replacement with shared contracts. |
| Renderer store (`useStore.ts`) | REFACTOR | Zustand UI state and language state are reusable; privileged paths, discovered MOD records, and persistence authority need separation. |
| MOD list UI (`ModList.tsx`) | REFACTOR | Existing interaction shell is reusable; conflict contract, status certainty, error states, hard-coded strings, and mutation confirmations need repair. |
| Log UI (`Logs.tsx`) | REFACTOR | Read-only display and basic pattern grouping are reusable; polling, raw log exposure, diagnostics, and error states need bounded behavior. |
| Translation system (`translations.ts`) | REUSE | Two-language structure and `Language` union are a useful foundation; component-local strings remain to be audited later. |
| Build configuration (`package.json` + `electron-builder.yml`) | REPLACE | Conflicting identities and template publish/product values mean the release configuration is not a trustworthy source of truth. |
| Package scripts | REFACTOR | Existing typecheck/build commands are useful; `version-sync` side effects and missing test/reproducibility contract need correction in a later stage. |
| Tests / CI | UNKNOWN | No implementation exists to evaluate; the next test-foundation audit must establish the replacement surface. |
| Documentation | REFACTOR | Localized README content exists, but root README/template metadata and documented safety behavior do not match a Stage 0 safety model. |

## 19. Unknowns and Unverified Items

- Palworld 1.0 official contracts, Workshop layout, server deployment semantics, and current PAK/IoStore format were not researched or asserted in this Stage.
- No real Palworld client/server installation or save directory was opened.
- No `.pak` file was opened for real-data inspection; parser conclusions are source-level only.
- No exploit, malicious IPC caller, malformed PAK, symlink, junction, read-only directory, running-game scenario, or partial-rename injection was executed.
- The report does not prove that a particular base PAK will be encountered; it proves that the source has no ownership exclusion if one is encountered by the scan or supplied through IPC.
- Electron default values for unspecified `nodeIntegration`, `contextIsolation`, and `webSecurity` were not used as a substitute for explicit source configuration.
- Actual electron-builder precedence between `package.json` and `electron-builder.yml` was not established by `build:win`.
- `npm run build:win` and installer execution were not run.
- Endpoint correctness, response contracts, redirects, and update URLs were not externally verified.
- There is no evidence in this repository of external wrappers or deployment policies that might narrow the Renderer-to-Main path authority.

## 20. Recommended Next Audits

1. **Filesystem ownership, IPC, and transaction safety audit** — define approved roots and installation identities, prove canonical containment/reparse handling, map game-owned versus MOD-owned files, inspect running-process gates, and build synthetic temporary-directory tests for dry-run, backup, atomic replacement, quarantine, partial failure, and rollback.
2. **PAK/IoStore parser capability audit** — use only generated/redistributable fixtures to verify footer bounds, versions, signed/unsigned numeric handling, encrypted/unsupported states, `.utoc`/`.ucas`, compressed indexes, memory limits, cancellation, cache invalidation, and explicit `unsupported` versus empty results.
3. **Electron, network, release, and verification-foundation audit** — establish explicit BrowserWindow security options and sender validation, bound and validate update responses, reconcile builder/package identities and updater metadata, then add the minimum CI/test commands needed to enforce the first two audits.
