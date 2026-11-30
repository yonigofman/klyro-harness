# Klyro visual direction

Provisional tokens from the design discussion; reconcile with the original design export before shipping.

- Volt accent: #C6F24E
- Canvas: #09090B; surface: #111113; raised: #18181B; overlay: #1E1E22
- Text: #EDEDEE; secondary: #A1A1AA; muted: #84848E
- Success: #3DD68C; warning: #F5B740; danger: #FF7A6B; info: #7CB7FF
- Instrument Sans for UI, condensed display where appropriate, JetBrains Mono for technical content.
- 4px spacing grid, restrained motion, compact native controls, keyboard navigation.
- Avoid decorative gradients, generic AI sparkles, nested cards and gratuitous pills.
- Generated and static interfaces share semantic tokens and component primitives. Do not let models choose arbitrary styling.
- Light theme and contrast validation remain to be implemented.

## Component implementation

Use GPUI Kit's styled components as the default and map Klyro semantic tokens into its theme system. Keep Klyro's existing visual identity, not the library demo appearance. Reuse the same themed component foundation for static and generative UI. Prefer composition and theme customization over reimplementing standard widget behavior.
