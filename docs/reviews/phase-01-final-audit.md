# Phase 01 final engineering and design audit

30 November 2026 · Apple Silicon · macOS 26.5 · Rust 1.100.1

## Executive summary

**Submit the native shell for owner review.** The checkout runs a complete local workflow from a multiline draft through context selection, a simulated investigation and inspection of recorded evidence. The published Kit supplies the standard controls. This audit found and fixed a macOS accessibility crash, missing selector focus outlines, weak associations between tool calls and results, a misleading pod state and a development launcher that could keep serving a dead application.

The evidence includes native screenshots before and after two design passes, inspection of the running macOS window, six desktop interaction tests, four headless tests and an optimized desktop build. A small visual edit hot-patched in place. A separate edit crashed the native child, establishing a practical limit on state preservation. Linux, Windows and a full VoiceOver walkthrough remain unverified.

Fetched `origin/main`. Both it and local `main` pointed to `b4ae923`. The audit used the existing uncommitted implementation and the Phase 01 gate in the roadmap. All investigation, model and context data was synthetic.

## Skills and design source

Inspected the lock and installer, ran `python3 scripts/install-skills.py`, checked local entry points and read the applicable references. The installer skipped the seven existing upstream core directories. Their source notices matched the repository, revision and directory in the lock. The two Klyro guides and Emil are project-tracked. All nine requested skills were available. Emil mentions an optional choreography guide outside the pack. The shell uses immediate application state changes and Kit-managed transitions. [Skill pins](../../skills.lock.json) · [Installer](../../scripts/install-skills.py)

| Skill read | Application to the audit |
| --- | --- |
| GPUI Kit | Checked coding guides and conventions against the published Rust source. Used real retained Select, Textarea and Command state and Kit's window root. |
| GPUI Kit Design Guides | Used native tab semantics, Kit focus treatment and library-owned scrolling. Reviewed normal, minimum-width and alternate-theme frames. |
| Impeccable | Applied the critique and typography guidance to the question, evidence and reply reading order. Moved trace results beside their commands and constrained long prose. |
| Unslop | Removed the miniature bordered table introduced during the first pass. Flat inspector rows keep attention on the replica counts and failure. |
| Taste Skill | Checked the icon family, spacing rhythm and compact density against the native screenshots. Kept domain glyphs and the original light/dark marks. |
| Emil Design Engineering | Checked transient states through Enter, Escape, hover delay, selection and cancellation. Left transitions to the shared controls. |
| Rust Best Practices | Reviewed ownership, optional capabilities and testable state transitions using the ownership, idioms and testing references. Retained a supported effort selection on model change. |
| Klyro GPUI | Kept theme mapping, metrics and shared labels in the desktop UI module. Verified the dependency boundary from the headless workspace. |
| Klyro Design Review | Compared the original design export, two palettes, focus indications, message measure, small window and inspector against actual rendered frames. |

The original local Klyro export contained the brand marks and the dark and light token sets. Compared it with the workspace reference and generated theme CSS. The two additional light SVGs come from that export. Fonts prefer installed Instrument Sans and JetBrains Mono with the Kit platform fallback. [Design direction](../../DESIGN.md) · [UI foundation](../../desktop/src/ui.rs#L9)

## Component inventory

Source references identify production call sites. Upstream names below refer to the actual 0.12.0 crate sources inspected locally. The Kit release corresponds to `7fa360ad951364126c9d76b4842e2765b054c19f`. The skill pin is newer. The desktop lock resolves Kit, component, base and assets to 0.12.0 and the GPUI backend to 0.3.15. [Published component sources](https://docs.rs/crate/gpui-component/0.12.0/source/src/) · [Dependency decision](../adr/0002-adopt-gpui-kit.md)

| Surface and source | Current implementation | Pinned equivalent and migration decision |
| --- | --- | --- |
| [Window and root](../../desktop/src/main.rs#L739) | Kit application, assets, init and open_window | Kit installs Root and overlay services. Keep. |
| [Sidebar and new session](../../desktop/src/main.rs#L196) | Adaptive rail, wordmark and Kit Button opening a session | Sidebar and SidebarMenuItem exist. The pinned menu item has pointer callbacks and TreeItem semantics. Keep the simple rail layout and keyboard-activatable buttons. |
| [Session row](../../desktop/src/ui.rs#L94) | Selected ghost Button with glyph, accessible current-session name, truncation and tooltip | Button supplies focus and activation in both rail sizes. Keep. |
| [Toolbar](../../desktop/src/main.rs#L690) | Theme and inspector icon Buttons with help and selected state | Kit Button, Icon and Tooltip. Keep. |
| [Conversation and results](../../desktop/src/main.rs#L293) | Scrollable domain layout with Label, technical metadata and keyed turns | Label and layout primitives. No generic list item encodes a turn, its fixture result and context. Keep composition. |
| [Tool calls and event detail](../../desktop/src/main.rs#L270) | Compact, full-row Kit Buttons lead to the matching inspector tab | Button handles interaction. Keep the command/result layout. |
| [Failure, retry, empty and loading views](../../desktop/src/main.rs#L400) | Kit Alert and retry Button, text for the empty and reading states | Alert and Label. Keep. |
| [Agent composer](../../desktop/src/composer.rs#L316) | Retained entity per session owns draft controls, attachments and execution state | Compose Kit elements. No single standard widget owns this workflow. |
| [Prompt editor](../../desktop/src/composer.rs#L134) | TextareaState grows from two to five lines. Textarea has an accessible prompt name | Kit input/textarea. Keep native editing and selection. |
| [Mode](../../desktop/src/composer.rs#L501) | Select with Ask, Investigate and Plan | Kit Select/SelectState. Restored focused appearance and supplied a semantic label. |
| [Model and provider](../../desktop/src/composer.rs#L521) | SearchableVec of typed mock model options, rendered by Select | Kit Select owns the popup, search, keyboard and selection. Keep. |
| [Reasoning](../../desktop/src/composer.rs#L531) | Select reads the chosen model's efforts. Fixed-capability model disables the control | Same Kit Select. Preserve the previous effort when supported, otherwise prefer Medium or the first supported value. |
| [Mention and attachment entry](../../desktop/src/composer.rs#L472) | @ and Context both open the same retained picker with different category defaults | Kit Button plus a controlled Popover. Keep. |
| [Picker overlay and footer](../../desktop/src/context_picker.rs#L338) | Bottom-left anchor above the composer, tracked focus, Done action | Kit Popover and Button. No bespoke positioning or modal window. |
| [Category strip](../../desktop/src/context_picker.rs#L207) | Small underline TabBar with five named Tabs | Kit TabBar/Tab. Keep. |
| [Search, grouped list and keyboard selection](../../desktop/src/context_picker.rs#L250) | CommandState, CommandGroup and checked CommandItem rows | Kit Command provides the search input, active row, viewport and original result indexes. Keep. |
| [Resource row](../../desktop/src/context_picker.rs#L163) | Kit CommandItem renders type glyph, name, source and namespace | CommandItem custom row content exposes domain metadata and keeps Kit navigation and selection marks. |
| [Picker feedback](../../desktop/src/context_picker.rs#L250) | Command empty renderer, Kit Spinner, retry and Done buttons | Existing Kit equivalents used. |
| [Selected resources and skills](../../desktop/src/composer.rs#L402) | Small Kit Buttons remove individual references or skills | Tag is passive. Attachment has a distinct removal control and media-oriented composition. Each compact chip has one action, so Button fits. |
| [Slash menu](../../desktop/src/composer.rs#L381) | Filtered Kit Buttons with editor-owned arrow, Enter and Escape handling | A second Command would take focus into another query. Keep the narrow token parser so accepting can consume the current byte range, stage a skill or insert a command expansion. |
| [Send and Stop](../../desktop/src/composer.rs#L428) | One primary Kit Button changes action, glyph and accessible name | Kit Button handles unavailable, focus and activation states. Empty and duplicate submission are guarded in the handler as well. |
| [Permission and context budget](../../desktop/src/composer.rs#L546) | Read-only glyph and accessible, explicitly approximate mock percentage | Passive text communicates the fixed permission and estimated usage. No settings action is offered. |
| [Inspector tabs](../../desktop/src/main.rs#L510) | Replaced two independent selected buttons with TabBar and named Tabs | Migrated to Kit TabBar. macOS exposes one tab group with exclusive selection. |
| [Replica summary](../../desktop/src/main.rs#L554) | One semantic-color segment per replica and per-pod textual readiness | Progress expresses a scalar. The segments match individual replicas and accompany text/counts. Keep the raw layout. |
| [Inspector properties](../../desktop/src/main.rs#L591) | Replaced independent property rows with a one-column, borderless DescriptionList | Migrated to Kit DescriptionList with a shared label width. |
| [Scroll areas](../../desktop/src/main.rs#L247) | Sidebar and inspector use Kit overflow scrollbars. Transcript attaches the Kit scrollbar to a retained GPUI ScrollHandle | Keep the handle for submit-to-bottom and session switching. The picker uses Command's bounded viewport. |
| [Resizable panels](../../desktop/src/main.rs#L624) | Kit horizontal resizable group and size-constrained panels | Kit resizable delegates behavior to Base. No application splitter implementation. |
| [Labels, icons and tooltips](../../desktop/src/ui.rs#L80) | Kit Label, the Kit glyph family, Button help and Root tooltip overlay | Shared Label wrappers propagate call-site identity. Repeated turns and replica rows have stable parent IDs. |
| [Other menus and dialogs](../../desktop/src/context_picker.rs#L340) | Selector menus and the modeless picker cover the existing flows | PopupMenu and Dialog exist. There is no independent menu command or modal task requiring another widget. |

## Visual findings and evidence

The baseline separated tool names and their results across the conversation width. Repeated semibold captions competed with the conclusion. The inspector represented tabs as unrelated buttons, and “Pending” contradicted the sample's running pod. The first pass aligned metadata, introduced tab semantics, softened caption weight, restored selector outlines and added both brand palettes. In the first revised frame, the bordered metadata table drew as much attention as the fault. The second pass removed its grid and moved the tool result immediately beside each command.

The final compact frame keeps the complete input, Send, model, effort and permission status on screen. The session rail trades titles for focusable icons with tooltips. At that height, earlier conversation content scrolls independently. At normal size, the open picker overlays the transcript and leaves the draft visible. The light mode uses dark ink for focus and warnings. Volt marks selection and primary interaction. Control padding follows Kit's size and spacing presets. View-specific split limits and picker dimensions remain local geometry. Theme selection lasts for the current run.

| Native evidence | Before | After |
| --- | --- | --- |
| Checkout workspace, 1120 × 720 pt | [Baseline](screenshots/before-workspace.png) | [Final dark workspace](screenshots/after-workspace.png) |
| Picker with selected mock file and retained draft | [Baseline](screenshots/before-picker.png) | [Final picker](screenshots/after-picker.png) |
| Alternate appearance | Baseline only initialized dark | [Final light workspace](screenshots/after-light.png) |
| Minimum window, 800 × 480 pt | [Earlier compact checkpoint](../screenshots/phase-01-compact.png) | [Final compact workspace](screenshots/after-compact.png) |
| Pointer hover | — | [Kit tooltip over Context](screenshots/after-tooltip.png) |

These PNGs use the production views, native macOS text system and Metal offscreen renderer. The capture harness selected fixtures and advanced the frame clock. The visible desktop window was inspected separately with the macOS accessibility tree and window screenshot. No browser mockup or image generation was used.

## Interaction verification

| Interaction | Evidence and result |
| --- | --- |
| Create and switch sessions | Shortcut creates an empty session. Switching by click or key retains its draft. Retrying the failed fixture while switching completes in the originating session. |
| Multiline, slash and mention | Typed a resource mention, selected with arrows/Enter, dismissed with Escape, staged a slash skill, inserted a newline with Shift+Enter and sent the exact expected text and reference. |
| Model, reasoning and mode | Search selected Swift and submitted with no reasoning value. Separate pointer/keyboard selections produced Plan and High in the submitted prompt. Active native controls expose their names and current values. |
| Attachments, filters and recent context | Tests covered zero results, search by metadata, log and metric tabs, Enter toggle/deselect/reselect, chip removal, recent selection and typed output. In the live Files tab the list narrowed to rollout.yaml and worker-limits.yaml. |
| Picker focus and states | The picker rendered above its trigger. Escape returned keyboard focus to the editor. The failed catalog retried successfully. The session fixture also passed its loading-to-ready check. |
| Submission and stop | Blank Enter submitted nothing. Repeated Enter yielded one turn. The controlled clock advanced through Reading, Streaming and Complete. Escape stopped a separate run and pending timers preserved the stopped state after switching. |
| Resize, scroll and navigation | Dragging the divider increased inspector width by over 30 pt. At 800 × 480 a long test transcript scrolled by wheel and a new submission brought its bottom into view. Tab and Shift+Tab moved focus out of and back into the editor. |
| Inspector and appearance | Activating Events on the live window selected that tab and displayed the recorded HTTP 503 and fixture source. Resource restored the replica view. Changing theme preserved the draft in the regression test. |
| Hover, selected and disabled feedback | Captured the real tooltip after pointer hover and the checked picker row. Live macOS inspection reported Send disabled on the blank composer. Hit targets, pressed styles and focus rings use Kit widgets. |
| Accessibility | Baseline accessibility activation caused a duplicate-node debug panic. Kit Label defaults IDs to its caller. Shared wrappers now forward that caller and repeated rows get scopes. Repeated inspection succeeded on Worker restarts and Checkout rollout, including opening the picker and activating tabs. A complete screen-reader and reduced-motion audit remains open. |

Tests and runner setup are in [desktop interaction tests](../../desktop/src/tests.rs). All execution uses in-process fixture timers.

## Native hot reload and restart fallback

Verified `dx 0.7.10 (57d6794)` with the optional backend feature in the locked native app. The backend owns the debug-only patch client and Render/RenderOnce boundaries. The Kit facade continues to own the native application. [Upstream GPUI change](https://github.com/zed-industries/zed/pull/65738) · [Launcher](../../scripts/dev.sh) · [Crash monitor](../../scripts/watch-dx.py)

The live probe used an isolated desktop copy with a small RenderOnce inspector heading. It logged the value it painted, current editor entity, active session, draft and OS PID. Changed just the heading size from 15 to 22 pt. The real window showed the larger heading and retained draft. The two render records bracketed DX's patch message:

```text
FRAME pid=20745 editor=EntityId(22v1) session=Worker restarts draft=Inspect probe R17 after rollout size=15
Hot-patching: src/audit_heading.rs took 5772ms
FRAME pid=20745 editor=EntityId(22v1) session=Worker restarts draft=Inspect probe R17 after rollout size=22
```

A separate main-view string edit produced a dylib and then SIGSEGV during dynamic loading. The DX server remained alive. The launcher now detects the pinned CLI's native-child error line and starts the watcher. Exercised this path by replaying that exact diagnostic from a stub DX in an isolated local workspace, followed by real watchexec and Cargo. A source save changed the child PID from 40578 to 42308. Also observed the transition in the real application. A subsequent main.rs patch produced a native SIGSEGV at 114.74 s, and the launcher printed “switching to the restart watcher” and ran target/debug/klyro-desktop. Launched the explicit `just dev-watch` command separately. A fallback restart loses in-memory drafts.

Use `just dev` from the repository root. The native DX command below runs from `desktop/`. The isolated proof used the same flags with its own binary name and port 8096. Use `just dev-watch` for edits that need a fresh executable. macOS arm64 is the tested platform. Linux and Windows POSIX shells are recognized by the launcher. Changes to data layouts, initialization, dependencies and some otherwise ordinary render edits can require a restart. [Development instructions](../../README.md)

```sh
dx serve --addr 127.0.0.1 --hot-patch --platform desktop --renderer native --features hot-reload --bin klyro-desktop --locked --interactive false
```

## Engineering and verification

Workspace owns the session history and one retained composer per append-only session. Async state transitions capture the originating session and turn and check for cancellation before updating it. The editor, three selectors and command state survive rendering. The picker stages typed references carrying identifiers and metadata. It does not read logs, files, credentials or resource payloads. Model capabilities drive the available efforts. The static registry, history, permissions and token estimate are explicitly Phase 01 fixtures.

Rendering rebuilds the visible transcript's element descriptions and formats some strings per turn. Session history is in memory and the thread is not virtualized. This remains a scale limit for long-lived sessions. The fixed fixture catalog and its short recent list make local filtering bounded. The headless normal dependency tree contained only agent, policy, genui and cli. The default desktop normal graph contained Kit and Base and excluded Dioxus and Subsecond.

Commands run from the repository root unless indicated:

```sh
git fetch origin main
python3 scripts/install-skills.py
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo build --workspace --locked --offline
cargo run -p klyro-cli --locked --offline
cargo tree --workspace -e normal --locked --offline
cargo fmt --manifest-path desktop/Cargo.toml --all
cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cargo test --manifest-path desktop/Cargo.toml --locked --offline
cargo build --manifest-path desktop/Cargo.toml --locked --offline
cargo build --release --manifest-path desktop/Cargo.toml --locked --offline
cargo tree --manifest-path desktop/Cargo.toml -e normal --locked --offline
just dev-watch
just dev
```

Formatting and both Clippy runs passed. Four headless tests and six desktop tests passed. The CLI reported nine of ten simulated workloads healthy. Debug and optimized desktop builds succeeded. The first optimized build exhausted disk space. Clearing its own partial release products and rebuilding resolved the failure. A later offline check found an evicted accesskit package. Running the same locked Clippy command with network access restored the cache before the final offline checks. Both launch commands opened a native window. The isolated visual edit and restart results above are the runtime evidence.

**Owner review:** Open Checkout rollout, compare Resource and Events, attach a mock file and switch appearance with a draft present. The approval decision belongs to the owner. Work stops at Phase 01.
