# Stage 2-NR-B5A — Trusted Native Windows Host Tuple Source

## 1. Result boundary

```text
Result: PASS
Stage: Stage 2-NR-B5A — TRUSTED NATIVE WINDOWS HOST TUPLE SOURCE
Mode: IMPLEMENT / TEST / REVIEW / READ_ONLY_HOST_OBSERVATION
Static Containment: ACTIVE
B5: NOT EXECUTED
Support decision: NOT FINALIZED
Independent review: PASS — BLOCKER 0 / HIGH 0 / MEDIUM 0 / LOW 0
```

This Stage closes only the native Windows tuple source prerequisite. It does
not issue a B4 authority, resume Stage 2-NR-B5, or finalize a supported Windows
matrix.

## 2. Reviewed state

```text
Reviewed HEAD: 250c79b977121577e79148bf44eac24983353bee
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
Baseline working tree: DIRTY — .beads/interactions.jsonl only; preserved
```

Live code, tests, and current audit contracts were reviewed before editing.
The Beads work item is `PalGuard-glg`.

## 3. Files

```text
prototype/windows-primitive-p0/src/b1_main.cpp
prototype/windows-primitive-p0/src/b1_protocol.cpp
prototype/windows-primitive-p0/src/b1_protocol.hpp
prototype/windows-primitive-p0/schemas/b1-helper-request.schema.json
prototype/windows-primitive-p0/schemas/b1-helper-response.schema.json
src/main/nativeHostTuple.ts
tests/b1-native-helper.test.mjs
tests/b5a-host-tuple.test.ts
tests/b5a-native-helper.test.mjs
docs/audits/STAGE_2_NR_B5A_TRUSTED_NATIVE_WINDOWS_HOST_TUPLE_SOURCE.md
```

`PALGUARD_CURRENT_STATE.md` is unchanged because it is already a broader,
historically layered state record and this audit is the bounded B5A result.

## 4. Native sources

The existing Route B `b1_helper.exe` protocol v1 now accepts the fixed
`observe-host-tuple` operation in addition to the unchanged
`observe-directory` operation.

- `RtlGetVersion` fills `RTL_OSVERSIONINFOEXW`; the helper retains
  `dwMajorVersion`, `dwMinorVersion`, `dwBuildNumber`, and `wProductType`.
- `IsWow64Process2(GetCurrentProcess(), ...)` supplies `nativeMachine`.
  `processMachine` is never used as host identity.
- `VER_NT_WORKSTATION` maps to `workstation`; server and domain-controller
  product types map to `server`; other values map to `unknown`.
- `IMAGE_FILE_MACHINE_AMD64`, `ARM64`, and `I386` map to `amd64`, `arm64`, and
  `x86`; other values map to `unknown`.
- API lookup or call failure returns a distinct bounded error. No guessed or
  caller-supplied fallback exists.

Official source basis:

- <https://learn.microsoft.com/en-us/windows/win32/devnotes/rtlgetversion>
- <https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_osversioninfoexw>
- <https://learn.microsoft.com/en-us/windows/win32/api/wow64apiset/nf-wow64apiset-iswow64process2>
- <https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information>

No `GetVersion`, `GetVersionEx`, `os.release()`, registry product name, WMI,
PowerShell, environment string, Renderer field, or user-supplied product name
is an authority source.

## 5. Protocol and Main trust boundary

The protocol keeps one bounded request, one bounded response, exact fields,
protocol/version/request correlation, finite operations, and finite error
codes. Directory success/error variants retain their B1 field and error-code
sets; B5A does not loosen B1 validation.

`src/main/nativeHostTuple.ts` treats helper stdout as untrusted. It applies a
1 MiB byte limit, fatal UTF-8 decoding, canonical JSON framing, duplicate-key
rejection, exact top-level and tuple keys, integer/range checks, enum checks,
and protocol/version/operation/request/status correlation before returning a
normalized tuple. Partial, malformed, extra, wrong-type, wrong-version, and
native-error results fail closed.

## 6. Observation versus support policy

Raw observation and family classification are separate:

```text
10.0 / build >= 22000 / workstation / amd64
  -> WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE
10.0 / build < 22000 / workstation / amd64
  -> PRE_WINDOWS_11_WORKSTATION_AMD64
server
  -> UNSUPPORTED_WINDOWS_SERVER
arm64 or x86
  -> UNSUPPORTED_NATIVE_ARCHITECTURE
unknown product, machine, or version family
  -> UNKNOWN_HOST_TUPLE
```

No B5A path returns `SUPPORTED`. In particular, `build >= 22000` identifies a
Windows-11-family candidate only; it does not grant unlimited future support.
B4's existing synthetic root-authority contract is unchanged and passes its
regression suite.

## 7. One read-only host observation

The one authorized observation ran only after offline/focused validation
passed:

```json
{"majorVersion":10,"minorVersion":0,"buildNumber":26200,"productType":"workstation","nativeMachine":"amd64"}
```

```text
Observation count: 1
Classification: WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE
Product support: NOT GRANTED
```

The remaining helper negative cases were rejected by the request parser and
did not reach either native API.

## 8. Validation

```text
Release|x64 MSBuild Rebuild: PASS — 0 warnings, 0 errors
B5A pure/schema/Main/source tests: PASS — 4/4
B5A native helper/negative matrix: PASS — 2/2, 0 skipped
B1 native helper regression: PASS — 8/8, 0 skipped
B4 compatibility regression: PASS — 7/7
Shared contract regression: PASS — 54/54
Static containment regression: PASS — 15/15
TypeScript node typecheck: PASS
Targeted ESLint (changed TS): PASS — 0 errors, 0 warnings
Node syntax checks: PASS
git diff --check: PASS
```

The ordinary Codex sandbox initially returned `spawn EPERM` for Node's test
runner child processes. The same B4, contract, and containment commands were
rerun through the approved host execution path and passed as recorded above.

## 9. Safety

```text
Palworld access: NONE
Steam access: NONE
Save/user-data access: NONE
Palworld writes: NONE
Real environment writes: NONE
Filesystem mutation capability added: NONE
Other-process probing: NONE
Network: NONE
MOD enable/disable: NONE
Load-order mutation: NONE
Delete/move/rename: NONE
Static Containment: ACTIVE
```

The build and synthetic tests wrote only ignored repository-local test/build
outputs. The host observation displayed its tuple and did not publish it to a
target environment.

## 10. Independent review

```text
Result: PASS
BLOCKER: 0
HIGH: 0
MEDIUM: 0
LOW: 0
Host observation during review: NONE
```

The independent read-only review found no synthetic/caller identity support
path, manifest-sensitive version source, process/native architecture confusion,
server acceptance, API failure fallback, future-build support grant, B5 scope
expansion, rights expansion, Main-validation bypass, or B1/B4 regression.

## 11. Closure and next authority

```text
VERSION-COMPAT-01: UNBLOCKED_BY_TRUSTED_NATIVE_SOURCE
SUPPORT-MATRIX-01: SOURCE_PREREQUISITE_UNBLOCKED
B5: NOT EXECUTED / READY_FOR_SEPARATE_RESUME
Next: Stage 2-NR-B5 — separate resume from blocked Windows tuple source
```

No commit, push, PR, merge, release, dependency change, packaging, signing, or
production helper deployment was performed. Rollback is removal/reversion of
only the listed uncommitted B5A files while preserving the baseline change.
