# Klyro native workspace

A DevOps engineer should be able to read the finding, locate the replica that explains it and open the recorded read without losing a draft. The central column holds the conversation and composer. The right column holds the selected evidence. Session navigation occupies the quietest surface.

## Typography and color

Instrument Sans carries questions, answers, navigation and controls. JetBrains Mono carries identifiers, tool names and measurements. Both variable fonts ship with the native desktop and their OFL notices. Use the theme's UI and mono families so Kit and Klyro controls share the same renderer. Font data comes from the pinned [Google Fonts revision](https://github.com/google/fonts/tree/3be84ecb1cb6f259e6766badc72d86fcb28f5232/ofl).

| Role | Logical size | Treatment |
| --- | --- | --- |
| Investigation question | 26 px | Semibold, wraps in the conversation column |
| Finding and resource name | 19 px | Semibold |
| Ready / total | 24 px | Medium mono, adjacent textual state |
| Prose | 14 px | Regular, maximum reading width 596 px |
| Identifiers | 13 px | Mono, truncate narrow inspector values with access to the full name |
| Captions and utility text | 12 / 11 px | Medium captions, smaller type reserved for the compact permission and budget line |

| Role | Dark | Light |
| --- | --- | --- |
| Canvas | #09090B | #F2F2F0 |
| Sidebar / inspector | #111113 | #FFFFFF |
| Composer / raised surface | #18181B | #FAFAF9 |
| Popover | #1E1E22 | #FFFFFF |
| Primary / secondary text | #EDEDEE / #A1A1AA | #0E0E10 / #56565C |
| Control edge | #686871 | #8A8A84 |
| Volt action fill / ink on fill | #C6F24E / #0B0D05 | #C6F24E / #0B0D05 |
| Focus / selected tab rule | #C6F24E | #466300 |
| Warning text | #F5B740 | #925600 |

The palette derives from the original Klyro export. Amber identifies the replica needing attention, with a textual “Not ready” equivalent. Volt marks the primary action and keyboard focus. Success, danger, info, hover and active colors are mapped centrally in [the theme](desktop/src/ui.rs).

## Composition and interaction

- Align sidebar and workspace headers on a 48 px baseline. The sidebar is 196 px and collapses to a 56 px rail manually or below 980 px. Retain native window controls. The initial inspector is 268 px wide and resizes independently.
- Use Kit's compact control sizes, consistent outline glyphs and a 4 px spacing rhythm. Center transcript and composer on the same column, up to 736 px wide. Use the same full-width 32 px Kit button and gutter for New session and session rows in both sidebar modes. Use the 4 px theme radius for small controls and a 10 px outer radius for the composer.
- Keep an authored question with its conclusion and evidence action. Disclose tool details below. Scope expanded state to the session. Opening and closing must update both visual content and the accessibility tree.
- Group a submitted prompt, its skills and context together. Keep the agent's reply on the reading axis. Reserve the spinner and Stop action for an active simulated turn.
- Place the context trigger and removable references along the composer's upper edge, so the picker opens over the transcript and leaves the editor visible. Keep search, keyboard selection and multiple selections in one Kit popover. Separate local model settings from editing actions with one internal rule.
- Show the inspector when there is a readable snapshot. Preserve the width of textual readiness states as identifiers shrink. An empty workspace offers session creation. An empty session offers the editor.
- Use Kit focus, hover, press, disabled and tooltip behavior. Keep the tool disclosure immediate so hidden actions leave keyboard navigation. Reuse the theme and trusted native primitives for future generated surfaces.

[Phase 01.1 review and native frames](docs/reviews/phase-01-design-excellence.md)
