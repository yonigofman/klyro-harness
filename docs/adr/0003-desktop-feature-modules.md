# 3. Organize the desktop by capability, with a GPUI-free session store

Date: 2026-11-30
Status: Accepted

## Context

Phase 01 left the desktop as one 1,253-line `main.rs` holding the actions, the keymap, the workspace entity, every session command, the conversation, the inspector, the window layout and the application bootstrap. Session management, a command palette, a settings window, native menus and a component gallery were all due next, and each of them would have been another block in the same file.

Two problems were structural rather than cosmetic. The session collection was a `Vec<Session>` addressed by row index, with composer subscriptions that captured their index — correct only while nothing was ever removed or reordered. And the ordering a person sees could not be tested without opening a window, because it existed only inside a render method.

## Decision

Organize `desktop/src` by capability, with the dependency direction running from surfaces to domain to shared UI:

- `main.rs` is an entry point; `app.rs`, `actions.rs` and `prefs.rs` own the application lifecycle.
- `sessions/` holds the domain. `SessionStore` owns the collection, the recency grouping, the filter and every transition, with no GPUI dependency and its own unit tests.
- `workspace/` holds the window's surfaces, split by responsibility: state and composer wiring, commands, layout, sidebar, transcript, inspector, palette.
- `conversation/` holds reusable turn presentation that takes data and callbacks rather than the workspace, so the transcript, the gallery and any later generated surface draw a turn the same way.
- `settings/` and `gallery/` are separate windows; `ui/` is the shared token, theme and brand layer; `fixtures.rs` holds every mock value.

Sessions are addressed by a `SessionId` that is never reused. Preferences live as a GPUI global because Kit's setting fields read and write through `&App`, and a second copy in the workspace would drift from the one the settings window edits.

## Consequences

- Ordering, grouping, filtering, duplication, deletion hand-over and the rename rules are proved by pure tests; the UI tests cover the keyboard, pointer and focus contract on top of them.
- A composer subscription resolves its session by identity, so pinning, filtering and deletion cannot deliver a turn to the wrong session.
- No file in the desktop exceeds roughly 475 lines, and a new surface has one obvious place to live.
- Tests moved from one 724-line module to `tests/` with a shared harness, grouped by the feature they cover.
- The split is a refactor, not a rewrite: the migration preserved the existing behaviour, keyboard interactions, visual language and the hot-reload workflow, and the Phase 01 interaction tests kept passing throughout.
- A development-only `capture` feature renders review frames from the real windows, so screenshots are reproducible evidence rather than a manual step.
