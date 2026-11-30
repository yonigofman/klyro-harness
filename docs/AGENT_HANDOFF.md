# Coding agent handoff

## Start here

Read AGENTS.md, docs/PRODUCT.md, DESIGN.md, docs/architecture.md, docs/ROADMAP.md and docs/STATUS.md. Inspect the actual repository before implementing anything. Earlier claims about compilation or installation are not proof; verify them.

This workflow is independent of model, vendor, IDE and coding agent. Use Codex, Claude Code, Cursor, or any agent with repository access. The repository is the source of truth, not conversation history.

## Working agreement

1. Work on one phase at a time. Start at the active approved phase in docs/STATUS.md. Plan the phase before editing; describe relevant files, expected tests and risks.
2. Prefer small, reviewable changes. Do not rewrite the scaffold merely to introduce a preferred architecture.
3. Use existing custom skills when relevant. Review pinned upstream skill files before installation or use; no automatic third-party script execution. Do not assume internet access.
4. Verify upstream APIs against pinned source, especially GPUI. Record material architectural choices as ADRs; distinguish proposal from accepted decision.
5. Run relevant checks and report commands/results. If environment lacks GUI, network or credentials, state the blocker and continue only with safe independently verifiable work.
6. Update docs/STATUS.md and roadmap checkboxes only for verified outcomes. Preserve remaining tasks and record follow-up issues.
7. Stop at each phase boundary with a summary, diff/test evidence, limitations and proposed next phase. Do not push, merge, install external tools or access real clusters unless authorized in the current environment. Do not implement live infrastructure writes.

## Switching agents mid-phase

At the start of every session, read docs/STATUS.md, inspect git status, current branch, recent commits and relevant diffs. Resume the active approved phase from its recorded next action; do not restart completed work or assume a clean working tree. Preserve user changes and other agents' work. If status and repository disagree, reconcile using actual evidence before editing.

During development, update docs/STATUS.md after each meaningful verified milestone, not just phase completion. Record the active phase, branch, completed and remaining tasks, files changed, commands and outcomes, pending decisions, blockers and exact next action. Keep this checkpoint concise and free of credentials, private infrastructure data and hidden reasoning. Record decisions in ADRs. Do not wait until the token budget is exhausted.

When switching due to context or usage limits, save the checkpoint and preserve the work in the same local checkout or an explicitly authorized branch/commit. If the next agent uses a separate cloud checkout, transfer the reviewed changes via Git (with user authorization); uncommitted local changes are not automatically synchronized. Never push or merge without authorization. If interrupted before a checkpoint, the next agent reconstructs progress from git status, diffs, tests and recorded phase criteria.

## First task prompt

Read the repository guidance and roadmap. Execute Phase 00 only. Inspect and validate the existing Rust workspace, fix baseline build/format/test issues, verify or document the skill installer, and update status with exact evidence. Use no live infrastructure or credentials. Deliver a small reviewable change and a phase 01 implementation proposal. Stop before implementing phase 01.

## Subsequent phase prompt

Read AGENTS.md, docs/AGENT_HANDOFF.md, docs/STATUS.md and docs/ROADMAP.md. Inspect the working tree and resume the active approved phase, or implement the next explicitly approved phase if none is active, following its acceptance criteria and AGENTS.md. Inspect upstream APIs where needed, test the changes, update status and stop for review. Never claim tests or screenshots that were not produced.

## Definition of done

A phase is complete only when every applicable acceptance criterion has evidence, remaining blockers are recorded, tests pass or limitations are explicitly accepted, and the next phase has not been silently started.

## Current handoff

Phase 01.1 is awaiting the owner's visual review of session management and the application surfaces. Start at the [current checkpoint](STATUS.md#current-handoff--phase-011-application-surfaces-await-owner-review) for the exact interaction, test results and review frames.

Implemented and to be preserved: GPUI Kit adoption, the Agent Composer, the context picker, the hot-reload workflow, session management with a GPUI-free session store, the command palette, the settings window, native menus, persistent preferences, the reusable conversation components and the development-only gallery. Read [docs/architecture.md](architecture.md) before adding a surface: the desktop is organized by capability, and a new feature has one obvious module. Phase 02 requires separate owner approval.
