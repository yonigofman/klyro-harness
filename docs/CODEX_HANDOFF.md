# Codex handoff

## Start here

Read AGENTS.md, docs/PRODUCT.md, DESIGN.md, docs/architecture.md, docs/ROADMAP.md and docs/STATUS.md. Inspect the actual repository before implementing anything. Earlier claims about compilation or installation are not proof; verify them.

## Working agreement

1. Work on one phase at a time. Start at phase 00. Plan the phase before editing; describe relevant files, expected tests and risks.
2. Prefer small, reviewable changes. Do not rewrite the scaffold merely to introduce a preferred architecture.
3. Use existing custom skills when relevant. Review pinned upstream skill files before installation or use; no automatic third-party script execution. Do not assume internet access.
4. Verify upstream APIs against pinned source, especially GPUI. Record material architectural choices as ADRs; distinguish proposal from accepted decision.
5. Run relevant checks and report commands/results. If environment lacks GUI, network or credentials, state the blocker and continue only with safe independently verifiable work.
6. Update docs/STATUS.md and roadmap checkboxes only for verified outcomes. Preserve remaining tasks and record follow-up issues.
7. Stop at each phase boundary with a summary, diff/test evidence, limitations and proposed next phase. Do not push, merge, install external tools or access real clusters unless authorized in the current environment. Do not implement live infrastructure writes.

## First task prompt

Read the repository guidance and roadmap. Execute Phase 00 only. Inspect and validate the existing Rust workspace, fix baseline build/format/test issues, verify or document the skill installer, and update status with exact evidence. Use no live infrastructure or credentials. Deliver a small reviewable change and a phase 01 implementation proposal. Stop before implementing phase 01.

## Subsequent phase prompt

Read docs/STATUS.md and docs/ROADMAP.md. Implement the next explicitly approved phase only, following its acceptance criteria and AGENTS.md. Inspect upstream APIs where needed, test the changes, update status and stop for review. Never claim tests or screenshots that were not produced.

## Definition of done

A phase is complete only when every applicable acceptance criterion has evidence, remaining blockers are recorded, tests pass or limitations are explicitly accepted, and the next phase has not been silently started.
