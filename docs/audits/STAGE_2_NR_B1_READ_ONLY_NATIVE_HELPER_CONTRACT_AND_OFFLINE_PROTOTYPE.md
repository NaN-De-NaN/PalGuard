# Stage 2-NR-B1 — Read-Only Native Helper Contract and Offline Prototype

## Result

```text
Result: PASS
Stage: Stage 2-NR-B1 — READ-ONLY NATIVE HELPER CONTRACT AND OFFLINE PROTOTYPE
Mode: IMPLEMENT_AND_VALIDATE_OFFLINE
Decision: GO_ROUTE_B_HELPER_SYNTHETIC_VALIDATION
Reviewed HEAD: 1fa8a57a2fdd2350739356b61cb84992c91d56b1
Working Tree: DIRTY_BASELINE_PRESERVED
Static Containment: ACTIVE
```

This is an offline synthetic prototype. It is not Electron integration, a
production launcher, a packaged helper, or authorization for Palworld access.

## Scope and topology

The helper is one native `b1_helper.exe` process. It reads one bounded request
from stdin, performs one `observe-directory` operation against a test-only
environment bootstrap, writes one bounded response to stdout, and exits.
There is no persistent service, IPC channel, renderer bridge, arbitrary target
path in the protocol, recursion, or mutation operation.

The existing P2 parser and relative reopen implementation are reused through
the narrow `ObserveP2DirectoryBounded` entry point. The helper project compiles
only the read-only identity, root, and P2 primitive units; evidence writers and
the P0/P1/P2 observer entrypoints are not linked into the helper.

## Protocol V1

Request JSON is Draft 2020-12 with `additionalProperties: false`:

```json
{"protocolVersion":1,"requestId":"b1-test-001","operation":"observe-directory"}
```

The native parser is intentionally fixed-schema and bounded, not a general
JSON parser. It accepts only the three required fields, rejects duplicates,
unknown fields, wrong primitive types, malformed/trailing input, non-ASCII or
escaped strings, invalid IDs, unsupported protocol versions, and unsupported
operations. This keeps the parser small and fail-closed without adding a
dependency.

Success and failure are strict `oneOf` response variants. Error responses carry
`complete: false`; successful responses carry `complete: true` and only native
observation evidence. The response validator in
`tests/b1-native-helper.test.mjs` treats stdout as untrusted bytes and checks
size, JSON, strict fields, finite error codes, request ID shape/limit, version,
request/operation correlation, status shape, primitive types/ranges, entry
count, and evidence booleans before accepting a result.

Identity evidence deliberately reuses the existing P2 vocabulary: the root
contains an `identity` object with `volumeSerialNumber` as a 16-character
lowercase hexadecimal string and `fileId128` as a 32-character lowercase
hexadecimal string; entries use `candidateFileId128`. No B1-specific competing
identity field names are introduced.

Fixed server-owned limits:

```text
MAX_REQUEST_BYTES: 65536
MAX_RESPONSE_BYTES: 1048576
MAX_ENTRIES: 128
MAX_ENUMERATION_CALLS: 128
```

The test-only bootstrap is the single component
`PALGUARD_B1_SYNTHETIC_ROOT_COMPONENT` under the fixed repository fixture
parent `tmp/b1-native-helper-fixture`, derived only from the helper's expected
`tmp/windows-primitive-p0-build/b1/Release/b1_helper.exe` layout. The helper
does not create directories: tests create the parent and child, the helper
opens the fixed parent read-only/no-follow, then opens the validated child
parent-relative/no-follow. Moved/unexpected helper layouts, missing or
reparse parents, invalid components, and invalid/reparse children fail closed.
This is lab-only, not Protocol V1, not renderer-reachable, and not a
production root-authority decision. No arbitrary path can be supplied.

## Primitive reuse and evidence

`ObserveP2DirectoryBounded` uses handle-bound `GetFileInformationByHandleEx`
with the reviewed `FILE_ID_EXTD_DIRECTORY_INFO` parser, bounded buffer growth,
and direct-child enumeration only. Each entry is reopened parent-relative via
the existing P2 no-follow open path, compared by 128-bit file identity, and
closed before the retained parent handle. No absolute/path fallback is used.

The synthetic validation observed a root containing `alpha.txt` and `nested`:

```text
Root identity/classification: observed and stable
Direct-child enumeration: complete; 2 entries
Parent handle valid during reopen: true
Parent-relative reopen: 2 attempted / 2 succeeded
Identity match: 2 / 2
Child-before-parent close: true
Path fallback: 0
```

An invalid bootstrap root and malformed/oversized/unknown-field requests
produce explicit error responses. Enumeration and native failures do not become
empty successful inventories.

## Files changed for B1

```text
prototype/windows-primitive-p0/b1_helper.vcxproj
prototype/windows-primitive-p0/src/b1_main.cpp
prototype/windows-primitive-p0/src/b1_protocol.cpp
prototype/windows-primitive-p0/src/b1_protocol.hpp
prototype/windows-primitive-p0/src/p2_enumeration.cpp
prototype/windows-primitive-p0/src/p2_enumeration.hpp
prototype/windows-primitive-p0/schemas/b1-helper-request.schema.json
prototype/windows-primitive-p0/schemas/b1-helper-response.schema.json
tests/b1-native-helper.test.mjs
docs/audits/STAGE_2_NR_B1_READ_ONLY_NATIVE_HELPER_CONTRACT_AND_OFFLINE_PROTOTYPE.md
```

`PALGUARD_CURRENT_STATE.md` is intentionally not changed by the implementer;
the parent owns final Stage judgment and state integration.

## Validation

```text
Release|x64 native build: PASS; 0 warnings; 0 errors
Direct synthetic helper run: PASS; status=ok; complete=true; 2 entries
Parent outside-sandbox focused suite after final remediation: PASS 8/8; 0 skipped
In-sandbox focused suite: 4 pure/static tests pass; 4 native subprocess cases skipped by host sandbox EPERM (non-authoritative)
Native helper request/rejection matrix: PASS (PowerShell direct execution)
Native helper missing/invalid bootstrap: PASS (PowerShell direct execution)
Native helper 129-entry overflow: PASS; ENUMERATION_LIMIT_EXCEEDED; complete=false; no inventory
Bounded enumeration source seam: PASS; 128-call guard and empty-success-batch fail-closed branch asserted
git diff --check: PASS
```

The external validator consumes raw stdout bytes, performs fatal UTF-8
decoding, and compares canonical UTF-8 bytes before trusting parsed data;
invalid UTF-8 and duplicate-key cases are rejected. The authoritative parent
outside-sandbox focused suite after final remediation passed 8/8 with 0
skipped. The in-sandbox Node subprocess limitation (child process creation
returns EPERM) is host context only. Direct PowerShell runtime validation after
this remediation passed fixed-layout bootstrap success. Response construction
catches serialization exceptions and converts oversized/failed serialization to
bounded error responses.

## Containment and unverified items

```text
Palworld access: 0
Steam access: 0
C:\PalGuard-Lab access: 0
Retained Stage-CNE evidence access: 0
Target writes/deletes/moves/renames: 0
ACL/ownership/configuration changes: 0
Electron/Main/Preload/Renderer integration: 0
Production packaging/signing/integrity policy: unverified and out of scope
Production root binding and launch authority: unverified and out of scope
```

No production adoption or real-environment decision follows from this
synthetic result. The next gate is an independently approved Route B helper
integration/authority stage.
