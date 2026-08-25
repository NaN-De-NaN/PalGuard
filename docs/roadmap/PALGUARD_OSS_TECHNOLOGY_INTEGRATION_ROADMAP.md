# PalGuard OSS & Technology Integration Roadmap

- Repository: `NaN-De-NaN/PalGuard`
- Updated: 2026-08-25 (Asia/Tokyo)
- Status: MVP-focused
- Default containment: read-only

## 1. Decision

The OSS research track has enough information to build the MVP. Further ecosystem research is not the default next action.

Existing conclusions remain:

- Stage 2-OSS-A: upstream shortlist complete;
- Stage 2-OSS-B1: detection knowledge contract complete;
- Stage 2-OSS-B2: `DEFER_REPAK`;
- Stage 2-OSS-B3: `POST_MVP`;
- Stage 2-OSS-B4: static UE4SS/PalSchema diagnostics sufficient for MVP;
- overall: `OSS_MVP_RESEARCH_SUFFICIENT`.

## 2. MVP Rule

External technology enters the MVP only when it solves a concrete detector/diagnostic gap encountered while building or using the current-PC vertical slice.

Do not create a research Stage merely because a parser or library might be useful later.

Deletion test:

> If the dependency/parser/research lane is removed, can PalGuard still produce a useful read-only inventory on the current maintainer PC?

If yes, defer it.

## 3. Current MVP Evidence Sources

### Official Palworld specification

Use as primary specification for supported Workshop/package metadata and layouts.

### Stage 2-OSS-B1 detection knowledge

Use the established evidence ladder and technology-candidate rules.

Important permanent rule:

- filename/path/metadata/parser output may support a candidate classification;
- they do not grant ownership, deletion authority, mutation authority, compatibility certainty, or a conflict winner.

### Stage 2-OSS-B4 loader diagnostics

Use the already-approved static evidence for:

- coarse UE4SS lineage candidates;
- PalSchema structural/prerequisite candidates;
- duplicate-loader candidates where supported by the recorded layout evidence.

Exact UE4SS fork version/build identification remains post-MVP.

## 4. Deferred Parsers

### repak

Status: `DEFER_REPAK`.

Do not add repak before MVP unless a named diagnostic cannot be implemented from bounded layout/metadata evidence and that diagnostic is actually needed on the maintainer's installation.

If later adopted, expose only the minimum read-only operation and keep parser output untrusted.

### retoc

Status: `POST_MVP`.

Do not add IoStore deep parsing before a concrete approved diagnostic gap exists.

## 5. Tauri Integration Direction

External parsers/helpers never become frontend authority.

Target flow:

```text
Tauri Rust backend
-> approved bounded file/root observation
-> helper/parser if needed
-> strict bounded result validation
-> detector/domain DTO
-> WebView presentation
```

Do not expose generic filesystem, shell, parser CLI, or arbitrary-path execution APIs to the WebView.

## 6. Adoption Classes

Keep the existing concepts lightweight:

- **R0 Research Only**: knowledge/reference only;
- **R1 Semantic Adoption**: implement the needed behavior locally;
- **R2 Bounded Dependency**: use a pinned dependency/helper for one bounded purpose;
- **R3 Vendored/Forked**: exceptional, only with a concrete blocker;
- **R4 Reject/Hold**.

For the MVP, prefer R1 over adding a dependency when the needed detector is small.

## 7. License / Supply-chain Rule

If an external runtime dependency is actually added, record:

- canonical upstream;
- exact version/commit;
- license;
- runtime network behavior;
- write capabilities;
- artifact/build identity where practical.

Do not run a broad supply-chain program for components that are not being adopted.

## 8. Post-MVP

Revisit only when justified by actual use:

- deep PAK/IoStore parsing;
- richer conflict analysis;
- dedicated-server ecosystems;
- profile/transaction references;
- backup/recovery designs;
- package ownership systems.

The long-term write contract remains PalGuard-owned. External tools never decide mutation authority.
