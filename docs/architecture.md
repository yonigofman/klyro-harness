# Architecture

## Boundaries

The CLI and native desktop share the asynchronous agent runtime and read-only tool policy. Providers issue typed reads and produce answer blocks. The runtime correlates lifecycle, tool, usage and answer events and bounds the entire run. The desktop projects these events onto the originating session while the CLI prints them. Local Ollama transport is opt-in and linked only into the CLI. [Runtime and provider decision](adr/0004-bounded-runs-and-local-provider.md)

The desktop can connect to a ChatGPT subscription through the headless Codex adapter. A shared account entity owns the connection and catalog. Every submitted turn retains the selected provider, model and reasoning effort. The adapter uses a fresh temporary thread for each request and streams Markdown into that turn. Explicitly attached sample references resolve to allowlisted, bounded observations. [Subscription adapter decision](adr/0006-chatgpt-subscription.md)

### Native investigation results

A provider can propose a result after a successful read. The agent charges the frame against the run budget and passes its revision to `klyro-genui`. The adapter validates the tree and its source and action bindings, then the runtime checks the decoded labels against its credential filter. The desktop receives the validated revision with its run identity. An invalid update leaves the last accepted revision visible and adds a rejection to run activity.

Each desktop turn retains the local observation it used. The readiness metric and table rows come from the same snapshot as the evidence inspector. Selecting a pod sends its session, turn, revision, table ID and pod name to the workspace. The workspace rechecks the binding and evidence before changing the inspector. Generated views share GPUI Kit controls and the existing theme with static views. [Protocol and trust boundaries](adr/0005-native-result-surfaces.md)

### Read-only Kubernetes evidence

The session owns its kubeconfig selection, connection, current observation and cancellable job. An operator loads a trusted kubeconfig, chooses a context and namespace and explicitly initiates the connection. The headless adapter projects Kubernetes types into bounded evidence. Native rollout components bind to that observation through the validated catalog. They use trusted ownership links and route pod selections by UID. Live payloads remain in the local evidence view. The same scoped client projects Deployment and Pod identities into the session picker. Confirming a connected send authorizes a namespace Deployment count and bounded reads for any explicit attachments. Codex function callbacks become provider-neutral read steps. The tool host validates resource identity, retains typed observations with the turn, and shares only a structured projection. The native report and model assessment stay visually distinct. These exchanges are omitted from automatic history replay. New sessions can automatically connect to an explicitly remembered default after checking its fingerprint. [Scoped reads and automatic connection](adr/0009-scoped-investigation-tools.md) [Live references](adr/0008-scoped-context-picker.md) · [Client and result binding decision](adr/0007-scoped-kubernetes-evidence.md)

## Desktop modules

`desktop/src/main.rs` is an entry point and nothing else. Each module below owns one responsibility, and the dependency direction runs downward: a feature may use the domain and the shared UI layer, never another feature's internals.

| Layer | Module | Owns |
| --- | --- | --- |
| Entry | `main.rs` | The binary: module list, `main`, the `--capture` switch |
| Lifecycle | `app.rs` | GPUI Kit init, theme install, keymap, native menus, window creation |
| Lifecycle | `actions.rs` | Every window command and its key binding, plus the keymap the settings window shows |
| Lifecycle | `prefs.rs` | Appearance and layout preferences, stored as a GPUI global and written to a `key = value` file |
| Domain | `sessions/mod.rs` | One session: identity, title, pinning, timestamps, turns, in-memory snapshots and sanitized metadata |
| Domain | `sessions/store.rs` | The collection: ordering, recency grouping, filtering, create/duplicate/rename/delete. No GPUI, unit-tested |
| Domain | `context/mod.rs` | Typed references to infrastructure context and their inline positions |
| Providers | `providers/` | Shared account state, provider identities and available models for the composer and Settings |
| Data | `fixtures.rs` | Every mock value: recorded snapshots, tool calls, context references, skills, the opening sessions |
| Window | `workspace/mod.rs` | The `Workspace` entity: state ownership, composer wiring, subscriptions to the shared agent runtime |
| Window | `workspace/commands.rs` | New, pin, rename, duplicate, delete, appearance, sidebar, settings |
| Window | `workspace/layout.rs` | The empty workspace, the header, the split between conversation and inspector |
| Window | `workspace/sidebar.rs` | Session navigation: groups, filter, row menus, inline rename |
| Window | `workspace/transcript.rs` | The conversation column, wiring the reusable components to this session |
| Window | `workspace/generated.rs` | Renders validated text, metric, table and column nodes and dispatches replica selections |
| Window | `workspace/inspector.rs` | Recorded deployment, pod and event evidence |
| Window | `workspace/kubernetes.rs` | Scoped Kubernetes connection and live evidence for one session |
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

### Persistence

The preferences file stores presentation settings. A separate versioned catalog persists only the fields explicitly accepted by `sessions/metadata.rs`. Each saved session retains its identity, turn counter, dates, pin and known fixture. The catalog also restores the active session and the identity allocator, including after every row was deleted. Application text, drafts and model responses stay in memory. Desktop tests and capture runs use ephemeral preferences.

## Milestones

See docs/ROADMAP.md for the authoritative phased implementation plan and docs/STATUS.md for verified progress.

## Safety

Unknown tools deny by default. Tool risk is assigned by trusted registry metadata, not the model. Mutating and destructive actions are blocked in this scaffold. Real authorization, sandboxing, credential storage and audit persistence are future work.

The desktop states its limits in the interface rather than implying capability: the settings window lists discovered subscription models, the offline demo catalog, where to connect Kubernetes, and planned skill packs and MCP servers, the permission policy is shown read-only, and every surface that shows fixture data labels it as simulated.
