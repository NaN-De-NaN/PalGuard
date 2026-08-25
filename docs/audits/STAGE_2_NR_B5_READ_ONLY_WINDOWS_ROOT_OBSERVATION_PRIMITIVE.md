# Stage 2-NR-B5 — read-only Windows root observation primitive

Status: `PASS_WINDOWS_SYNTHETIC`. The read-only primitive, Main adapter, B4 compatibility,
and Stage-owned synthetic fixture path are implemented and verified. This decision does
not authorize production discovery, deployment, or any later Stage.

## Boundary

`b1_helper.exe` accepts one additional finite operation, `observe-windows-root`. It
does not accept a caller path. The fixture locator is derived only from the
expected helper layout and is fixed to
`tmp/b5-native-observer-fixture/approved-root`.

The B5 dispatch calls the existing B5A `ObserveHostTuple` exactly once, then
requires the approved tuple `10.0 / 26200 / workstation / amd64`. The traversal
module contains no alternate OS or architecture source.

## Primitive evidence

- DOS volume root is bootstrapped with `CreateFileW` and no-follow flags.
- Every fixture descendant is opened from the retained parent using the existing
  `OpenChildRelative` (`NtCreateFile`, `FILE_OPEN_REPARSE_POINT`,
  `OBJ_DONT_REPARSE` candidate); no full-path reopen exists.
- Each retained handle is checked non-inheritable and queried with
  `FILE_ATTRIBUTE_TAG_INFO`, `FILE_ID_INFO` twice, and `FileCaseSensitiveInfo`.
- NTFS and fixed-volume evidence is required.
- `GetFinalPathNameByHandleW` is bounded and accepted only after explicit
  `\\?\` DOS-drive correlation with `CompareStringOrdinal`; it never grants
  authority.
- Initial and confirmation passes independently reopen and traverse the complete
  chain, required markers, and contradiction probes. Root, ancestor, marker,
  object-kind, attributes, reparse, final-name, and volume drift reject the
  response. Case state is queried independently on every retained directory in
  both passes.

## B4 boundary

Native output is bounded observation evidence only. It contains no issuer
context, approved root identifier, Steam provenance, ownership, or mutation
authority. `src/main/nativeRootObservation.ts` validates the B5 response host
tuple using the existing B5A normalizer, accepts only the exact tuple above, and creates a
Main-owned synthetic context/candidate. Existing B4 issuance therefore remains
the sole authority boundary and its ceiling remains E1.

### FIX1 — Main failure-classification boundary

`src/main/nativeRootObservation.ts` accepts the bounded native error envelope only
when its six top-level fields, nested code-only object, protocol version, request
correlation, operation, status, and completion state match exactly. All 25 error
codes permitted by the `observe-windows-root` response schema remain `ok: false`
with their native semantic code unchanged. Unknown codes, mixed success/error
records, duplicate or extra keys, noncanonical framing, oversize input, and invalid
UTF-8 fail closed before any evidence, issuer context, or authority is created.

## Validation evidence

- B1 Release|x64 rebuild: `/W4 /WX /SDL /MT /std:c++20`, 0 warnings, 0 errors.
- `node --test tests/b5-native-observer.test.mjs` on the Windows host: 2
  passed. The matrix covered positive, missing marker, wrong kind, contradiction
  present, contradiction query failure, fixture-local junction rejection when
  available, restored positive, identity retention, exact inventory, non-reparse
  types, containment, bottom-up cleanup, empty-container removal, and leftover
  inventory assertion. Its positive response was passed
  through the Main adapter and existing B4 issuer, proving E1 with
  `steamProvenance=UNKNOWN` and `ownership=UNKNOWN`.
- `node --test tests/b5-root-observation.test.ts` on the Windows host: 5 passed
  (the four original B5 tests plus the FIX1 matrix). Coverage includes B4
  compatibility and E1/UNKNOWN/UNKNOWN authority output,
  exact tuple gating, malformed/duplicate/extra/oversize/error-partial response
  rejection, root/ancestor/marker/object/reparse/final-name/snapshot drift, all 25
  legitimate native error codes, unknown codes, wrong correlation, mixed records,
  noncanonical framing, and invalid UTF-8.
- `node --test tests/b1-native-helper.test.mjs`: 8 passed; B5A native and Main
  regressions: 6 passed total; B4 regression: 7 passed.
- Removing `Pal\Content\Paks` returned `REQUIRED_OBJECT_MISSING`.
- Contract/domain tests: 54 passed. Static Containment tests: 15 passed.
- Full TypeScript typecheck passed. Both B1 schemas parsed as JSON. Targeted ESLint
  passed with 0 errors and 0 warnings. Node syntax and `git diff --check` passed.
- The fixture-leftover inventory was empty after fresh fixture execution.
- No real Steam, Palworld, save, or user-data path was accessed.

## Independent review

The required GPT-5.6 Luna/xhigh read-only review returned `PASS` with
`BLOCKER 0 / HIGH 0 / MEDIUM 0`. Three initial failure-classification observations
were corrected and re-reviewed: native volume-query failure, native identity-query
failure, and contradiction-query failure now remain distinct from unsupported or
drift classifications.

Two LOW validation limits remain explicit:

- The fixture test does not inject native volume-query or identity-query API failure.
- RAII handle cleanup does not surface a destructor-time `CloseHandle` failure.

Neither limit authorizes production use or raises the evidence ceiling above E1.

The FIX1 GPT-5.6 Luna/xhigh read-only review returned `PASS` with
`BLOCKER 0 / HIGH 0 / MEDIUM 0`. One LOW test-matrix limit remains: every
missing/wrong-type combination of every top-level error-envelope field is not
individually enumerated, while the shared exact-key and strict-value checks cover
those variants fail closed.
