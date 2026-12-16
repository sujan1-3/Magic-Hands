# M0 verification notes

Reviewed on 16 December 2026. Sources describe other products and APIs.
MagicHands has no performance, availability or privacy guarantees from them.

## What the reference material supports

The [14 December announcement](https://openai.com/index/meet-skydive/)
describes a macOS rollout, live screen and audio processing, annotation and
action modes and the ability to begin before speech ends. The published 17×
and 26× figures measure response speed under specific test conditions. The
roughly two versus eleven minute comparison refers to benchmark tasks.
Neither is a MagicHands target. These features do not establish a general
third-party streaming API.

The same announcement describes pre-action checks and possible retention of
flagged textual records despite no media retention. We did not establish a
public contract for an exact two-model implementation. Our two-tier design
is our own. Provider policies govern any future media sent by MagicHands.

[Current user guidance](https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac)
distinguishes Pro geography from Business Premium coverage. It describes shared
usage, metered background listening, credits, separate action and model speed
and a faster tier with a much shorter illustrative allowance. A blanket region
ban or a universal 5–25-hour entitlement is misleading. Stop and double Escape
are documented, with focus caveats. Physical input can pause work temporarily
and the reference can resume. MagicHands must wait for explicit resume.

## Market and user assumptions

The [Electron project](https://github.com/BOT-HARI-01/opendive) and
[local desktop project](https://github.com/EschatiaLabs/localdive) illustrate
different ways to combine perception and voice. Similarly named repositories
include a [Swift implementation](https://github.com/ullrai/OpenSkydive).
Names alone cannot verify a stack, license or timeline. No competitor code,
artwork or UI was imported. Claims that every alternative is alpha or that no
Android peer exists remain unverified. Avoid exclusivity claims.

Text parity, pointing while speaking, motor accessibility, transcript correction
and cost visibility are product hypotheses and design requirements. Validate
them through sandbox studies, including keyboard-only and screen-reader use.
Measure keyframe savings, latency and DSL size against JSON before claiming gains.

## Decisions informed by the checks

- [Shell](decisions/0001-shell.md) and [versions](decisions/0002-toolchains.md)
- [Windows API and OCR limits](decisions/0003-windows.md)
- [Android and Play distribution](decisions/0004-android.md)
- [Provider eligibility](decisions/0005-providers.md) and [API details](providers.md)
