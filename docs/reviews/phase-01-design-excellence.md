# Phase 01.1 design review

## Owner-requested revision for new conversations

Phase 01.1 remains open for owner review. The earlier pass exercised an empty new session and a populated fixture. It missed two submissions in a freshly created session. Replaying that path reproduced the repeated fallback, crowded turn headers and off-axis pencil.

| Native check | Result |
| --- | --- |
| Sidebar alignment | New session and conversation rows now share a Kit button, height and gutter. On the 2× Metal frames, the horizontal distance between the centers of the pencil and message glyph ink fell from 3.75 to 0.25 logical px expanded and from 6.25 to 0.25 px collapsed. The interaction test also checks both edges of their hit targets. [Expanded before](design-excellence/before-followup.png) · [Expanded after](design-excellence/revised-followup.png) · [Rail before](design-excellence/before-followup-rail.png) · [Rail after](design-excellence/revised-followup-rail.png) |
| Two submissions | The first prompt names the session. Both messages remain visible, with a single workload clarification and a pair of selectable recorded samples. The composer shares the transcript’s centered 736 px maximum width. Model, effort and mode are available on the reply signature’s tooltip. [Light appearance](design-excellence/revised-followup-light.png) |
| Sample selection | Selecting Checkout rollout displays the recorded answer and makes its inspector available inside the active conversation. Both prompts survive and focus returns to the editor. A uniquely identified attached deployment or its exact workload name can also select a fixture. Responses come from the two authored samples. [Selected sample](design-excellence/revised-followup-sample.png) |
| Scroll and resize | The first revision clipped the top message after sending. The Kit scrollbar now overlays the viewport as a sibling of the scrolling content. Both the renderer and regression test report zero vertical overflow for the two short prompts at 1120 × 720 and 800 × 480. The existing long-history scroll test also passes. [Minimum window](design-excellence/revised-followup-narrow.png) |

The captures use the production views and retained composer with macOS native text and offscreen Metal. The UI regression clicks New session, enters two prompts, resizes, clicks the sample and switches away and back. The formatting, strict Clippy, test and release commands listed below passed again. This revision passed ten desktop tests and four headless tests. The interactive build was launched separately with `just dev`.

## Earlier sprint review

![Seeded investigation after the original three passes](design-excellence/final-workspace.png)

## Art direction and research

The original Klyro workspace and PromptInput references provided the brand marks, neutral surfaces, technical typography and split investigation workflow. The direction for this sprint was to give the question and conclusion enough space to read as a pair, then use density for identifiers, controls and evidence. The durable visual rules and exact token values are in [DESIGN.md](../../DESIGN.md).

| Reference | Decision for Klyro |
| --- | --- |
| [Zed agent panel](https://zed.dev/docs/ai/agent-panel) | Use familiar native panel controls, shared header alignment and persistent session state when changing the available reading width. |
| [Linear UI redesign](https://linear.app/now/how-we-redesigned-the-linear-ui) | Lower the visual weight of navigation and remove the redundant workspace breadcrumb. Reserve the strongest prose hierarchy for the investigation. |
| [Raycast search bar](https://manual.raycast.com/search-bar) | Keep the query, active row and keyboard instructions in one overlay. Keep the draft visible behind the selection workflow. |
| [Cursor Agent](https://cursor.com/help/ai-features/agent) and [Codex app](https://openai.com/index/introducing-the-codex-app/) | Keep the session draft, settings and execution control together. Make attached evidence travel visually with the submitted question. |
| [Warp terminal blocks](https://docs.warp.dev/terminal/blocks) | Keep a recorded read and its output together inside the disclosure. Clicking a read opens its evidence. |
| [Vercel runtime logs](https://vercel.com/docs/logs/runtime) | Detail belongs beside the investigation. Prioritize the workload, readiness count and per-replica state above source properties. |

## Three native passes

The desktop ran under the restart watcher during structural changes. The PNGs are production views rendered with the macOS native text system and Metal. A temporary capture harness used the same session fixtures and retained controls, selected review states, advanced the simulated clock and captured native frames. Model and reasoning menus opened through their focused Kit controls. The owner preview was also launched through DX.

| Pass | Finding, revision and verification |
| --- | --- |
| 1 · Workspace and reading order | The [baseline](screenshots/after-workspace.png) placed both tool reads before the finding. Aligned the top bars, gave New session its own action, added manual rail collapse, bundled the two typefaces and moved the reads behind a per-session disclosure. The first frames exposed the detached composer settings. Six existing desktop tests passed. [Workspace](design-excellence/pass1-workspace.png) · [Expanded reads](design-excellence/pass1-trace.png) |
| 2 · Composer and inspector | Joined editor, execution controls, selectors and status in one surface. Increased the visual weight of the readiness count and preserved text beside its segmented indicator. Added picker keyboard hints. The new lower trigger opened the popover over the draft and chips. Six desktop tests passed, including keyboard multi-select, chip removal and splitter dragging. [Two attachments](design-excellence/pass2-attachments.png) · [Picker conflict](design-excellence/pass2-picker.png) · [Minimum window](design-excellence/pass2-narrow.png) |
| 3 · States and accessibility | Moved the picker trigger to the top attachment row. Kept sent references inside the user message and Stop beside the running turn. Added a real zero-session entry point and suppressed the evidence pane until a snapshot is readable. The first animated disclosure left concealed actions in the native accessibility tree. Switched to immediate Kit Collapsible and exposed the expanded state. In an isolated final release window, expanding added the two tool buttons and four child labels to the macOS accessibility tree. Collapsing removed all six nodes. Darkened light-mode tab ink while preserving Volt action fills. Eight desktop tests passed. [Final picker](design-excellence/final-picker.png) · [Execution](design-excellence/final-streaming.png) · [Light workspace](design-excellence/final-light.png) |

## Design and engineering decisions

Impeccable's Operate, polish, critique and craft guidance informed the reading sequence and state-by-state inspection. The local Impeccable engine 0.1.32 could not create its cache in the restricted home directory. The prescribed fallback used the installed references, product brief and design system directly. GPUI Kit's coding and design guides informed retained control state, resize ownership, focus and density. Unslop and Taste informed removal of the active-row stripe and repeated hierarchy. Emil's guidance favored immediate disclosure when the spring kept hidden actions mounted. Klyro GPUI and Klyro Design Review informed the local-data boundary, shared theme, contrast checks and native captures.

Kit supplies the Textarea, three Selects, Command list and search field, TabBar, Popover, Buttons, Label, Spinner, Alert, Empty, Collapsible, DescriptionList, scrollbars and resizing. Klyro owns the session and draft state, typed references, semantic palette and layouts that represent the fixture. Detail clicks, retries, mode changes and submissions use the existing event paths.

## Final quality gate

| Criterion | Evidence and judgment |
| --- | --- |
| Visual identity | Original mark and wordmark in both appearances, one icon family and a small Volt footprint. Amber draws attention to the failing replica. [Dark](design-excellence/final-workspace.png) · [Light](design-excellence/final-light.png) |
| Typography | A native shaped-run probe at 14 px resolved “Rollout 503” to Instrument Sans at 73.388 px and JetBrains Mono at 92.4 px. Both fonts and their licenses ship in the binary's source assets. The probe covers representative Latin glyphs on macOS. |
| Information hierarchy | The author, conclusion, linked HTTP event and optional tool reads form one reading sequence. Sent references remain attached to their question. [Completed turn](design-excellence/final-complete.png) · [Tool details](design-excellence/final-trace.png) |
| Composition | A 196 px sidebar and 268 px initial inspector leave a defined reading column. The editor and transcript share a gutter. [Collapsed rail](design-excellence/final-rail.png) |
| Component consistency | Model, reasoning and mode share Kit Select semantics. The picker carries the same iconography and monospace resource names as the inspector. [Model search](design-excellence/final-model.png) · [Reasoning menu](design-excellence/final-reasoning.png) |
| Interaction | Tested keyboard session creation, draft retention, multiline editing, model capabilities, search, multi-select, retries, focus return, Stop and completion. The open picker leaves the draft visible. [Picker](design-excellence/final-picker.png) · [Attached resources](design-excellence/final-attachments.png) |
| Accessibility | Count, text and color communicate the fault. Keyboard activation and disclosure state are tested. Relative luminance gives primary dark prose 17.01:1 on canvas, muted text 6.91:1 on dark raised and 6.98:1 on light raised, and light warning text 5.91:1 on white. These are token-pair measurements. |
| Native desktop craft | Retained native titlebar, editable multiline text, Kit panel resizing and a stable editor when switching appearances. New session and read-failure recovery have distinct actions. [New session](design-excellence/final-new.png) · [Empty workspace](design-excellence/final-empty.png) · [Error](design-excellence/final-error.png) |
| Responsive behavior | At 800 × 480 the rail and all composer controls fit alongside the inspector. The conversation scrolls independently. Collapsing the inspector restores room for longer drafts. [Minimum window](design-excellence/final-narrow.png) |
| Maintainability | One shared theme and font registration point. The new session construction path accepts zero fixtures. Tests exercise creation from zero and disclosure ownership after session switching. The headless workspace has no desktop dependency. |

## Verification and limits

From the repository root, the following checks passed on Apple Silicon macOS:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cargo test --manifest-path desktop/Cargo.toml --locked --offline
cargo build --release --manifest-path desktop/Cargo.toml --locked --offline
```

Four headless tests and eight desktop tests passed. To inspect the populated workspace, run `just dev`. To exercise the genuine first-session state, run `cargo run --manifest-path desktop/Cargo.toml --locked -- --empty-workspace`. The development launcher can fall back to a fresh process when a Rust patch fails. All investigation data and model execution remain local fixtures.

At minimum width, the toolbar leaves limited space for additional controls. Long replica identifiers truncate with full names available on hover. The default short investigation leaves substantial breathing room above the composer. The screen captures establish the layout on macOS, while Linux, Windows, complex-script font fallback and an end-to-end VoiceOver walkthrough remain unverified. Visual approval belongs to the owner.
