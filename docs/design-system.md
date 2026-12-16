# Sleight

The current [theme](../apps/ui/src/theme.css) and [preview mark](../apps/ui/public/mark.svg)
support light and dark themes. The sandbox pairs visible text with state colors,
uses native buttons and a modal audit dialog, and respects reduced motion.
The full design system is scheduled for M7.

| Role | Light | Dark |
| --- | --- | --- |
| Surface | #F7F7FA | #0E0F13 |
| Text | #19172A | #F7F7FA |
| Supporting text | #58546B | #B4B1C4 |
| Interactive text | #5732C2 | #B8A6FF |

Use Inter locally, caption 0.875rem, body 1rem and a fluid title from 2rem to
3.75rem. Introduce JetBrains Mono with the log viewer and retain its license.
Reserve violet for acting, amber for confirmation, red for blocked or stopped
and gray for paused. Pair every state with text or an icon. Verify contrast in
both themes and forced colors before adopting new combinations.

Upcoming surfaces include the command bar and transcript, pre-click ripple,
annotation layer, timeline, review card, dashboards, onboarding and settings.
Use native overlay primitives where focus or hit testing matters. Keep motion
within 120–240 ms and support reduced motion. Validate large text, captions,
full keyboard access, Narrator and TalkBack. English strings live separately
from the view to support Hindi and other languages later.
