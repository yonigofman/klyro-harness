# Architecture

## Boundaries

The CLI uses the agent runtime, provider and tool registry, and policy. The native desktop currently reads local fixtures. The planned integration routes desktop sessions through the same runtime and policy before reaching infrastructure adapters.
Agent events -> presentation contract -> native renderer.

The current runtime is synchronous and dependency-free for an offline smoke test. Next introduce Tokio, cancellation, bounded streaming events, timeouts and provider adapters. Do not couple the domain to a model SDK.

## Desktop modules

`desktop/src/main.rs` is an entry point and nothing else. Each module below owns one responsibility, and the dependency direction runs downward: a feature may use the domain and the shared UI layer, never another feature's internals.

| Layer | Module | Owns |
| --- | --- | --- |
| Entry | `main.rs` | The binary: module list, `main`, the `--capture` switch |
| Lifecycle | `app.rs` | GPUI Kit init, theme install, keymap, native menus, window creation |
| Lifecycle | `actions.rs` | Every window command and its key binding, plus the keymap the settings window shows |
| Lifecycle | `prefs.rs` | Appearance and layout preferences, stored as a GPUI global and written to a `key = value` file |
| Domain | `sessions/mod.rs` | One session: identity, title, pinning, timestamps, turns, the record Phase 02 persists |
| Domain | `sessions/store.rs` | The collection: ordering, recency grouping, filtering, create/duplicate/rename/delete. No GPUI, unit-tested |
| Domain | `context/mod.rs` | Typed references to infrastructure context. A prompt carries metadata only |
| Data | `fixtures.rs` | Every mock value: recorded snapshots, tool calls, context references, skills, the opening sessions |
| Window | `workspace/mod.rs` | The `Workspace` entity: state ownership, composer wiring, the simulated run loop |
| Window | `workspace/commands.rs` | New, pin, rename, duplicate, delete, appearance, sidebar, settings |
| Window | `workspace/layout.rs` | The empty workspace, the header, the split between conversation and inspector |
| Window | `workspace/sidebar.rs` | Session navigation: groups, filter, row menus, inline rename |
| Window | `workspace/transcript.rs` | The conversation column, wiring the reusable components to this session |
| Window | `workspace/inspector.rs` | The evidence inspector |
| Window | `workspace/palette.rs` | The command palette and what each row runs |
| Components | `conversation/` | Reusable turn presentation: prompt bubble, agent reply, Markdown and code, tool calls, run state, message actions. Takes data and callbacks, never the workspace |
| Components | `composer/` | The retained prompt editor, its local model settings and its draft snapshot |
| Components | `context_picker.rs` | The searchable multi-select reference picker |
| Surfaces | `settings/` | The settings window and its eight sections |
| Surfaces | `gallery/` | The development-only component gallery |
| Shared UI | `ui/` | Design tokens, theme mapping, brand assets, the shared component wrappers |
| Development | `capture.rs` | `--capture <dir>`: renders the review frames from the real windows, behind the `capture` feature |

### State ownership

- The session collection belongs to `SessionStore`, which has no GPUI dependency, so ordering and the create/pin/rename/duplicate/delete transitions are tested without a window.
- Each session's unsent prompt and local model settings belong to its own `AgentComposer` entity. Switching sessions never moves a draft, because nothing is shared between them.
- The workspace view owns only what the window needs: which session is open, what is visible, where focus is, and the retained filter, rename and palette state.
- Preferences are a GPUI global. The workspace, the settings window and Kit's own setting fields all read and write the same value instead of keeping copies that drift.
- A session is addressed by `SessionId`, never by a row index, because pinning, filtering and deletion change the order a person sees.

### Persistence seam

`SessionRecord` is the shape Phase 02 stores: the session's own fields plus the composer's `Draft`. Nothing writes it yet. It exists so the in-memory model and the stored one cannot drift apart, and a test asserts that a duplicated session's record carries its title, pinned state, timestamps, attached snapshot and unsent draft.

## Milestones

See docs/ROADMAP.md for the authoritative phased implementation plan and docs/STATUS.md for verified progress.

## Safety

Unknown tools deny by default. Tool risk is assigned by trusted registry metadata, not the model. Mutating and destructive actions are blocked in this scaffold. Real authorization, sandboxing, credential storage and audit persistence are future work.

The desktop states its limits in the interface rather than implying capability: the settings window marks model providers, cluster connections, skill packs and MCP servers as unavailable with the reason, the permission policy is shown read-only, and every surface that shows fixture data labels it as simulated.
