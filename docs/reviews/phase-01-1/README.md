# Phase 01.1 — session management and the application surfaces

Every frame here is a Metal render of the production views, taken from the real
windows by the committed capture harness. No mock-up or image generation was
used. Reproduce them from the repository root:

```bash
cargo run --manifest-path desktop/Cargo.toml --offline --features capture -- --capture docs/reviews/phase-01-1
```

| Frame | What it shows |
| --- | --- |
| [sessions-grouped](sessions-grouped.png) | The sidebar with a pinned band above Today, the current row's `⋯` lane inside its selected surface, and the session filter |
| [sessions-light](sessions-light.png) | The same workspace in the light appearance |
| [conversation-evidence](conversation-evidence.png) | A Markdown finding with a fenced code block, and the two recorded tool calls with what each returned and how long it took |
| [conversation-turn](conversation-turn.png) | A submitted prompt on its neutral bubble, the reply it drew, and the copy and re-read actions |
| [command-palette](command-palette.png) | The palette over the workspace: session and workspace commands with their shortcuts, and every open session |
| [delete-confirmation](delete-confirmation.png) | The alert dialog naming the session and the consequence, with `Delete` as the destructive result |
| [empty-workspace](empty-workspace.png) | A workspace with no sessions, offering the one action that applies |
| [new-session](new-session.png) | A fresh session: the prompt, and the recorded investigations it can open |
| [inline-mention-draft](inline-mention-draft.png) | The selected deployment appears as a Kit token inside the editable sentence |
| [inline-mention-sent](inline-mention-sent.png) | The submitted prompt retains the reference at its original position and the inspector shows its recorded workload |
| [compact-rail](compact-rail.png) | The collapsed rail at the 800 × 480 minimum window |
| [settings-appearance](settings-appearance.png) | The settings window, its eight sections and the live appearance and layout preferences |
| [component-gallery](component-gallery.png) | The development-only gallery: tokens, typography, button variants and interaction states |

## What was reviewed

- **Hierarchy.** The sidebar is subordinate to the conversation; the finding leads, the evidence follows, and the recorded reads stay behind one disclosure.
- **Selection.** A selected row is a filled surface with stronger text, not a leading edge bar, and the trailing action lane sits inside it.
- **Restraint.** A prompt sits on a neutral surface rather than the accent fill, and the composer offers one way to attach context rather than two controls that ran the same command. Colour carries meaning only: Volt for the primary action and focus, amber for the replica that needs attention, red for the destructive result. The disclosure's completion marks are muted, because a recorded read that ran is not a verdict.
- **Copy.** The confirmation is `Delete "Checkout rollout"?` with a `Delete` button. Unavailable capabilities name what is missing and why rather than showing an empty panel.
- **States.** Empty workspace, empty session, no filter matches, loading, failed read, stopped turn and degraded readiness each have a treatment in the frames or in the interaction tests.

## Limits

- macOS on Apple Silicon only. Linux, Windows and a full VoiceOver walkthrough remain unverified.
- The native application menus are set through the platform menu bar, which a rendered frame cannot show; they were exercised by running the application.
- Every value in these frames is a local fixture. No model provider, cluster or credential is reachable from this build.
