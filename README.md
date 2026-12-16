# MagicHands

[![Windows and Android builds](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml)
[![Apache 2.0](https://img.shields.io/badge/license-Apache_2.0-7758df)](LICENSE)

**An open-source assistant for Windows and Android, starting with a shared offline shell.**

Imagine asking “Where do I export this file?” and seeing a pointer on the right
menu. You could follow the hint yourself, or ask the assistant to take the next
step while you watch. That’s the experience we’re building.

**Milestone 0 is ready to try.** The preview renders the same screen in a browser,
a Windows app and an Android APK. It has no AI connection, voice input, screen
capture or device control. You need no account, API key or special permissions
to try the web preview.

[Download the offline preview](https://github.com/sujan1-3/Magic-Hands/raw/refs/heads/main/docs/preview.html) · [Build from source](#run-from-source) · [Contribute](CONTRIBUTING.md) · [Roadmap](PLANS.md)

![MagicHands M0 in dark mode, showing the offline status and expandable build details](docs/preview.png)

## Try it without installing anything

1. Save the [single HTML file](https://github.com/sujan1-3/Magic-Hands/raw/refs/heads/main/docs/preview.html) and open it in a browser. If GitHub shows source, use **Download raw file** on [the file page](docs/preview.html).
2. Look for **Offline**. Press Tab and Enter on **What can this build do?** to expand the disclosure.
3. Try light and dark mode, narrow the window or zoom to 200%. [Report a layout or accessibility problem](https://github.com/sujan1-3/Magic-Hands/issues/new/choose) with your browser, screen size and steps.

The preview is generated from the React view. It contains embedded artwork,
styles and font data, and runs without JavaScript. Delete the file to remove it.

## Run from source

Install [Git](https://git-scm.com/downloads) and [Node.js 26 LTS](https://nodejs.org/en/download) with npm.
Run these commands in PowerShell or a terminal.

```sh
git clone https://github.com/sujan1-3/Magic-Hands.git
cd Magic-Hands
npm ci
npm run dev
```

Open [the local preview](http://127.0.0.1:1420) and leave the terminal running.
Edit [the English copy](apps/ui/src/en.ts) and save to see the new text.
Press Ctrl+C to stop. The browser path needs no Rust or Android SDK.

| I want to… | Start here |
| --- | --- |
| Try a native build | Open a successful [main build](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml?query=branch%3Amain) and scroll to **Artifacts**. [How to launch](docs/getting-started.md#try-a-ci-build) |
| Build for Windows | Install the [Windows tools](docs/getting-started.md#windows-x64) and run `npm run desktop:build`. |
| Build for Android | Set up the [Android tools](docs/getting-started.md#android-arm64), then run `npm run android:init` and `npm run android:build`. |
| Check a UI change | Run `npm run preview:export`, `npm run lint:ui`, `npm run test:ui` and `npm run build`. |
| Check the whole workspace | Run `npm run check` with the [native prerequisites](docs/getting-started.md) installed. |
| Understand a failed build | See [troubleshooting](docs/getting-started.md#troubleshooting) and [the workflow](.github/workflows/build.yml). |

## Where you can help

- **Accessibility** — report how the disclosure reads in Narrator or TalkBack, or test keyboard focus in high contrast.
- **Android** — try a local ARM64 build and document your Android version, WebView version and whether the layout survives rotation.
- **Rust and testing** — review the [session contracts](docs/architecture.md) and suggest a reproducible sandbox task where an assistant should pause.
- **Documentation** — run the setup steps on a clean machine and submit the first missing instruction.

Read [the contribution guide](CONTRIBUTING.md) for test commands, issue templates
and sign-off instructions. Start small. A reproducible report is useful even
without a patch.

## What comes next

| Stage | Planned outcome |
| --- | --- |
| M1 | A deterministic virtual desktop with mock apps, a scripted model, confirmations and interruption tests |
| M2–M5 | Provider adapters, Windows guidance and actions, voice, then Android integration |
| M6–M8 | Adversarial tests, accessible onboarding, editable memory, routines and MCP |
| M9 | Signed releases, updates and clean-install verification |

The [full plan](PLANS.md) lists acceptance tests for each stage. The goal is
to support local models and official provider APIs while keeping control visible.
[Provider constraints](docs/providers.md) and [Android distribution rules](docs/decisions/0004-android.md)
shape what each future build can offer.

[Architecture](docs/architecture.md) · [Design](docs/design-system.md) · [Safety](docs/safety.md) · [Privacy](docs/privacy.md) · [Research](docs/research.md) · [Security](SECURITY.md)

MagicHands is independent and is not affiliated with OpenAI.
Licensed under [Apache-2.0](LICENSE). See the [third-party notices](THIRD_PARTY_NOTICES)
and [source SBOM](docs/sbom.cdx.json).
