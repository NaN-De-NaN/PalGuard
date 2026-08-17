# PalGuard OSS & Technology Integration Roadmap

**Proposed repository path:**

`docs/roadmap/PALGUARD_OSS_TECHNOLOGY_INTEGRATION_ROADMAP.md`

**Document role:**

PalGuardへ外部OSS・公式仕様・コミュニティ知見・解析技術を安全に取り込むための技術戦略と有限ロードマップ。

**Status:** Reviewed Technical Integration Baseline; OSS MVP research track closed

**Reviewed:** 2026-08-17 (Stage 2-OSS-A baseline reviewed 2026-08-14; B1 moving revisions rechecked 2026-08-15; B4 moving revisions rechecked 2026-08-17)

**Stage 2-OSS-A:** `COMPLETE`

**Stage 2-OSS-B1:** `COMPLETE`

**Stage 2-OSS-B4:** `COMPLETE / GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT`

**OSS Track Decision:** `OSS_MVP_RESEARCH_SUFFICIENT` — no further OSS upstream research is authorized before returning to the primary PalGuard roadmap. B2 remains `DEFER_REPAK`; B3 remains `POST_MVP`.

**Decision:** `GO_DETECTION_CONTRACT`

**Default containment:** Static Containment / read-only

**Important:**

この文書はdependency追加、コード流用、native実行、Palworld環境アクセス、write機能、Git確定操作を承認しない。各導入は個別Stageで承認・検証する。

---

## 1. Executive Decision

PalGuardは外部OSSを「競合製品」ではなく、次の4種類のupstream knowledgeとして利用する。

| 種別 | 利用方法 |
|---|---|
| Official specification | Palworldのsupported behaviorを決める第一級資料 |
| Reference implementation | 現実のMOD検出・配置・互換性知識を学ぶ |
| Parser / library | 自作コストが高いPAK / IoStore等のread-only解析候補 |
| Safety / UX reference | 将来のtransaction、profile、recovery、ユーザー体験の参考 |

基本方針は以下。

```text
Discover
  -> Audit
  -> Classify
  -> Feasibility
  -> Adopt or Reject
  -> Bounded Integration
  -> Validate
```

外部コードを見つけたこと自体を採用理由にしない。

### Stage 2-OSS-A reviewed result

2026-08-14の公式・canonical upstream監査とzero-blocker/zero-high独立再reviewにより、次を固定した。

| 対象 | Verified disposition |
|---|---|
| Pocketpair official | R1; `OFFICIAL_BASELINE`; `MVP_REQUIRED` as specification only |
| PalMac | R1 security concepts; `RESEARCH_ONLY`; direct dependencyはhold |
| Nexus game-palworld / Vortex | R1 clean-room detection knowledge; runtime/source adoptionはhold |
| repak | R2 feasibility candidate; `MVP_OPTIONAL`; default Oodle network/write path is a hard gate |
| retoc | R2 conditional candidate; `POST_MVP`; B3はnamed IoStore gapが示されるまでhold |
| PalSchema | R1 compatibility diagnostics only; runtime surfaceはhold/reject |
| UE4SS canonical / Palworld fork | R1 lineage/layout diagnostics only; load/execute/repair surfaceはhold/reject |

第三者dependencyは現時点で`MVP_REQUIRED`ではない。公式仕様、bounded metadata/layout evidence、provenance、explicit unknown stateでRead-only Diagnostic MVP contractを進め、deep parserは必要なdiagnosticを先に証明してから評価する。

詳細なevidence、revision、license、capability、安全性、unknownは`docs/audits/STAGE_2_OSS_A_ECOSYSTEM_REFERENCE_INTAKE_AUDIT.md`を正本とする。ただし製品scopeとStage authorityは引き続き`PALGUARD_PRODUCT_SPEC_AND_MVP_ROADMAP.md`が上位正本である。

### Stage 2-OSS-B1 reviewed result

2026-08-15のfreshness再確認とdetection-contract reviewにより、official metadata/layout、approved target/provenance、bounded structural correlation、existing Domain axes、explicit unknown stateでMVPのtechnology candidate claimを証明できると判断した。

| Stage | B1 decision | Remaining condition |
|---|---|---|
| B1 | `GO_DETECTION_CONTRACT` | independent re-review `BLOCKER 0 / HIGH 0`; bounded result ceilingを固定 |
| B2 | `DEFER_REPAK` | manual LogicMods/PAKをcandidateより強く区別するnamed MVP diagnosticが承認された場合のみ再評価 |
| B3 | `POST_MVP` | official Palworld IoStore MOD supportまたはnamed diagnostic gapが将来証明された場合のみ再評価 |
| B4 | `GO_LOADER_DIAGNOSTICS` | static lineage/layout/prerequisite/duplicate/missing/outdated-or-unverified diagnosticsのみ。load/execute/repairなし |

`PackageName`、filename、path、metadata、parser resultはいずれもownership、deletion authority、compatibility、conflict winnerを与えない。詳細は`docs/audits/STAGE_2_OSS_B1_PALWORLD_DETECTION_KNOWLEDGE_CONTRACT.md`を正本とする。

---

## 2. Relationship to Existing PalGuard Roadmap

既存の製品ロードマップを上位正本として維持する。

```text
PALGUARD_PRODUCT_SPEC_AND_MVP_ROADMAP
        │
        ├─ Native observation boundary
        ├─ Read-only scanner core
        ├─ Steam-client adapters
        ├─ Electron integration
        └─ Read-only Diagnostic MVP

PALGUARD_OSS_TECHNOLOGY_INTEGRATION_ROADMAP
        │
        ├─ upstream research
        ├─ parser feasibility
        ├─ detection knowledge
        ├─ compatibility knowledge
        └─ bounded third-party adoption
```

この文書は製品Stageを置換しない。

外部技術は既存Architectureへ適合する場合だけ採用する。

---

## 3. Permanent Integration Rules

### 3.1 PalGuard remains the authority

外部OSSは以下を決定してはならない。

- filesystem authority
- approved root
- ownership
- deletion authority
- mutation authority
- conflict winner
- support state
- write authorization

これらはPalGuard Main / Domain / approved native boundaryが保持する。

### 3.2 External tools are untrusted

外部parser、CLI、library、native binaryの結果はすべて`unknown`として受け取り、PalGuard側でruntime validationする。

### 3.3 No silent fallback

必要な安全証明が失敗した場合、

```text
native proof failure
    ↓
Node path checkへfallback
```

のような弱いfallbackは禁止する。

結果は`UNSUPPORTED` / `UNVERIFIED` / explicit failureとする。

### 3.4 Read capability ≠ write capability

readとwriteの両方を持つupstreamを採用する場合でも、MVPではread operationだけを露出する。

---

# 4. Upstream Adoption Classes

| Class | 意味 | 例 |
|---|---|---|
| **R0 — Research Only** | 比較・知識取得のみ | UX、競合製品 |
| **R1 — Clean-room Semantic Adoption** | 挙動や判定方法を参考にPalGuardで独立実装 | Vortex detection knowledge |
| **R2 — Bounded Dependency** | library/CLIを固定versionで使用 | PAK / IoStore parser候補 |
| **R3 — Vendored/Forked Component** | sourceを管理下へ取り込む | 原則例外 |
| **R4 — Reject / Hold** | 安全・license・maintenance等で不採用 | incompatible component |

R2/R3は必ずlicense、supply-chain、version pin、artifact hash、update policyを別途審査する。

---

# 5. Initial Upstream Map

## 5.1 Palworld official specification

**Role:** Primary specification

対象:

- Workshop layout
- `Info.json`
- `PackageName`
- `InstallRule`
- dependency metadata
- dedicated-server MOD model
- `PalModSettings.ini`
- `ActiveModList`
- `ManagedMods`
- `InstallManifest.json`

**Reviewed Class:** R1

**Reviewed Role / MVP Need:** `OFFICIAL_BASELINE` / `MVP_REQUIRED` as specification only

PalGuard独自推測より常に優先する。

---

## 5.2 PalMac

**Role:** Safety architecture reference

調査対象:

- hostile package handling
- archive limits
- symlink/path handling
- managed-root ownership
- manifest revalidation
- package identity
- binary validation
- game-version compatibility concepts
- privilege separation

**Reviewed Class:** R1

Direct implementation/dependency remains `HOLD`; current need is `RESEARCH_ONLY`.

特にPost-MVP transaction設計の参考にする。

現在のPalGuard containmentをPalMac方式へ置換してはならない。

---

## 5.3 Nexus Mods game-palworld / Vortex

**Role:** Real-world Palworld MOD detection knowledge

調査対象:

- Steam installation discovery
- PAK identification
- UE4SS Lua/C++ identification
- Blueprint / LogicMods identification
- PAK mount-point observation
- deployment-layout history
- unsupported MOD categories
- UE4SS compatibility changes

**Reviewed Class:** R1

直接のsource copyではなく、evidence-backed detection specificationへ変換する。

---

## 5.4 repak

**Role:** Unreal PAK read-only parser candidate

候補operation（feasibility初期allowlist）:

```text
info
list
```

MVPで禁止するoperation:

```text
pack
unpack-to-target
append
delete
rewrite
```

**Reviewed Class:** R2

**MVP Need:** `MVP_OPTIONAL`

PalGuard Worker / Utility Processでの使用可否をfeasibility Stageで判断する。

Default CLIのOodle featureは、HTTPS取得、hash確認、実行file隣接writeを行い得る。B2はno-Oodle / no-networkをhard gateとする。初期allowlistは`info/list`だけとし、`hash-list`はresource quotaを別Stage/contractで承認した場合に限る。`get`はcontained MVPで公開しない。

---

## 5.5 retoc

**Role:** Unreal IoStore read-only parser candidate

候補operation（named diagnostic gapが証明された場合のみ）:

```text
info
list
```

MVPでwrite / conversion operationを公開しない。

**Reviewed Class:** R2

**MVP Need:** `POST_MVP`; conditional feasibility only

`.utoc/.ucas`の存在だけを正常性証明とせず、pair consistencyとparser resultをEvidenceとして扱う。

`manifest`はCWDへwriteするためread-only候補ではない。extraction、pack、conversion、getはR4。retocはrepakのOodle featureを使用するため、B3にもno-Oodle / no-network gateを適用する。公式Palworld MODのIoStore supportは`UNKNOWN`のままとする。

---

## 5.6 PalSchema / UE4SS ecosystem

**Role:** Compatibility and prerequisite diagnostics

調査対象:

- installation layout
- loader prerequisites
- PalSchema package structure
- Lua/C++ MOD structure
- version compatibility
- missing loader
- duplicate loader
- outdated loader
- unsupported combination

**Reviewed Class:** R1

Runtime load/execute/repair surfaces remain `HOLD / REJECT`.

PalGuard自身がUE4SSやPalSchemaを実行・ロードする必要はない。

MVPでは検出と診断のみ。

---

# 6. Target Architecture

```text
                     PalGuard Main
                         │
                Approved Observation Context
                         │
              ┌──────────┴──────────┐
              │                     │
      Native Observation       Node Observation
         Boundary               Adapters
              │                     │
              └──────────┬──────────┘
                         │
                  Bounded Evidence
                         │
                   Worker Layer
              ┌──────────┼──────────┐
              │          │          │
          PAK Adapter IoStore   Metadata
             │        Adapter    Parser
          repak?       retoc?
              └──────────┼──────────┘
                         │
                 Validated DTO only
                         │
                  Domain/Application
                         │
        Classification / Diagnostics
                         │
                  Shared Contract
                         │
                     Renderer
```

重要:

**repak / retoc等のparserはfilesystem authorityを持たない。**

Main/native boundaryで承認された対象だけを解析する。

Worker出力はPalGuard Domainへ入る前にschema validationする。

---

# 7. Finite Roadmap

## Stage 2-OSS-A — Ecosystem Reference Intake Audit

### Objective

現在利用可能なupstreamを固定し、「使える・参考のみ・使わない」を決める。

### Scope

Pocketpair official MOD documentation / PalworldModUploader / PalMac / Nexus game-palworld / repak / retoc / PalSchema / relevant UE4SS upstream。

### Deliverables

| Deliverable | 内容 |
|---|---|
| Upstream inventory | repository、version/tag/commit、maintenance state |
| License matrix | license、利用方法、distribution implications |
| Capability matrix | PalGuardで利用価値のある機能 |
| Safety matrix | path/archive/process/write capabilities |
| Adoption class | R0〜R4 |
| Gap analysis | PalGuardに現在不足している機能 |
| Recommendation | Adopt / Study / Reject |

### Containment

Research only。

dependency追加なし。

source変更なし。

native executionなし。

Palworldアクセスなし。

### Exit

```text
GO_UPSTREAM_SHORTLIST
or
NO_ADOPTION_REQUIRED
```

### Reviewed Result

```text
Stage 2-OSS-A: COMPLETE
Decision: GO_UPSTREAM_SHORTLIST
Inspected: 2026-08-14
```

---

# Stage 2-OSS-B1 — Palworld Detection Knowledge Contract

### Objective

外部実装からコードではなく**検出知識**を抽出する。

### Output

```text
Artifact
  ↓
Observed Evidence
  ↓
Technology Candidate
  ↓
Support State
  ↓
Diagnostic
```

対象候補:

| Technology | Evidence candidate |
|---|---|
| Workshop | official layout + Info.json |
| Manual PAK | PAK header/index/mount evidence |
| LogicMods | mount/path evidence |
| UE4SS Lua | bounded package/layout evidence |
| UE4SS native | loader/package evidence |
| PalSchema | prerequisite/layout/schema evidence |
| IoStore | utoc/ucas paired evidence |

`filename`や`folder name`だけで確定しない。

### Exit

```text
GO_DETECTION_CONTRACT
```

### Reviewed Result

```text
Stage 2-OSS-B1: COMPLETE
Decision: GO_DETECTION_CONTRACT
Inspected: 2026-08-15
B2: DEFER_REPAK
B3: POST_MVP
B4: GO_LOADER_DIAGNOSTICS
```

---

# Stage 2-OSS-B2 — repak Read-only Feasibility

### Objective

PAK解析を自作する必要があるか判断する。

比較:

```text
A. repak library integration
B. bounded repak CLI process
C. PalGuard-independent parser implementation
D. PAK deep parsingをMVPから延期
```

評価項目:

- read-only enforceability
- malformed input behavior
- traversal behavior
- memory / CPU bounds
- cancellation
- timeout
- output size
- crash containment
- supported PAK versions
- license
- update strategy
- Windows packaging
- deterministic output

Synthetic fixtures only。

B1ではdeep PAK parseはMVP mandatoryではない。manual LogicModsまたはPAK formatをcandidateより強く分類するnamed diagnosticが別途承認されるまで、本Stageは`DEFER_REPAK`とする。

### Exit

```text
GO_REPAK_LIBRARY
GO_REPAK_HELPER
GO_INTERNAL_PARSER
or
DEFER_PAK_DEEP_INSPECTION
```

---

# Stage 2-OSS-B3 — retoc Read-only Feasibility

B2と同じ方法でIoStoreを評価する。

B1ではnamed IoStore diagnostic gapもofficial Palworld IoStore MOD supportも証明されなかったため、現在は`POST_MVP`とする。将来、official metadata・filename・layout evidenceだけでは証明できないapproved diagnostic gapが示された場合に限り開始候補へ戻す。

特に、

```text
.utoc
.ucas
container identity
pair consistency
parser completion
```

を分離してEvidence化する。

### Exit

```text
GO_RETOC
GO_INTERNAL_IOSTORE
or
DEFER_IOSTORE
```

---

# Stage 2-OSS-B4 — UE4SS / PalSchema Compatibility Matrix

### Objective

「存在する」だけではなく、

```text
Installed
Compatible
Outdated
Missing prerequisite
Duplicate loader
Unsupported combination
Unknown
```

を区別できるdiagnostic contractを作る。

外部loaderの実行や自動修復はしない。

B1はstatic lineage、layout、prerequisite、duplicate loader candidate、missing、outdated-or-unverified、unknown compatibilityのdiagnostic価値を確認した。`GO_LOADER_DIAGNOSTICS`はB4の自動開始、loader実行、repair、version更新を承認しない。

### Exit

```text
GO_LOADER_DIAGNOSTICS
```

### Reviewed Result

```text
Stage 2-OSS-B4: COMPLETE
Decision: GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT
Inspected: 2026-08-17
Independent review: BLOCKER 0 / HIGH 1 (repaired, documentation-accuracy only)
```

Static diagnostics decision: coarse UE4SS lineage (canonical-vs-Palworld-fork-shaped, via `MemberVariableLayout.ini` correlation), PalSchema structural/prerequisite candidates, and duplicate-loader candidate (official Workshop path + manual `Binaries\Win64` path coexistence — a maintainer-documented crash risk) are `MVP_REQUIRED` and provable from current static evidence. Exact fork build/version identification and stale-lineage detection are **not achievable** from currently available static evidence — the Palworld UE4SS fork's own upstream release tag/commit metadata was found internally self-contradictory (three different SHAs referenced by tag ref, release prose, and content) — and remain `POST_MVP`, contingent on a separately authorized future artifact-hash registry. No loader execution, repair, or version update is authorized by this result.

Full evidence, freshness record, and matrices: `docs/audits/STAGE_2_OSS_B4_UE4SS_PALSCHEMA_COMPATIBILITY_MATRIX.md`.

OSS track closure: `OSS_MVP_RESEARCH_SUFFICIENT`. B2 remains `DEFER_REPAK`; B3 remains `POST_MVP`. No new OSS research Stage is proposed.

---

# Stage 2-OSS-C — Approved Parser Adapter Integration

### Prerequisite

以下がすべて成立してから開始する。

```text
Native observation route approved
Read-only scanner core exists
Detection contract approved
Parser feasibility GO
```

### Architecture

```text
Main
 -> approved file observation
 -> Worker request
 -> parser
 -> bounded raw result
 -> runtime schema validation
 -> Domain Evidence
```

Workerへarbitrary pathを渡さない。

requestには可能な限りapproved observation identityを使用する。

### Required limits

- maximum request count
- maximum file size
- maximum entry count
- maximum output size
- timeout
- cancellation
- process kill/recovery
- malformed-output rejection
- version check
- executable/library hash
- no write command exposure

### Exit

```text
GO_SYNTHETIC_SCANNER_INTEGRATION
```

---

# Stage 2-OSS-D — Product Scanner Integration

既存Product Roadmap Phase 3へ接続する。

```text
approved root
    ↓
inventory
    ↓
Info.json / Workshop
    ↓
PAK / IoStore
    ↓
UE4SS / PalSchema
    ↓
cross-artifact correlation
    ↓
dependency diagnostics
    ↓
conflict candidates
```

ここで初めてユーザー向けinventoryの一部となる。

real Palworld validationは既存Product Roadmap Phase 5まで行わない。

---

# 8. Post-MVP External Technology Track

MVP後に再調査する対象:

| Area | 参考対象 |
|---|---|
| Profiles | r2modman / mature MOD managers |
| Safe install | PalMac / other transaction-oriented managers |
| Backup / rollback | transactional package managers |
| Ownership registry | managed-package systems |
| Recovery | package journal / last-known-good designs |
| Conflict UX | established MOD managers |

ただしwrite designは常にPalGuardの契約、

```text
Validate
 -> Plan
 -> Preview
 -> User Approval
 -> Backup
 -> Apply
 -> Verify
 -> Commit or Rollback
```

を維持する。

---

# 9. License and Supply-chain Gate

外部component採用時は最低限以下を記録する。

| Field | Requirement |
|---|---|
| Repository | canonical upstream |
| Version | exact tag / commit |
| License | verified from repository |
| Artifact | exact binary/source identity |
| Hash | release artifact hash where applicable |
| Build | reproducible or documented |
| Network | runtime network requirement |
| Write capability | complete inventory |
| Update policy | explicit |
| Rollback | previous compatible artifact |
| SBOM | production dependency inventory |

licenseが不明なartifact/code reuseはR0へholdし、verification完了まで採用しない。PalGuard distributionと整合しないlicenseはR4/HOLDとする。R1は外部code/artifactを再利用しないclean-room semantic adoptionに限る。

---

# 10. Security Gate

第三者parserへ渡すMOD、PAK、IoStore、JSON、manifest等はすべてhostile inputとして扱う。

Parser crash、panic、hang、oversized output、invalid UTF、duplicate field、unexpected file access等を正常終了へ変換してはならない。

Parser failure:

```text
PARSER_FAILED
```

Unsupported:

```text
UNSUPPORTED
```

Malformed:

```text
MALFORMED
```

Unknown:

```text
UNKNOWN
```

を区別する。

---

# 11. BFV Rule

各upstream採用候補へDeletion Testを適用する。

> このdependency / adapter / abstractionを削除してもMVP Contractを証明できるか？

YESならMVPへ入れない。

例:

```text
PAK filename observationだけでMVP成立
→ deep parser延期可能

Conflict evidenceにPAK mount情報が必要
→ parserがContract上必要
```

「便利そう」「将来使いそう」は採用理由にしない。

---

# 12. Current Insertion Point

現在のNative Helper系Stageとこのロードマップは別trackとして扱う。

`Stage 2-OSS-A`はread-only researchのみなので、Native Helperの安全境界・実装・authorizationを変更せず実施可能。

ただしその結果を理由に、

- production helper採用
- dependency追加
- scanner実装
- Palworldアクセス
- write authorization

へ自動的に進めてはならない。

---

# 13. Recommended Sequence

```text
CURRENT NATIVE WORK
        │
        ├──────── Stage 2-OSS-A
        │              ↓
        │         upstream shortlist
        │              ↓
        │         Stage 2-OSS-B1
        │
Native Route decision/contract only
(production integration NOT GRANTED)
        │
Scanner Core
        │
        ├─ Stage 2-OSS-B2  PAK
        ├─ Stage 2-OSS-B3  IoStore
        └─ Stage 2-OSS-B4  Loader diagnostics
                    ↓
             Stage 2-OSS-C
                    ↓
       Steam-client Observation Adapters
                    ↓
             Stage 2-OSS-D
                    ↓
         Read-only Diagnostic MVP
```

---

# 14. Definition of Success

このロードマップの成功は、

> PalGuardが外部OSSの成熟した技術を利用しながら、外部OSSへPalGuardのsecurity authorityを渡さないこと。

MVPでは、

**「他のMOD Managerより多く変更できる」ことではなく、

「他のMOD Managerや公式Workshopを含めて、実際の状態をより安全に説明できる」こと**

を目標とする。

---

# 15. Current Stage Disposition

Stage 2-OSS-A、B1、B4は完了した。B2/B3は自動承認されず、個別Contractが必要。B4完了によりOSS研究trackは`OSS_MVP_RESEARCH_SUFFICIENT`でclosedし、新規OSS Stageは提案しない。

| Stage | Canonical disposition | Future eligibility / Gate |
|---|---|---|
| Stage 2-OSS-B1 | `COMPLETE / GO_DETECTION_CONTRACT` | independent re-review `BLOCKER 0 / HIGH 0`; official-first、source/target scope、no target execution |
| Stage 2-OSS-B2 | `DEFER_REPAK / NOT_AUTHORIZED` | named manual PAK/LogicMods diagnosticが承認された場合のみfeasibility再審査。synthetic、no-Oodle/no-network、pinned hash、`info/list`、Worker limits |
| Stage 2-OSS-B3 | `POST_MVP / NOT_AUTHORIZED` | official Palworld IoStore MOD supportまたはnamed gapの新evidenceが出た場合のみ再審査。no extraction/manifest/write/convert/get |
| Stage 2-OSS-B4 | `COMPLETE / GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT / NOT_AUTHORIZED FOR IMPLEMENTATION` | independent review `BLOCKER 0 / HIGH 1` (repaired); static lineage/prerequisite/duplicate candidateのみproven。exact fork build/version identificationとstale-lineage detectionはhash registry Stageが別途承認されるまで`POST_MVP`。Domain gap closure後、no load/repair |

Real Palworld Access: `NONE`

Repository Runtime Changes: `NONE`

Dependency Changes: `NONE`

Git Commit/Push: `NOT AUTHORIZED`

Static Containment: `ACTIVE`
