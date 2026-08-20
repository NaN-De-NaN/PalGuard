@AGENTS.md

## Claude Code

- PalGuard repository guidance is defined in `AGENTS.md` and must be followed.
- When an active task instruction specifies execution topology, model roles, Stage, Acceptance, Scope, Non-Scope, or Containment, follow that task instruction.
- Preserve the existing dirty working tree. Do not reset, clean, stash, restore, or modify unrelated user changes.
- Do not commit, push, create a PR, merge, release, or perform real Palworld environment writes unless explicitly authorized.

## Shared-Agent Operation

- Claude Code may act as the sole active agent for a task, but it is not permanently above Codex.
- Codex may likewise act as the sole active agent. When both are used, treat them as peers and follow the task/session owner or explicit coordination assignment.
- On switching agents or resuming a session, refresh repository and Beads state before continuing (`bd prime`, then `bd ready` or the relevant issue).
- Agent Mail is optional for single-agent work and is used when both agents are active and direct coordination is useful.
- Do not create overlapping concurrent edits without coordination; use file reservation only when the same or overlapping paths will actually be edited in parallel.
- Final integration/review responsibility belongs to the active owner or coordinating agent for the current task, not permanently to Claude Code.
- All existing PalGuard safety, containment, Stage, and Git authorization rules in `AGENTS.md` remain authoritative.

<!-- BEGIN BEADS INTEGRATION v:1 profile:minimal hash:970c3bf2 -->
## Beads Issue Tracker

This project uses **bd (beads)** for issue tracking. Run `bd prime` to see full workflow context and commands.

### Quick Reference

```bash
bd ready              # Find available work
bd show <id>          # View issue details
bd update <id> --claim  # Claim work
bd close <id>         # Complete work
```

### Rules

- Use `bd` for ALL task tracking — do NOT use TodoWrite, TaskCreate, or markdown TODO lists
- Run `bd prime` for detailed command reference and session close protocol
- Use `bd remember` for persistent knowledge — do NOT use MEMORY.md files

**Architecture in one line:** issues live in a local Dolt DB; sync uses `refs/dolt/data` on your git remote; `.beads/issues.jsonl` is a passive export. See https://github.com/gastownhall/beads/blob/main/docs/SYNC_CONCEPTS.md for details and anti-patterns.

## Agent Context Profiles

The managed Beads block is task-tracking guidance, not permission to override repository, user, or orchestrator instructions.

- **Conservative (default)**: Use `bd` for task tracking. Do not run git commits, git pushes, or Dolt remote sync unless explicitly asked. At handoff, report changed files, validation, and suggested next commands.
- **Minimal**: Keep tool instruction files as pointers to `bd prime`; use the same conservative git policy unless active instructions say otherwise.
- **Team-maintainer**: Only when the repository explicitly opts in, agents may close beads, run quality gates, commit, and push as part of session close. A current "do not commit" or "do not push" instruction still wins.

## Session Completion

This protocol applies when ending a Beads implementation workflow. It is subordinate to explicit user, repository, and orchestrator instructions.

1. **File issues for remaining work** - Create beads for anything that needs follow-up
2. **Run quality gates** (if code changed) - Tests, linters, builds
3. **Update issue status** - Close finished work, update in-progress items
4. **Handle git/sync by active profile**:
   ```bash
   # Conservative/minimal/default: report status and proposed commands; wait for approval.
   git status

   # Team-maintainer opt-in only, unless current instructions forbid it:
   git pull --rebase
   bd dolt push
   git push
   git status
   ```
5. **Hand off** - Summarize changes, validation, issue status, and any blocked sync/commit/push step

**Critical rules:**
- Explicit user or orchestrator instructions override this Beads block.
- Do not commit or push without clear authority from the active profile or the current user request.
- If a required sync or push is blocked, stop and report the exact command and error.
<!-- END BEADS INTEGRATION -->
