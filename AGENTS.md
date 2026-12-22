# PalGuard Repository Guidance

This file defines repository-specific rules for `NaN-De-NaN/PalGuard`.
It supplements global agent/runtime guidance.

## 1. Mission and Priority

PalGuard is a Windows-first proprietary freeware desktop tool for safely detecting, diagnosing, and eventually managing Palworld MOD environments. Its official binaries are free to use under LICENSE; PalGuard source is not open source.

Current priority order:

1. Never damage save data or user data.
2. Prevent unintended write/delete/move/rename and path escape.
3. Finish a useful read-only MVP on the maintainer's current PC quickly.
4. Keep modules locally replaceable/extensible without speculative frameworks.
5. Improve compatibility, polish, packaging, and broad verification after MVP.

Non-destructive defects such as startup failures, missed detections, UI bugs, unsupported hosts, or incomplete diagnostics are normal bugs. They do not justify open-ended pre-MVP audit work unless they directly block the current MVP result.

Desktop target for new work: **Tauri 2**, not Electron.

## 2. Source of Truth

Before planning/editing:

1. inspect branch, `git status --short --branch`, `HEAD`, and changed files;
2. read `PALGUARD_CURRENT_STATE.md`;
3. read current task/audit/contract and relevant tests;
4. prefer live code/tests/results over historical plans;
5. distinguish official fact, repository fact, observed fact, proposal, inference, and unknown.

Historical Electron/CNE plans do not override the current Tauri/MVP direction.

## 3. BFV / Scope

Use BFV to remove unnecessary work, not to create more verification work.

For each proposed audit, test matrix, abstraction, dependency, compatibility lane, review, or new Stage, ask:

> If removed, can the current requested outcome still be implemented without violating destructive-safety invariants?

If yes, remove/defer it.

One Stage/implementation chunk should produce one clear enabling or user-visible result. Do not split ordinary non-destructive fixes into separate audit/review Stages by default.

New Manager/Registry/Framework/Scanner abstractions require a concrete current blocker. A small detector/module needed by the current vertical slice does not need a framework justification.

## 4. Execution Topology

Choose `SINGLE_AGENT`, `HYBRID_MULTI_AGENT`, or `MULTI_AGENT` from dependency/shared-state needs. None is the default.

Parent retains scope, destructive-safety boundary, integration, Git, and final judgment. Safe bounded implementation/tests/docs/review may be delegated.

Do not use multi-agent concurrency for overlapping writes or real Palworld mutation.

Child agents do not commit/push/merge/rebase or perform real-environment writes without explicit authority.

## 5. Static Containment

Until explicitly changed, real Palworld/Steam target environments are read-only.

Do not implement or execute:

- MOD enable/disable;
- load-order/config changes;
- install/uninstall/cleanup;
- delete/move/rename/overwrite in real targets;
- automatic repair of unknown state;
- unverified conflict winners.

Read-only root validation, scanning, parsing, classification, diagnostics, evidence, and report generation are allowed only within the active Stage/task authority.

## 6. Permanent Safety Invariants

- Never modify Palworld save data.
- Never auto-delete/move/rename unknown files.
- Treat paths, MODs, archives, metadata, helper output, and Tauri command input as untrusted.
- Security-critical paths require normalized containment and reparse/link handling.
- Do not silently replace required native proof with weaker lexical checks.
- Unsupported/unknown security evidence fails closed.
- Future writes must use explicit approval, backup, verification, and rollback.

## 7. Tauri Architecture Boundary

### WebView / React + TypeScript

Owns UI, user input, grouping, filtering, display, and non-authoritative presentation logic.

Must not receive generic filesystem or shell authority. A user-selected path is an untrusted locator.

### Tauri Rust backend

Owns command validation, filesystem/process boundary, root validation, helper orchestration, and final safety decisions.

Expose small operation-specific `#[tauri::command]` APIs only. Do not expose generic "read arbitrary path" or shell execution.

### Native Windows helper

Reuse existing B1/B5 primitives where they are the shortest safe route. Keep operations finite, bounded, and read-only. Validate helper output again at the backend boundary.

### Domain / detection

Keep evidence vocabulary, detectors, classification, and diagnostics separable from UI details where practical. Reuse pure TypeScript code when it saves time and does not create security authority in the WebView.

## 8. Code Rules

For new/modified TypeScript:

- no new `any`;
- no `@ts-ignore`;
- no unverified casts that bypass runtime validation at external boundaries.

For Rust/Tauri:

- validate command payloads;
- return bounded serializable DTOs;
- avoid panics on untrusted input;
- do not expose broad Tauri capabilities/plugins to the WebView unless the current feature requires them.

Do not perform an Electron cleanup rewrite before the Tauri vertical slice works.

## 9. Research

Use current repository evidence first, then official Pocketpair/Palworld, Microsoft, Tauri, Rust/TypeScript, and directly used upstream sources.

When version-dependent technical behavior matters, check current official documentation.

Do not research broad compatibility that is outside the maintainer's current-PC MVP target.

Keep research records concise: prefer updating an existing document with conclusions, decision rationale, key comparisons, validation results, source URLs and versions or commit SHAs, check date, and explicit `UNVERIFIED` limits. Keep raw source copies, logs, and intermediate outputs in temporary storage; do not commit them by default or claim unacquired sources or unrun checks as verified.

## 10. Validation

Run focused validation first and expand only when the touched surface or destructive risk requires it.

Examples:

- Tauri command change -> focused command/input tests;
- Windows path/reparse change -> focused identity/reparse tests;
- detector change -> detector fixtures;
- UI change -> typecheck/build/manual smoke.

Broad packaging/signing/other-PC/alternate-filesystem validation is post-MVP unless it directly blocks the maintainer's PC.

Do not claim a future destructive write complete from automated tests alone.

## 11. Permissions and Git

Explicit user authorization is required for commit, push, PR, merge, release, real Palworld writes, delete/move/rename of user/game/MOD data, paid services, large dependency upgrades, or material scope expansion.

Read-only real Palworld access must also be explicitly in the active task/Stage.

Do not modify unrelated existing user changes.

## 12. Completion Report

Use:

```text
Result:
Mode:
Stage:
Execution Topology:
Files:
Validation:
Safety:
Unverified:
Real Environment Writes:
Git:
Blocking:
Next:
```

## 13. Stop Rule

Stop when the requested result and relevant destructive-safety invariants are proven.

Do not continue adding tests, audits, abstraction, compatibility, packaging, or polish simply because more could be verified.

## Host Runtime Source

Codex sandbox/Windows/WSL runtime/permission-profile issues follow the project host-runtime manual rather than being reclassified as PalGuard architecture defects.

CODEX_HOST_RUNTIME_SANDBOX_OPERATION_MANUAL（現行版を取得する）:
https://docs.google.com/document/d/1ZJl4oKnyiVbhLrfYkONT5zd-aDPwzPc6zh4HeQeX25E/edit

## Codex / Claude Code Shared-Agent Operation

Codex and Claude Code are peer development agents. On agent/session switch, refresh repository state, current source-of-truth docs, and Beads. Coordinate ownership before overlapping edits. Current user/task permissions always override tracker workflow defaults.

## メディア閲覧の制限（共通管理規約 §8.1）

- 画像・動画とその派生物は、ユーザーが今回の作業で閲覧対象として指定した個別ファイル、または直接添付した個別ファイルだけを閲覧する。パスの記載、フォルダ指定、実装や生成の承認、過去の許可は、閲覧の許可とみなさない。
- 対象外のメディアは、表示、再生、サムネイル、プレビュー、スクリーンショット、フレーム抽出、OCR、視覚モデルへの入力による確認をしない。ツールの自動プレビューや他のAgentを経由した閲覧も同じ扱いとする。
- ファイル名、サイズ、解像度、再生時間、ハッシュ値などの非視覚情報の確認と、内容をAIに提示しないローカル処理は、既存の権限内で行ってよい。
- 見た目や動きの良否はHuman Reviewで判定する。閲覧しないと確認できない項目は、未検証またはHuman Review待ちと記録する。
- メディアの外部送信には、閲覧の許可とは別に明示承認が必要。サブエージェントにも同じ制限を適用する。

## AI間共有プロジェクト管理

共通管理規約の正本は [AI_PROJECT_MANAGEMENT_RULES](https://drive.google.com/file/d/1IzqZLV4-ZgMP15s-QIX9mIEiAFk3pHPW/view)。作業開始時に現行版を確認する。

- 実行Agentは、既存の `PALGUARD_CURRENT_STATE.md` と該当するHANDOFF等を進捗・再開情報の正本として使う。別の進捗正本を作らない。
- 実装単位の完了・中断・Human Review待ち・Usage停止時は、完了／残作業／Validation／Human Review／Git・Beads／Blocking／Nextを既存記録に残す。
- Git・Beads同期は既存権限の範囲内でのみ行う。未承認なら同期せず、必要な後続操作を報告する。
- 管理AIは実行報告とプロジェクト正本を照合してDriveのPROGRESSを更新する。実行AgentにDrive上の進捗を二重更新させない。
- Acceptance、Human Review、Git同期、Beads同期、Drive同期はそれぞれ独立して判定する。
- READ_ONLYで変更がない作業では、書き込みや空commitを求めない。

## Beads Issue Tracker

Use Beads (`bd`) for durable task tracking when operating in this repository.

```bash
bd ready
bd show <id>
bd update <id> --claim
bd close <id>
bd prime
```

Beads does not grant commit, push, PR, merge, release, or real-environment write authority.
