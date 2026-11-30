# ADR 0002 — Adopt Longbridge GPUI Kit

Status: Proposed for Phase 01 review. Supersedes the dependency selection in ADR 0001 on approval and preserves its desktop workspace separation.

Date: 2026-11-30

The original offline shell used GPUI 0.2.2 and gpui-component 0.5.1 directly. The owner requested adoption of Longbridge's GPUI Kit. The coding and design skills were reviewed at the repository pin `ae1551f29f254d98b385ee7555914473116b58c6`. The published Kit example and source at `7fa360ad951364126c9d76b4842e2765b054c19f` define the APIs available to this build. The newer skill pin describes some APIs that arrived after the release.

The desktop depends on `gpui-kit = 0.12.0` with the GPUI snapshot, components, assets and X11 features. The desktop lockfile resolves gpui-base, gpui-component and gpui-kit-assets at 0.12.0, with gpui-pre and gpui-pre-platform at 0.3.15. The published facade provides the window root, default icons and theme integration. On macOS it enables runtime Metal shaders and font-kit through the platform crate. The desktop workspace remains separate so headless checks keep their existing toolchain and linker requirements.

The views compose Kit's Input, Button, Label, Alert, Scrollable, scrollbar and resizable panel components. Session rows use selected Kit Buttons to keep Tab focus and keyboard activation. The published SidebarMenuItem exposes pointer callbacks and TreeItem semantics but does not implement keyboard focus or activation. The matching Base controls provide behavior to the styled components. The shared `desktop/src/ui.rs` maps Klyro colors through `Theme::update`, which projects the palette into Base for shared controls.

GPUI layout elements still compose the chat transcript, context header and workload evidence. These views arrange fixture-specific content and own no widget behavior. The transcript attaches Kit's styled scrollbar to its existing scroll handle so it can scroll to a submitted note. The simpler sidebar uses the Kit Scrollable wrapper. Phase 01 has no app-specific popup menu, dialog or data table.

Source references: [pinned coding guide](https://github.com/longbridge/gpui-kit/blob/ae1551f29f254d98b385ee7555914473116b58c6/skills/gpui-kit/references/coding-guides.md), [pinned design guide](https://github.com/longbridge/gpui-kit/blob/ae1551f29f254d98b385ee7555914473116b58c6/skills/gpui-kit-design-guides/references/design-guides.md), [published facade](https://docs.rs/crate/gpui-kit/0.12.0/source/src/lib.rs), [published sidebar source](https://docs.rs/crate/gpui-component/0.12.0/source/src/sidebar/menu.rs).

## Phase 01 refinement

Each session owns one retained AgentComposer entity. Its local model choices supply capability and capacity metadata to Kit selectors. Prompt submission emits a typed event with the selected settings and context. The shell owns the simulated turn and its timer, so a background session can complete or stop independently. The composer, timer and sample model catalog belong to the desktop fixture layer until the provider registry is available.

The UI theme owns shared type sizes and shell metrics. The workspace uses Kit's native Lucide asset catalog alongside two unmodified SVGs from the original Klyro design export. The completion list composes Kit buttons with the textarea because it stages typed context independently of prompt text. Autocomplete consumes the editor's native actions while its list is active. Model search uses the Kit searchable select.

## Universal context picker and native development

A retained ContextPicker uses the Kit Popover, TabBar and Command. Command already provides a searchable Input, virtualized scroll area, keyboard cursor and confirmation callbacks. Its custom row builder renders the reference metadata; the Kit supplies hover, active-row and checked states. The picker maps Command's original section and row indices to the displayed fixture groups. Recents are frozen for each opening so multi-selection keeps rows in place. Slash commands remain composer actions.

The submitted context contains stable IDs, kind, display name, resource type, source and namespace. It has no provider binding or payload field. A future resolver must check permissions, enforce retrieval limits and redact content before using a reference. Phase 01 only reads local catalog metadata.

The app's opt-in hot-reload feature unifies an optional direct gpui-pre dependency with the backend already pinned by Kit. No application code imports a second GPUI API. The backend owns registration, render patch boundaries and window refresh. The DX CLI is a development tool outside the production dependency graph.


## Final audit decisions

The inspector uses Kit TabBar and DescriptionList. Replica segments remain domain layout because each segment represents one pod and has a corresponding textual state. Compact removable references remain single-action Buttons. The pinned Tag is passive and Attachment's removal action is a separate control. Slash suggestions retain editor focus to replace a token or stage a typed skill. The context picker uses Kit Command because it searches an independent catalog. Both brand appearances project their colors through the same Theme API. The [component inventory](../reviews/phase-01-final-audit.md) records the source call sites and alternatives.

The development launcher observes the pinned DX child's exit diagnostic as well as the server exit status. DX can outlive a crashed native child. In that case the launcher closes that server and hands control to watchexec. This behavior is confined to development scripts.
