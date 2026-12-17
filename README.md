# MagicHands

[![Windows and Android builds](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml)
[![Apache 2.0](https://img.shields.io/badge/license-Apache_2.0-7758df)](LICENSE)

**Ask MagicHands to show you a control or step through a task in a Windows app.** Type a request or dictate it, review the target, then approve each change in a native dialog. You can also experiment offline in five virtual apps.

[**Try voice**](docs/voice.md) · [**Try Windows tasks**](docs/windows.md) · [**Try a live model**](docs/providers.md) · [Windows and Android builds](docs/getting-started.md#try-a-ci-build) · [Model adapters](crates/providers/src/adapter.rs)

[**Download the interactive sandbox**](https://github.com/sujan1-3/Magic-Hands/raw/refs/heads/main/docs/preview.html) · [Write a script](sandbox/README.md#write-a-custom-task) · [Build from source](#run-from-source) · [Contribute](CONTRIBUTING.md)

Open the downloaded HTML file in a current browser. Everything runs locally,
including the Rust engine compiled to WebAssembly. No installation, account,
API key or internet connection is needed after download. If GitHub shows
source, choose **Download raw file** on [the file page](docs/preview.html).

![MagicHands sandbox showing the task library, a Kyoto article in the virtual browser and the activity panel](docs/preview.png)

## Try supervised Windows control

Use the [Windows x64 developer build](docs/getting-started.md#try-a-ci-build) on a test desktop. This preview needs an interactive Windows 11 session. [Read the validation results](docs/windows.md#acceptance-results) before trying it.

1. Open the [practice worksheet](tests/fixtures/worksheet.html) locally in a clean browser window. In MagicHands, open **Models**, select a [planner](docs/providers.md) such as local Ollama and **Save profile for planner**.
2. Choose **Windows tasks → Guide**. Ask “Show me the Season field”. Select **Pick window** and switch to the worksheet within five seconds.
3. Return to MagicHands, check the destination, enable sharing of control names and choose **Review Guide session**. Read the native prompt, switch back to the worksheet and keep your hands still. Guide draws on an overlay. Any physical input during execution stops it.
4. To try **Do**, start a fresh selection and ask “Enter Spring in the Season field”. Check the exact control and replacement text before approving. Screenshots are off by default. See [Windows instructions and limits](docs/windows.md).

![Guide with a sample voice request, one selected control and a local planner](docs/control.png)

**No model yet?** Open **Windows tasks → Four examples → Notepad → Review & run** to write a new test note. Check the native prompt first. This example creates a real file.

## Try voice

In **Voice**, hold **Hold to talk** and say “Show me the search box”. Release, edit the final caption and choose **Guide → Review request**. Choose the target in Windows tasks. To ask about a specific control, start with **Point in 5s** and hover it in the other app before you speak.

[Set up local Whisper, Windows speech, Vosk or optional realtime audio](docs/voice.md). Voice cannot approve actions. The Android and HTML previews offer typed sandbox rehearsal only.

## Your first minute in the sandbox

1. Choose **Save an article** and click **Run task**. Watch the agent copy travel tips, switch to Notes and save them. Check both tabs after the run.
2. Type **email Dana** into **Describe a task** and press Enter. Run the suggestion. Select **Edit**, change the draft, then **Check edit**. Try **Approve once** or **Deny**. Nothing leaves the virtual mailbox.
3. Run **Try a protected field** to see a blocked action. Press **Reset** to restore the initial state.
4. Choose **Custom script** and modify the sample. See the [task guide](sandbox/README.md) for every command, target, budget and interruption control.

## Use a model in the native app

1. [Download a debug build](docs/getting-started.md#try-a-ci-build) or build from source. With [Ollama](https://ollama.com/) running and a text model installed, open **Models → Discover models**. The default endpoint is `http://127.0.0.1:11434/v1`.
2. Select a model and try the prefilled **Bring tea** task. Review the destination, check **Send this text**, then choose **Generate plan**.
3. Read the proposal and usage. Choose **Load into sandbox → Run task**. Verify the saved note in Notes. Try another request or change the provider without restarting.

The native app also supports OpenAI API, Anthropic, Gemini, OpenRouter, compatible servers and an optional ChatGPT plan preview for eligible accounts. Hosted services may charge you. Read the [provider guide](docs/providers.md) for setup, credential removal, estimated budgets, role profiles and test coverage.

The HTML preview and dev server run offline scripts. Choose **Models → Load sample into editor** to try a model-shaped response without a connection. The library search matches eleven templates locally on all platforms. Sandbox actions remain in memory. Device actions are available only under **Windows tasks** in packaged Windows builds.

## Run from source

Install [Git](https://git-scm.com/downloads), [Node.js 26 LTS](https://nodejs.org/en/download),
[rustup](https://rustup.rs/) and a native Rust linker. On Windows use the
[MSVC prerequisites](docs/getting-started.md#windows-x64). Run each command from a terminal.

```sh
git clone https://github.com/sujan1-3/Magic-Hands.git
cd Magic-Hands
rustup target add wasm32-unknown-unknown
npm ci
npm run dev
```

Open [the local sandbox](http://127.0.0.1:1420). Edit the React view for live
updates. Restart the command after Rust changes. Press Ctrl+C to stop.

| Goal | Where to start |
| --- | --- |
| Try a native build | [Download the latest successful debug artifacts](docs/getting-started.md#try-a-ci-build) |
| Build for Windows x64 | [Windows setup](docs/getting-started.md#windows-x64) and `npm run desktop:build` |
| Build for Android ARM64 | [Android setup](docs/getting-started.md#android-arm64), `npm run android:init`, then `npm run android:build` |
| Test the engine | `cargo test --locked -p magichands-core` and `npm run benchmark` |
| Regenerate the standalone file | `npm run preview:export` then `npm run preview:check` |
| Check a change | [Contributor checks](CONTRIBUTING.md#local-checks) and `npm run check` |
| Understand a failed build | [Troubleshooting](docs/getting-started.md#troubleshooting) and [CI workflow](.github/workflows/build.yml) |

## Help build the next task

Start with the [scripted provider](crates/core/src/provider.rs), [desktop controls](crates/core/src/desktop.rs)
and [task tests](crates/core/tests/tasks.rs). Try a new approval scenario,
test the keyboard flow with a screen reader or [suggest a task](https://github.com/sujan1-3/Magic-Hands/issues/new/choose).
Use synthetic data. The audit is redacted, but a screenshot can still show what you typed.

[Architecture](docs/architecture.md) · [Benchmarks](docs/benchmark.md) · [Roadmap](PLANS.md) · [Providers](docs/providers.md) · [Design](docs/design-system.md) · [Safety](docs/safety.md) · [Privacy](docs/privacy.md) · [Security](SECURITY.md)

MagicHands is an independent open-source project for Windows and Android.
Licensed under [Apache-2.0](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES) and the [source inventory](docs/sbom.cdx.json).
