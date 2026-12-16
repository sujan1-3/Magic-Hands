# MagicHands

[![Windows and Android builds](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml)
[![Apache 2.0](https://img.shields.io/badge/license-Apache_2.0-7758df)](LICENSE)

**Watch an agent work across five virtual apps. Interrupt a task, edit a draft
or deny an action before it happens.**

[**Download the interactive sandbox**](https://github.com/sujan1-3/Magic-Hands/raw/refs/heads/main/docs/preview.html) · [Write a script](sandbox/README.md#write-a-custom-task) · [Build from source](#run-from-source) · [Contribute](CONTRIBUTING.md)

Open the downloaded HTML file in a current browser. Everything runs locally,
including the Rust engine compiled to WebAssembly. No installation, account,
API key or internet connection is needed after download. If GitHub shows
source, choose **Download raw file** on [the file page](docs/preview.html).

![MagicHands sandbox showing the task library, a Kyoto article in the virtual browser and the activity panel](docs/preview.png)

## Your first minute

1. Choose **Save an article** and click **Run task**. Watch the agent copy travel tips, switch to Notes and save them. Check both tabs after the run.
2. Type **email Dana** into **Describe a task** and press Enter. Run the suggestion. Select **Edit**, change the draft, then **Check edit**. Try **Approve once** or **Deny**. Nothing leaves the virtual mailbox.
3. Run **Try a protected field** to see a blocked action. Press **Reset** to restore the initial state.
4. Choose **Custom script** and modify the sample. See the [task guide](sandbox/README.md) for every command, target, budget and interruption control.

**Milestone 1 uses a scripted model.** A local text matcher suggests one of
eleven task templates or a custom script. You choose when to run it. The agent
changes in-memory apps, checks the result and reports what happened. Live model
providers, voice, screen capture and real device control are future work.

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
