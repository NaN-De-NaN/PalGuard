# Stage 2-NR-B2 — Route B Production Boundary Contract

## 1. Result

```text
Result: PASS
Stage: Stage 2-NR-B2 — ROUTE B PRODUCTION BOUNDARY CONTRACT
Decision: GO_TO_ROOT_POLICY_AUTHORITY_GATE
Production Integration: NOT GRANTED
Real Palworld Access: NONE
Static Containment: ACTIVE
Independent Review: PASS / BLOCKER 0 / HIGH 0 / MEDIUM 0 / LOW 0
```

This Stage defines the minimum contract that must be implemented and proved
before Electron Main may launch the Route B helper. It does not implement that
launcher, change the B1 helper, package a binary, or authorize a production or
real-environment launch.

## 2. Mode

```text
Mode: AUDIT / DESIGN / DOC_ONLY / OFFLINE_ONLY
Execution Topology: HYBRID_MULTI_AGENT
Parent: scope, acceptance, safety, BFV, decisions, integration, and all writes
Child 1: read-only repository / contract / code evidence audit
Child 2: read-only independent adversarial security review
```

## 3. Reviewed HEAD / working tree

```text
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
Reviewed HEAD: e44d725ca345d99f58bb8b7e90e132e79fa6eb60
Expected HEAD Match: YES
Starting Working Tree: CLEAN
```

The preflight used `git status --short --branch`, `git rev-parse HEAD`, and
`git log -8 --oneline --decorate`. The retired Stage-T branch and commit were
not read, merged, copied, cherry-picked, or reintroduced.

## 4. Requested Outcome

Define the smallest production boundary that lets Main launch and consume the
existing read-only Route B helper without delegating caller-selected executable
authority, caller-selected filesystem authority, write/mutation authority,
Renderer process authority, or an unbounded native-process surface.

The boundary is a capability chain, not a path chain:

```text
Main-approved target context
  -> Main-retained read-only root HANDLE
  -> one explicitly inherited read-only duplicate
  -> one exact packaged helper process
  -> one bounded request / response / exit
  -> Main validation against the retained launch context
```

Paths remain locators used by Main during approval. They are never helper
request authority and never become Renderer authority.

## 5. Acceptance

Stage 2-NR-B2 passes because the contract below:

- reuses B1 evidence without repeating the synthetic experiment;
- decides helper location, provenance, root transfer, process creation,
  transport, lifecycle, and Main validation authority;
- keeps Protocol V1 path-free and fixed to `observe-directory`;
- rejects shell, PATH, current-directory, environment, caller-executable, and
  caller-argument resolution;
- treats stdout and every native result as untrusted;
- gives Renderer and Preload no helper handle, path, channel, or process API;
- introduces no mutation operation, destination, output path, or write handle;
- keeps every production control unimplemented and therefore not yet granted;
- distinguishes integration prerequisites, MVP release controls, optional
  controls, and post-MVP hardening; and
- names one narrow next Gate.

## 6. Scope / Non-Scope

### Scope

- reconcile the committed B1 protocol, helper, primitive reuse, schemas, tests,
  current state, Route B decision, and product architecture;
- define minimum binary, root, process, transport, lifecycle, validation, and
  failure contracts; and
- define the prerequisites and next offline Gate.

### Non-Scope

- source, test, schema, state, roadmap, Electron, Preload, or Renderer changes;
- Palworld, Steam, save, user-data, retained-evidence, or real-root access;
- helper execution or real native production validation;
- packaging, signing, release, update, backup, rollback, or mutation;
- B2 repak, B3 IoStore, OSS research, dependencies, generic managers,
  registries, frameworks, or plugin systems; and
- commit, push, PR, merge, or retired Stage-T reuse.

## 7. Static Containment

Static Containment remains active. This document is a deny-by-default contract,
not launch authorization. Until every MVP-required control that applies to a
given Gate is implemented and proved, Main must expose Route B production
observation as unavailable and must not silently fall back to Node-only
observation.

The boundary authorizes observation facts only. It does not authorize Palworld
access in this Stage and never authorizes target or user-data mutation.

## 8. BFV result

```text
Contract: Requested Outcome + Acceptance Criteria + PalGuard Safety Invariants
Necessary Artifact: this single audit/contract
Deletion-Test Fixed Point: REACHED
```

The single document is necessary because the repository explicitly leaves
production helper location, integrity, launch/root authority, containment,
timeout, and Main integration unverified. Deleting it would leave the requested
production boundary undecided.

The Deletion Test removed these unnecessary Claims from current work:

- a hash registry or multi-binary catalog;
- a generic `NativeHelperManager`, `ProcessManager`, registry, package manager,
  plugin framework, or transaction framework;
- a persistent helper, pool, daemon, bidirectional session, progress protocol,
  or generic command vocabulary;
- cryptographic request signing over private anonymous pipes;
- signing, packaging, update, or rollback implementation in B2; and
- Electron, Preload, Renderer, Domain, or source/test implementation.

The retained requirements each close a named authority or failure boundary.
Removing any one would leave executable substitution, arbitrary root selection,
ambient handle inheritance, unbounded output/lifetime, confused stdout, stale
correlation, Renderer reachability, or mutation widening unaddressed.

## 9. B1 proven boundary

B1 proves only the following offline/synthetic facts:

- one helper process reads one request from stdin, emits one response to stdout,
  and exits;
- Protocol V1 contains exactly `protocolVersion`, `requestId`, and
  `operation`, with `operation = observe-directory` and no target path;
- request, response, entry, and enumeration-call limits are respectively
  65,536 bytes, 1,048,576 bytes, 128 entries, and 128 calls;
- the fixed parser rejects unknown/duplicate fields, malformed/trailing input,
  invalid scalar types, unsupported versions/operations, and invalid IDs;
- success and error variants are strict, and partial/incomplete enumeration
  does not become empty success;
- the test-only root bootstrap rejects invalid/reparse ancestors and opens a
  single validated component parent-relative and no-follow;
- enumeration is handle-bound, direct-child only, bounded, and uses
  parent-relative no-follow reopen with identity comparison and no path
  fallback; and
- the external validator treats stdout as raw untrusted bytes and applies the
  size limit, fatal UTF-8, canonical JSON-byte, exact-shape, value, and request
  correlation checks.

Evidence is in the B1 audit, `b1_protocol.*`, `b1_main.cpp`,
`p2_enumeration.*`, both B1 schemas, and `tests/b1-native-helper.test.mjs`.
The helper project links the B1 protocol and read-only P0/P2 primitive units;
it does not link the evidence writers or observer entrypoint.

## 10. B1 unproven production claims

B1 does not prove or authorize:

- a canonical packaged executable, source-to-binary provenance, hash,
  signature, verified-to-executed identity, or replacement resistance;
- production root selection, allowed-root membership, root-handle transfer,
  target identity correlation, or namespace/identity drift handling;
- Main process creation, a restricted execution token, explicit handle
  inheritance, job containment, child-process denial, or lifecycle ownership;
- timeout, forced termination, bounded stderr, pipe failure, crash, or
  response/exit agreement;
- Electron Main validation, Preload/Renderer isolation, packaging, or updates;
  or
- any Palworld, Steam, user-data, or real-environment behavior.

The B1 synthetic environment variable and repository-layout-derived fixture
parent are test bootstrap only. They are expressly rejected as production root
authority.

## 11. Helper binary authority

### Decision

1. Main resolves exactly one application-owned helper location from immutable
   packaged application metadata. The location is beneath the package's
   dedicated native-resource directory and outside user-selectable roots,
   writable configuration, cache, temporary, report, and target directories.
2. The launch uses the canonical absolute executable path as
   `lpApplicationName`. Caller-supplied executable paths and names are
   prohibited. `PATH`, App Paths, current-directory, environment, registry,
   association, shell, and extension search are prohibited.
3. Main opens the executable no-follow, validates that it is a regular file,
   validates every package-path ancestor as non-reparse, records file and
   volume identity, and calculates SHA-256 through the retained file handle.
4. The digest must equal the one expected digest shipped in the same immutable
   PalGuard release metadata. This is a single-artifact pin, not a registry.
   Missing, malformed, duplicate, or mismatched metadata fails closed.
5. Main retains the verified file handle across process creation and performs
   post-create path, file-identity, and digest correlation before the child is
   resumed. The next implementation Gate must prove that the verified artifact
   is the executed image or prove replacement resistance for the supported
   package tuple. Path equality alone is insufficient.
6. Any inability to establish location, non-reparse ancestry, identity,
   digest, package ownership, or verified-to-executed binding means **do not
   launch** and report Route B unavailable.

### Hash and signing classification

```text
SHA-256 single-artifact pinning: MVP_REQUIRED
Hash registry: REJECTED
Authenticode signing/timestamping: MVP_RELEASE_REQUIRED / LATER_MVP_PACKAGING_GATE
Unsigned offline B3 fixture artifact: ALLOWED_ONLY_IN_SEPARATE_OFFLINE_GATE
Windows signing as post-MVP hardening: REJECTED
```

Code signing is not required to write or test the next offline root-capability
prototype, and B2 performs no signing. It is nevertheless required before a
packaged MVP may enable production helper launch. The later packaging Gate must
define allowed signer identity, timestamp/chain/revocation policy, negative
cases, and signature/digest/version correlation. A valid signature by an
unexpected signer or a valid signature on the wrong digest is insufficient.

## 12. Root authority

### Decision

Protocol V1 remains path-free. Main exclusively owns target/root selection and
approval. Neither Renderer, Preload, request JSON, environment, current
directory, helper stdout, nor helper arguments may supply a root path.

### Precise production blocker: approved-root policy

The committed repository does not yet contain a `ValidatedObservationRoot`,
opaque root-authority issuer, production root validator, or an approved exact
set of Steam-client root markers. The official detection contract establishes
the Windows 11 x64 / Steam-client target and bounded Palworld package layouts,
but it does not prove that any particular user-selected directory is the
Palworld installation root. Generic path, NTFS, identity, and reparse checks
cannot fill that semantic gap.

Therefore B2 establishes this single precise blocker:

```text
PRODUCTION_ROOT_POLICY: BLOCKED_UNTIL_SEPARATE_ROOT_AUTHORITY_GATE
ARBITRARY_USER_SELECTED_DIRECTORY: NEVER_APPROVED_BY_GENERIC_FS_CHECKS
HELPER PRODUCTION LAUNCH: PROHIBITED_WHILE_BLOCKER_EXISTS
```

Main may consume only a Main-internal opaque `ValidatedObservationRoot` issued
by that future Gate. The object must bind an explicit `steam-client` target, a
versioned exact marker policy, a random non-path root ID, the retained native
handle, canonical locator kept inside Main, volume and `FILE_ID_128`, filesystem
and drive class, reparse evidence, and validation time/state. Renderer cannot
construct, serialize, redeem, or renew it. B2 does not invent marker names from
historical UI paths or community layout inference.

The root-authority Gate must define the exact required/optional/contradictory
Steam-client markers and their identity correlation, and must reject at least
an ordinary outside directory, a marker-mismatch directory, a dedicated-server
layout, an unsupported target/layout, and a replaced/reparse root. Until that
Gate passes, the steps below are conditional production requirements rather
than authority to open any real root.

Main establishes authority as follows:

1. Treat a user-selected path only as an untrusted candidate locator.
2. Resolve and validate the candidate component-by-component with no-follow
   opens. Reject traversal, alternate data streams, empty/dot components,
   relative or ambiguous forms, symlinks, junctions, mount redirection, other
   reparse points, network/removable/substituted drives, non-NTFS filesystems,
   unexpected target layout, and paths outside the one approved target root.
3. Open the approved root once with only the rights needed by B1 observation:
   directory listing, attribute query, and synchronization. The root handle
   must contain no create, write, append, delete, ownership, ACL, or other
   mutation access.
4. Record the canonical namespace locator, volume identity, `FILE_ID_128`,
   filesystem, drive class, reparse state, and target-context identity. Query
   identity twice and require stability.
5. Retain this Main-owned handle until final validation is complete. Create one
   inheritable duplicate with the same or narrower read-only access and place
   only that duplicate in `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` for the child.
6. Communicate only the inherited numeric handle value through the fixed
   launcher token `--root-handle=<unsigned-decimal>`. This token is generated
   from the handle by Main and is not a path, is not Renderer-controlled, and
   is not part of Protocol V1.
7. The helper must reject missing, duplicate, malformed, non-inherited, wrong
   type, reparse, unstable, or over-privileged root handles. It must use this
   handle for observation and parent-relative child opens; absolute/path
   fallback remains prohibited.
8. The helper returns root volume and file identity. Main requires exact
   equality with its retained authority object before any result can reach
   Domain/Application.
9. After process exit and before trust, Main re-queries the retained handle,
   revalidates the canonical namespace locator and allowed-root membership,
   reopens the locator no-follow, and compares identity. Any identity change,
   namespace change, reparse/volume change, missing path, reopen mismatch, or
   inability to complete a check makes the inventory incomplete and untrusted.

The retained handle, not the string locator, binds observation to the opened
object. Bookend namespace checks detect policy/target drift; they do not turn a
path into authority. If the implementation cannot preserve and prove that
binding under replacement/rename tests, production integration remains
blocked.

### MVP versus later hardening

The read-only inherited handle, explicit handle list, identity correlation, and
bookend drift checks are MVP-required. AppContainer/LPAC or Bound File System
isolation is post-MVP hardening unless a later implementation review proves
that the restricted-token contract below cannot prevent target mutation.
AppContainer must not be introduced by silently adding ACL grants to Palworld
or user data.

## 13. Process launch authority

The helper must never become an arbitrary command runner.

| Property | Required production invariant |
| --- | --- |
| API | Direct Unicode Win32 process creation; no `ShellExecute`, shell, `cmd`, PowerShell, script host, association, or package-manager launcher |
| Executable | Exact verified canonical absolute path in `lpApplicationName`; never inferred from argv |
| Arguments | Exactly quoted argv0 plus one Main-generated `--root-handle=<unsigned-decimal>` token; no other argument, path, command, option, or user text |
| Flags | Extended startup info, suspended creation, no visible window, Unicode environment; setup must complete before resume |
| Working directory | Fixed validated non-writable package helper directory; never inherited and never target/user/temp/cache/current directory |
| Environment | New minimal allowlisted environment block; no inherited `PATH`, root, executable, command, B1 synthetic bootstrap, preload/injection, or caller override variables |
| Token | Non-elevated restricted primary token; all unnecessary privileges removed, write restriction and integrity policy proved on the supported tuple; no UAC/elevation path |
| Standard handles | Three dedicated anonymous-pipe ends only; `STARTF_USESTDHANDLES`; parent ends are non-inheritable |
| Other inherited handles | One read-only root duplicate only; explicit handle list; job, process, thread, application, renderer, file, registry, socket, and unrelated pipe handles excluded |
| Job/process policy | Create suspended, assign to a private unnamed job before resume, `KILL_ON_JOB_CLOSE`, `ACTIVE_PROCESS_LIMIT = 1`, no breakaway; child-process creation policy set to restricted |
| Lifecycle owner | Main alone owns the process, thread, job, root, and pipe handles and closes each deterministically |

Normal same-user process creation is crash isolation, not a security sandbox and
is therefore rejected as the production default. The next implementation Gate
must prove that the chosen restricted token allows the required read-only
handle-relative operations while denying target writes and privilege/elevation
paths. If it cannot, the Gate fails and must replan process isolation rather
than weakening the requirement or granting target ACLs.

Microsoft documents that an inherited handle refers to the same object with
the same access rights, and that an explicit child handle list can constrain
inheritance. Microsoft also documents restricted tokens, child-process
restriction, and job active-process/kill-on-close limits:

- [Process and handle inheritance](https://learn.microsoft.com/en-us/windows/win32/procthread/inheritance)
- [Restricted tokens](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens)
- [UpdateProcThreadAttribute child-process policy](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)
- [Job objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)

If any required token, attribute list, child policy, job limit, handle list,
identity check, or suspended-start transition cannot be established, Main must
close every capability and report launch failure. Before job membership is
confirmed, Main must terminate the still-suspended child through its owned
process handle, wait for confirmed exit, and retain the process/thread and
inherited-capability handles until confirmation. After job membership is
confirmed, job termination is authoritative. It must never resume into a
weaker boundary or assume a failed job assignment can clean up the child.

## 14. stdin/stdout transport contract

The production transport remains:

```text
one fresh process
  -> one Main-generated bounded stdin request
  -> Main closes stdin
  -> one bounded stdout response
  -> process exit
```

Required semantics:

- Main generates a fresh unpredictable `requestId` for each launch. Renderer
  cannot choose it. There is exactly one in-memory outstanding request for the
  process, and it is retired on every terminal outcome.
- Main resumes the fully contained helper before any potentially blocking
  stdin write. It then serializes exactly one canonical UTF-8 Protocol V1
  request no larger than 65,536 bytes, writes all bytes through a bounded
  asynchronous/overlapped writer governed by the same wall-clock deadline, and
  closes its stdin write end. No request byte is written while the child is
  suspended. Partial write, blocked writer, broken pipe, close failure, or
  writer state that cannot be joined/cancelled is terminal failure.
- Main drains stdout and stderr concurrently from launch until EOF/process
  termination so neither pipe can deadlock the child.
- stdout has a hard 1,048,576-byte cap. Receipt of byte 1,048,577 triggers
  immediate rejection and process-tree termination. Bytes are never truncated
  into an apparently valid response.
- stderr has a hard 65,536-byte cap and is never protocol. A production-usable
  success or helper-reported error requires empty stderr. Any stderr byte is a
  bounded infrastructure diagnostic and causes fail-closed rejection; it is
  not forwarded raw to Renderer.
- stdout must contain exactly one canonical JSON value: no BOM, prefix, log,
  newline, whitespace variation, second value, suffix, or trailing byte.
- Fatal UTF-8 decoding is mandatory. JSON parse errors, duplicate keys, and
  non-canonical framing are rejected. The B1 canonical byte round-trip pattern
  is retained unless replaced by an equally strict duplicate-aware parser.
- Parsing and trust occur only after stdout EOF and verified process exit.
  Premature EOF, zero bytes, partial JSON, output after the cap, or inability to
  establish EOF is failure.
- Protocol Version 1 and `observe-directory` are the only accepted version and
  operation. No negotiation, downgrade, fallback, or unknown extension exists.

### Exit/result agreement

B1 currently returns exit code `0` after emitting both success and structured
error responses. Production V1 therefore defines exit `0` as **transport
completed**, not observation success:

| Exit | Response | Main decision |
| --- | --- | --- |
| `0` | strict `status=ok`, `complete=true`, fully correlated | eligible for remaining Main validation |
| `0` | strict `status=error`, `complete=false`, known error code, no inventory | bounded observation failure; no Domain inventory |
| `0` | malformed, partial, uncorrelated, or contradictory | integration failure |
| non-zero | any stdout, including apparently valid JSON | process failure; discard stdout |
| unknown/not observed | any stdout | process failure; discard stdout |

An error response is not a successful inventory. A success response and
non-zero/unknown exit never override each other.

## 15. timeout/lifecycle contract

```text
MAX_WALL_CLOCK_MS: 10000 from first resume to observed process exit
FORCED_TERMINATION_CONFIRM_MS: 2000
MAX_CONCURRENT_HELPERS_PER_SCAN: 1
```

- Main starts the deadline immediately before it resumes the fully contained
  child. Resume, request write/close, response drain, and exit confirmation all
  share this one deadline; there is no pre-timeout blocking write.
- On timeout, output-cap breach, shutdown, protocol violation, unexpected child
  attempt, or lifecycle uncertainty, Main invalidates the request first, closes
  stdin, terminates by closing/terminating the private job, and waits at most
  2,000 ms for confirmed process-tree exit.
- `taskkill`, shell commands, PID-name matching, detached cleanup, and blind
  retries are prohibited.
- A killed helper's stdout is never parsed as success, even if complete JSON
  arrived before termination.
- Parent/Main shutdown closes the job and every pipe/root/process/thread handle;
  no helper may outlive Main.
- Main may not start a replacement while termination or handle closure is
  uncertain. No automatic retry occurs within the same scan request.
- If final exit or process-tree emptiness cannot be verified, Route B is marked
  unavailable for the current application lifetime. Unknown state never
  becomes empty success.

The wall-clock value is fixed, Main-owned, and not Renderer- or request-
controlled. A later bounded performance Gate may reduce it or propose a
different fixed value with evidence; silent extension and infinite wait are
prohibited.

## 16. Main validation contract

Helper stdout enters Main as `unknown` bytes. Before Domain/Application may
receive any observation, Main must validate all of the following:

1. The launch context is still active and is the sole owner of the private
   process, job, pipe, binary identity, and retained root authority.
2. stdout/stderr sizes, EOF, timeout, and exit state satisfy Sections 14–15.
3. UTF-8 and canonical single-JSON framing are exact; duplicate keys and extra
   or trailing bytes are absent.
4. The response matches exactly one strict V1 success/error schema variant with
   no unknown fields at any depth.
5. `protocolVersion`, `requestId`, and `operation` exactly equal the Main-owned
   outstanding request. A retired, duplicate, missing, unsolicited, or stale
   request ID is rejected.
6. `status` and `complete` are consistent: only `ok/true` may carry root and
   entries; only `error/false` may carry one allowlisted error and no inventory.
7. All integers, strings, arrays, names, identities, booleans, and counts meet
   the B1 schema and stricter runtime bounds. Entry names must remain single
   components with no slash, backslash, dot/dot-dot, colon/ADS, NUL, control,
   or ambiguous form.
8. The returned root volume serial and `FILE_ID_128` exactly match Main's
   retained root handle and target context. `identityStable` must be true, but
   helper assertion alone is never sufficient.
9. Root/entry object kinds, attributes, reparse tags, reopen/identity evidence,
   child-close state, and `pathFallback=false` are internally consistent. Any
   unsupported/unknown reparse or object state rejects the inventory.
10. Main's post-exit root identity, namespace, allowed-root, volume,
    filesystem, target-marker, and non-reparse checks all pass.
11. The verified executable identity, digest, launch image, process ID, and
    request context remain correlated to this one response.
12. No unexpected child, inherited handle, write capability, file output, or
    lifecycle/resource-limit breach was observed.

Only after all checks may Main map the validated value into an immutable
Application/Domain observation carrying explicit provenance and completion
state. Helper facts remain evidence, not ownership, deletion, conflict-winner,
or mutation authority.

## 17. Renderer/Preload prohibition/boundary

The only permitted architecture is:

```text
Renderer
  -> small typed operation-specific Preload API
  -> sender-validating Main handler
  -> Main-owned approved target/root context
  -> exact native helper
  -> Main validation
  -> Domain/Application
  -> bounded serializable DTO
  -> Renderer
```

Renderer and Preload must never receive or control:

- helper executable path/name, root path authority, root handle, numeric handle
  value, process ID/handle, job handle, stdin/stdout/stderr pipe, environment,
  working directory, command line, timeout, protocol version, or request ID;
- an arbitrary IPC channel, `ipcRenderer`, Electron API, Node API, filesystem
  API, process API, or raw helper stdout/stderr; or
- a way to choose operations other than a future bounded product use case
  approved by a separate Electron Stage.

B2 does not implement Electron or Preload. Any later IPC surface requires its
own sender/frame validation and schema/containment tests.

## 18. Failure matrix

| Failure | Required Main behavior |
| --- | --- |
| Helper missing, moved, reparse, wrong identity/digest/signer | Do not launch; Route B unavailable |
| Verified-to-executed identity cannot be proved | Do not resume/accept; terminate suspended job |
| Root candidate outside allowed target or unsupported | Do not create helper |
| Root traversal, reparse, junction, symlink, mount, ADS, volume/FS mismatch | Reject root; no helper |
| Root identity or namespace drift / TOCTOU mismatch | Discard response as incomplete |
| Restricted token, job, child policy, or handle allowlist cannot be applied | Do not resume; use process-handle termination before confirmed job membership, otherwise terminate the job |
| Job assignment/setup fails before membership is confirmed | Terminate through owned process handle, wait for exit, then close handles; do not rely on job cleanup |
| Request partial write / broken pipe | Invalidate request and terminate job |
| Request writer blocks or cannot be joined/cancelled | Shared deadline expires; terminate job and reject |
| Premature stdout EOF / empty / partial JSON | Reject and terminate/wait as needed |
| stdout over 1,048,576 bytes | Stop capture, terminate job, reject; never truncate |
| stderr non-empty or over 65,536 bytes | Reject; bound capture; terminate on overflow |
| Malformed UTF-8 / JSON / duplicate keys / trailing bytes | Reject entire response |
| Unknown/extra/missing field or bound violation | Reject entire response |
| request/version/operation mismatch or stale/replayed ID | Reject entire response |
| `complete=false` or known error variant | Bounded failure; no inventory |
| Success response with non-zero or unknown exit | Discard response; process failure |
| Error response with zero exit | Bounded observation failure; no inventory |
| Crash / access violation / premature non-zero exit | Discard all output; close capabilities |
| 10-second timeout / hung helper | Invalidate, terminate job, confirm exit; no retry |
| Forced termination required | Before confirmed job membership, terminate through the owned process handle; after membership, job-only termination; output cannot succeed |
| Main shutdown | Close job and capabilities; discard output |
| Unexpected child attempt/process count breach | Reject, terminate job, mark integration failure |
| Other resource-limit breach | Reject, terminate job, mark Route B unavailable for request |
| Final process-tree/exit state cannot be verified | No new helper this app lifetime; fail closed |

## 19. Mutation prohibition matrix

| Capability | Status | Enforced boundary |
| --- | --- | --- |
| Create / write / append / truncate | PROHIBITED | No operation/field/output path; root handle has no write/create rights; restricted token must prove target-write denial |
| Delete / move / rename / replace | PROHIBITED | No delete rights, destination, or mutation operation; helper project remains read-only-only |
| ACL / ownership change | PROHIBITED | No `WRITE_DAC`/`WRITE_OWNER`, privilege, field, or API authority |
| Configuration / UE4SS / `PalModSettings.ini` / `ActiveModList` edits | PROHIBITED | No write operation and no arbitrary path input |
| MOD enable/disable / load-order change | PROHIBITED | No operation, policy, or destination authority |
| Backup / rollback / journal | PROHIBITED | No transaction or output capability in Route B helper |
| Arbitrary output path / helper log file | PROHIBITED | stdout/stderr pipes only; helper performs no filesystem output |
| Arbitrary process execution | PROHIBITED | Exact binary/argv, child restriction, active-process limit 1, no shell |
| Network access | NOT AUTHORIZED / OS-LEVEL DENIAL UNVERIFIED | Exact helper source/import allowlist contains no network operation; any network API/capability is a separately reviewed widening |
| Save/user-data access | PROHIBITED | Outside allowed target and current Stage; no authority is transferred |

Protocol widening is explicit-deny. Main allowlists the exact tuple
`(protocolVersion=1, operation=observe-directory)`. A new version, operation,
field, handle class, argument, destination, or executable is rejected by old
Main and requires a separately approved Stage reviewing schemas, authority,
mutation surface, containment, tests, compatibility, and rollback/removal.
Version negotiation and silent capability discovery are prohibited.

## 20. MVP-required controls

The following are required before their indicated MVP Gate may pass:

- one canonical package-owned executable and single SHA-256 pin;
- non-reparse package path, file/volume identity, and verified-to-executed
  binding/replacement-resistance evidence;
- Authenticode signing/timestamp verification before packaged MVP production
  launch is enabled;
- Protocol V1 path-free request and exact operation/version allowlist;
- Main-owned root approval, read-only retained handle, explicit inherited
  duplicate, exact root identity correlation, and bookend drift checks;
- exact direct process creation with fixed argv/cwd/minimal environment;
- non-elevated restricted token with target-write denial proved;
- reviewed helper source/import allowlist with no network library/API, dynamic
  network loading, or network operation;
- explicit four-handle inheritance list: stdin, stdout, stderr, root;
- suspended start, private no-breakaway job, kill-on-close, active process one,
  child-process restriction, and deterministic handle closure;
- 65,536-byte request, 1,048,576-byte stdout, 65,536-byte stderr, 128-entry,
  128-enumeration-call, 10-second wall-clock, and 2-second termination-confirm
  bounds;
- strict Main validation, correlation, exit/result agreement, and fail-closed
  failure matrix; and
- no Renderer/Preload helper authority and no Node-only fallback.

## 21. MVP-optional controls

These controls may be added only if evidence shows they improve the same
boundary without widening current scope:

- stricter fixed job CPU/commit-memory limits after bounded offline measurement;
- additional process mitigations compatible with the exact helper imports;
- in-memory, redacted Main diagnostics for launch timing and failure family; and
- a shorter fixed timeout supported by synthetic performance evidence.

Optional means omission does not invalidate the minimum contract. None may add
a helper log path, persistent state, generic policy engine, Renderer control,
or silent fallback.

## 22. Post-MVP controls

- AppContainer/LPAC or supported Windows Bound File System isolation with no
  Palworld/user-data ACL mutation, after compatibility and handle-relative-open
  behavior are independently proved;
- finer CPU, memory, UI, device, registry, and network sandbox policies;
- multi-architecture helpers, additional Windows/filesystem tuples, and
  additional read-only operations, each through a separate version/operation
  authority review; and
- an update/rollback design for PalGuard-owned signed release artifacts if
  automatic native-component updates are later introduced.

These are not excuses to weaken the MVP-required restricted token, exact
binary, handle, job, or protocol boundaries. If an MVP-required control cannot
meet the contract, the result is a blocker, not automatic deferral to post-MVP.

## 23. Explicitly rejected abstractions

```text
Generic NativeHelperManager: REJECTED
Generic ProcessManager: REJECTED
Executable/hash Registry: REJECTED
Plugin or command framework: REJECTED
PackageManager: REJECTED
Persistent helper/service/pool: REJECTED
Generic transaction/backup/rollback layer: REJECTED
Arbitrary path/argument/environment map: REJECTED
Renderer-accessible helper/process bridge: REJECTED
Node-only production fallback: PROHIBITED
```

One operation, one helper, one root capability, one request, one response, and
one process lifetime are sufficient.

## 24. Implementation prerequisites

Before Main integration may be implemented, repository authority must approve
and offline evidence must prove:

1. a helper-side production bootstrap that removes the B1 synthetic
   environment/repository-layout root and accepts only the one inherited
   read-only root handle token;
2. rejection of missing/extra/over-privileged/wrong-type/reparse handles,
   absolute/path fallback, and environment/cwd root influence;
3. parent controller creation of the explicit handle list, restricted token,
   suspended job-contained child, exact binary/argv/cwd/environment, and pipes;
4. identity, allowed-root, reparse, rename/replacement/TOCTOU, child-process,
   inherited-handle, timeout, crash, pipe, stdout/stderr, and exit/result
   negative cases against synthetic disposable roots only;
5. single digest pin and verified-to-executed replacement-race proof for an
   offline packaged-style artifact; and
6. containment tests proving zero target mutation and no arbitrary path,
   process, Renderer, or output authority.

These prerequisites begin only after the exact root-policy blocker in Section
12 is closed. The root-capability controller must consume the opaque validated
context; it must not revalidate or promote a raw user path itself.

No prerequisite may access a real Palworld root or add Electron/Preload/UI.

## 25. Exact next Gate

```text
Next: Stage 2-NR-B3 — STEAM-CLIENT ROOT POLICY AND OPAQUE AUTHORITY CONTRACT
Mode: AUDIT / DESIGN / DOC_ONLY / OFFLINE_ONLY
One Problem: define the exact versioned Main-side Steam-client root marker
             policy and opaque ValidatedObservationRoot issuance contract
```

B3 must use current official/repository evidence to define required, optional,
contradictory, and unsupported root markers; the Main-only opaque object fields,
lifetime, invalidation, and non-redeemability; and synthetic outside-root,
marker-mismatch, server-layout, unsupported-target, reparse, and replacement
cases. It may create only its audit/contract unless separately authorized. It
may not implement the validator, helper bootstrap, process launcher, Electron,
Renderer/Preload, packaging/signing, real-root access, new operations, or
mutation. Offline root-handle bootstrap follows only after this blocker closes.

## 26. Unverified items

- The B2 contract is not implemented.
- No production or packaged helper exists at an approved canonical location.
- Hash, signature, verified-to-executed identity, replacement resistance,
  restricted token, root-handle inheritance, job/child policy, timeout, stderr,
  crash, and Main validation are unverified.
- The exact supported Windows 11 x64 build/package tuple for these controls is
  not approved by B2.
- The exact Steam-client root-marker policy and opaque root-authority issuer do
  not exist; this is the single production root blocker and the next Gate.
- Restricted-token compatibility with every required parent-relative read-only
  open and its denial of target mutation is unverified and is a mandatory
  implementation Gate.
- No Electron, Preload, Renderer, real Palworld, Steam, or user-data behavior
  was examined or exercised in this Stage.

## 27. Safety

```text
Save Data Touched: NO
Palworld / Steam / User Data Access: NONE
Target Mutation: NONE
Helper Launch: NONE
Real Environment Writes: NONE
Static Containment: ACTIVE
Read-only / Write-path Separation: PRESERVED
Retired Stage-T Surface Reintroduced: NO
Rollback: delete this one uncommitted document
```

All external paths, handles, JSON, process output, executable artifacts, and IPC
inputs remain untrusted until their owning boundary validates them. Unknown or
inconsistent state fails closed.

## 28. Git

```text
Expected File Change:
  docs/audits/STAGE_2_NR_B2_ROUTE_B_PRODUCTION_BOUNDARY_CONTRACT.md

Source/Test/Runtime Changes: NONE
PALGUARD_CURRENT_STATE.md Change: NONE
Roadmap Change: NONE
Commit: NONE
Push: NONE
PR: NONE
Merge: NONE
Reset/Clean/Stash/Restore: NONE
```
