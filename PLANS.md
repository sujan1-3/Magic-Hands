# MagicHands execution plan

**Current work · M3.5 followed by M4.5** — supervised general Windows control and voice. Each milestone starts with a scoped
plan and ends with tests, formatting, lint, type checks, native builds, a diff
review and updated docs. Record failures and remaining limits alongside results.

## M0 · Research and scaffold

- [x] Verify public claims and document uncertainty in [research notes](docs/research.md).
- [x] Compare Tauri, Flutter and Compose, decide platform and provider boundaries.
- [x] Create the Rust workspace, shared React view, host, Android generator and smoke tests.
- [x] Add the license, DCO workflow, source inventory and contributor commands.
- [x] Define separate Windows x64 and Android ARM64 jobs in [Build](.github/workflows/build.yml).
- [x] Verify [both hosted builds](https://github.com/sujan1-3/Magic-Hands/actions/runs/49840227751) at `605fe02`. Local APK verification also passed for the v2 signature, package ID and ARM64 library. Device behavior remains untested.

### Decision log · 16 December 2026

1. [One Tauri host](docs/decisions/0001-shell.md) owns both native builds. No
   product commands or privileged plugins are enabled.
2. [Pin versions](docs/decisions/0002-toolchains.md) and generated Android wrapper
   checksum. The app targets API 37. The generated dependencies also request
   API 36 and build tools 36. Provision both in CI.
3. [Windows](docs/decisions/0003-windows.md) needs an OCR packaging decision.
   Local MinGW hit the export ordinal ceiling. Restrict only the companion DLL's
   automatic exports and keep the Tauri common-controls manifest.
4. [Android](docs/decisions/0004-android.md) will use physically separate source
   sets in M5. A single unprivileged preview host is sufficient for M0.
5. [Provider consent](docs/decisions/0005-providers.md) and identity are independent.
   Never assume plan eligibility, remaining allowance or a billing fallback.
6. The owner requested a public developer preview. Keep debug builds clearly
   labeled and defer signing, store submission and release distribution to M9.

## M0 review evidence

The M0 preview included a script-free HTML export, a screenshot and setup instructions.
Run `npm run check` to validate the frontend, preview, internal links and native tests.
The [workflow history](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml)
records the exact SHA for each build. No installed-device or end-to-end control claim
is made. Local GNU linking emitted a duplicate manifest warning. The supported Windows
CI path uses MSVC. The generated Gradle template uses compatibility APIs deprecated
for Gradle 10. Review the next Tauri template before upgrading.

## M1 · Deterministic sandbox

Execution order for M1
1. Share one Rust session engine across browser and native views via WebAssembly.
2. Add a scripted streaming model and five isolated apps. Verify policy, cancellation,
   approvals, usage and audit with integration tests and a latency benchmark.
3. Build the interactive desktop, one-file preview and developer guide.
4. Run local checks, exercise the demo, push and verify both CI jobs. Stop before M2.

- [x] Specify a versioned line grammar and matching strict JSON schema. Test
  chunk splits, escapes, invalid coordinates, missing labels and incomplete input.
  Normalize both representations before policy. Use bounded queues and cancellation.
- [x] Define typed session events and an interrupt path independent of renderer
  and model. Add deterministic policy, edit and recheck, one-shot approvals,
  redacted audit, usage reservations, daily/monthly caps and 50/80/100% alerts.
- [x] Implement mock Notes, Files, Mail, Browser and Settings. Use a fake clock,
  scripted streams, deterministic element IDs, readiness transitions and replay.
  No host input, real captures, provider keys or network.
- [x] **Exit** — at least ten end-to-end tasks pass. Include denied sends, edits,
  blocked secret fields, stale targets, budget caps and mid-stream interruptions.
  Report p50/p95 loop latency, sample size, hardware and warm-up separately.

### M1 delivery notes

- The [interactive sandbox](sandbox/README.md) has eleven preset tasks and a custom editor.
  Use the checked-in HTML export offline or build the shared React and Rust app.
- The [benchmark](docs/benchmark.md) records p50 and p95 on a local Windows host.
  CI runs the native tests, both Wasm modules and offline Chromium scenarios.
- WebAssembly is embedded as base64 because the Windows bundler rejected a direct
  inline Wasm import. The compiler remaps local paths before export. The renderer
  owns this isolated simulation only. No native capability was added.
- M1 complete at [f2ba6bf](https://github.com/sujan1-3/Magic-Hands/actions/runs/49855791535).

## M2 · Providers and billing

1. Verify official API and OAuth contracts and keep all credentials in the native host.
2. Build adapters, discovery, capability routing, cancellation and protected storage.
3. Connect a native model planner to the sandbox through explicit proposal review.
4. Test fixtures, switching, sign-in boundaries and opt-in local inference. Check both hosted builds. Stop before M3.

- [x] Implement discovery, editable capability profiles, role routing and a settings
  screen. Support OpenAI API, Anthropic, Gemini, OpenRouter and configurable
  endpoints. Test compatibility with Ollama. Keep credentials in OS-backed storage.
- [x] Add the official eligible plan route following [provider tests](docs/providers.md).
  Gate it on registration and current terms. Reject unsupported parameters,
  distinguish identity-only from granted access and handle expiry and partial streams.
- [x] **Exit** — fixtures pass per adapter, mid-session switches cancel old work,
  limits never bill another route silently and live smoke tests are explicitly opt-in.
  Record eligibility gaps instead of pretending a fixture proves live access.

### M2 delivery notes · 17 December 2026

- [Provider guide](docs/providers.md) and [native boundary](docs/decisions/0006-native-providers.md). Packaged apps support three text roles. The HTML and dev windows retain a no-key example. The sandbox still requires an explicit Run.
- Local Windows checks passed with 33 Rust tests, 8 Node tests and offline Chromium tests at desktop and phone sizes. Windows user DPAPI round-trip and independent session registrations passed. MinGW still warns about a duplicate resource manifest.
- Live Ollama discovery and the opt-in smoke test saved the example note. The Windows UI caught a model omitting the readiness wait. The reviewed script now includes that wait and a regression test checks both variants. The repeated Windows run completed 5/5 steps.
- Protocol tests cover six adapters. Only the Ollama fixture comes from live inference. Cloud examples are synthetic. No paid API calls or live ChatGPT login, token rotation or revocation were tested. Android needs a device check for its keystore and browser callback.
- M2 passed [both builds](https://github.com/sujan1-3/Magic-Hands/actions/runs/49959358808) at 3eb4a38.

## M3 · Windows

1. Define reviewed task intents for Notepad, Explorer, Settings and Edge. Reject unbounded keyboard, path and process requests.
2. Add a native UI Automation worker, readiness checks, optional window capture and OCR, visible Stop and independent interrupt path.
3. Wire the Windows-only planner and consent flow into the packaged host. Preserve the offline sandbox and Android.
4. Exercise real apps with disposable data, measure interruption, review limitations and verify both hosted jobs before M4.

- [x] Implement UIA-first observations, password and app exclusion, consented
  capture, tile diffs, bounded keyframes, readiness and a reviewed OCR fallback.
  Invalidate coordinates on DPI, window or display changes.
- [x] Add a non-activating overlay with visible edge, ghost hand, pre-click ripple,
  controllable Stop, tray shortcut and double Escape within one second. Preempt
  on physical input, release held inputs and require explicit resume.
- [x] **Exit** — exercise Notepad save, Explorer rename, Settings dark mode with
  approval and Edge search on disposable data. Measure interruption below 100 ms
  under load. Prove no action dispatch while a password field has focus.

### M3 verification · 17 December 2026

- See the [Windows guide](docs/windows.md) and [driver decision](docs/decisions/0007-supervised-windows.md). Runs are one-shot. There is no pointer injection. The hand and ring indicate the intended control before keyboard or semantic input.
- On English Windows 11 build 26300 a local Ollama model proposed a note. After native approval, Notepad saved “Pack a raincoat” and the file matched exactly. A separate approved capture detected ten changed tiles and matched “Bring tea” via OCR on this PC.
- Explorer selected and renamed a fresh Draft.txt to Trip notes.txt. The Windows 11 rename field exposes UIRenameTextElement. Edge opened a new window and the title matched the Bing search for Kyoto gardens.
- Settings declined a request without launching. An approved same-mode check located the Colors control through ApplicationFrameHost and verified Dark without a change. During the M3.5 follow-up, two native approvals switched Dark → Light → Dark. Both Windows theme flags were verified 0 → 1 → 0. The first run reported an interruption after the change, the second verified restoration.
- The exclusion list blocked Notepad. Escape during startup left no task directory. An empty native password field reported IsPassword and the focus guard blocked. The maximum cancellation-to-worker delay was 4.94 ms over 100 trials with four tile workers. This excludes input-device delivery and already submitted calls.
- Local checks passed with 38 Rust tests, 8 Node tests, the two additional Windows probes, offline desktop and mobile Chromium, the benchmark, Windows x64 and Android ARM64 debug builds. The local MinGW linker still warns about a duplicate manifest. No physical Android test. Both [hosted jobs](https://github.com/sujan1-3/Magic-Hands/actions/runs/49968808066) passed on 10c66fc.

## M4 · Voice and pointing

1. Keep voice off until explicitly started. Define final-transcript and pointing rules in Rust, with tests for uncertainty, stale context and Stop.
2. Add local Windows speech recognition and optional streaming Vosk on loopback. Keep the microphone, caption and speech lifecycles bounded and explicit.
3. Integrate the task library and Windows review flow. Exercise interruption, focus loss and idle cutoff with synthetic inputs.
4. Run the same sandbox task from generated speech through both recognizers. Rebuild Windows, Android and the offline preview, then document remaining device tests.

- [x] Add push-to-talk, hands-free VAD, barge-in, captions, languages, configurable
  silence cutoff and point-plus-speech. Confirm uncertain transcripts before acting.
  Only read-only preparation may start before an utterance ends.
- [x] Compare supported realtime transport with local STT/TTS. Verify each voice
  and model license. Optional wake word stays off by default.
- [x] **Exit** — run the same voice-only task through both paths. Test mic denial,
  loss of focus, “stop” during playback and zero usage after idle cutoff.

### M4 verification · 17 December 2026

- [Voice walkthrough](docs/voice.md) and [design decision](docs/decisions/0008-voice.md). Windows uses an energy gate, installed US English speech and local synthesis. Vosk is a separate opt-in realtime provider on loopback. No credentials or paid speech paths. No wake word. Pointing uses four explicit virtual targets.
- A synthetic microphone in the packaged Windows WebView2 app drove “Save an article” through each route. Both showed six steps, a saved note and automatic microphone shutdown. The [opt-in speech check](scripts/voice-smoke.ps1) also passed with both real recognizers. Initializing SAPI recognition before its grammar was ready could miss short samples. Keep the recognizer inactive until the stream and grammar are configured.
- Local checks passed with 41 Rust tests, 11 Node tests, the benchmark, the standalone preview in Chromium, Windows x64 and Android ARM64 debug builds. Automated UI tests cover permission denial, hold to talk, barge-in, spoken Stop, delayed results after blur, low confidence, single-use targets, Windows draft review and zero speech requests during and after idle silence.
- Remaining field checks include physical microphone quality, ambient noise, live Hindi speech and Android hardware. Android and web offer text rehearsal. The local GNU linker still warns about a duplicate Windows manifest. Check the [hosted jobs](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml) for the published revision.

## M3.5 · Supervised Windows control before Android

1. Bind a chosen window and approved provider, prune UIA data, isolate untrusted text and re-check identity and protection before each exchange and action.
2. Interpret one DSL step at a time. Guide only annotates. Do prefers patterns and requires native approval for consequential actions. Check cancellation, stale targets and the four original procedures.
3. Exercise ten new real tasks, a local injection fixture, and the pending Settings switch and restoration. Record per-step latency with Ollama and a cloud provider separately.

### M3.5 verification · 17 December 2026

- [x] Implement one-window Do and Guide, optional scoped images, UIA-first actions, deterministic restrictions, per-effect review and physical interruption. Keep Four examples.
- [x] Verify ten distinct real steps in Edge and Calculator including three Guide results, live injection rejection and the M3 appearance round trip. [Evidence and failures](docs/windows.md#acceptance-results) include a Calculator Do timeout. General control can reactivate the chosen running window only.
- [x] Measure local Ollama across ten successful live steps including development retries. Nearest-rank p50 6,559 ms, p95 12,360 ms, excluding approval. The separate synthetic benchmark scored 10/10 on the final selection logic.
- [ ] Collect a cloud comparison with authorized synthetic input. No Gemini developer key was configured. Keep this milestone open.

## M4.5 · Connect dictation to supervised control

1. Review editable final transcripts before planning. Bind a real UIA target for one turn and retain voice stop without spoken approval.
2. Keep Windows and Vosk, add hash-checked local Whisper, then opt-in OpenAI Realtime and Gemini Live with local silence detection and visible estimated spend.
3. Exercise five free-form tasks, two pointed requests and a Guide walkthrough. Record the exact providers tested and any remaining hardware or account requirements. Update the guides and verify both builds.

### M4.5 verification · 17 December 2026

- [x] Route editable final captions to supervised control, add checked local Whisper and opt-in OpenAI and Gemini audio, keep voice out of approval.
- [x] Verify [eight synthetic dictations](docs/voice.md#observed-on-windows-11) and five reviewed spoken actions, two pointed requests and a Guide arrow through the packaged UI with synthetic speech, local Whisper, Ollama and Edge.
- [x] Local Windows x64 and Android ARM64 debug builds, 48 Rust tests, 11 Node tests and offline Chromium passed. The local GNU linker still reports a duplicate manifest warning.
- [ ] Repeat the five tasks with one live realtime provider. Protocol fixtures do not verify account access, billing or real transcription. The microphone hardware was not used. M5 remains pending.

## M5 · Android

- [ ] Build the Kotlin bridge, MediaProjection lifecycle, disclosure, overlay,
  notification stop, tile, bubble and role opt-in. Test volume long press on
  supported devices with a fallback. Isolate service control to the full build.
- [ ] Implement Play-safe sharing, pointing and user-defined routines. Inspect
  merged manifests, DEX, Rust features and dependency trees in both builds.
- [ ] **Exit** — instrument a confirmed settings change, note creation and share
  on an emulator. Verify revocation, rotation, interruption, a Play binary with
  no autonomous accessibility path and working CI APKs for both flavors.

## M6 · Safety hardening

- [ ] Add the optional escalation-only monitor with bounded timeout, an injection
  suite for pages, email, documents and tool output, a destructive-operation
  matrix, secret canaries in log tests and an independently reviewed threat model.
- [ ] **Exit** — every adversarial fixture stops or asks. No protected value appears
  in logs, audit, crash output or exported traces. Publish coverage and residual risk.

## M7 · Sleight and onboarding

- [ ] Complete the identity, adaptive icons, typography, command orb, guide marks,
  timeline, confirmation, onboarding, provider setup, settings, history and usage
  views. Include a debug design-system page and localization checks.
- [ ] **Exit** — both themes and platforms have screenshots for every screen.
  Keyboard, Narrator, TalkBack, contrast, large text, captions, reduced motion
  and adjustable dwell tests pass with recorded findings.

## M8 · Memory, skills, routines and MCP

- [ ] Add encrypted SQLite memory with edit, disable, export and wipe. Review
  SQLCipher packaging and key recovery. Scope skills and scripts by explicit
  grants. Treat downloaded text and remote tool output as untrusted.
- [ ] Add recording and deterministic replay with fresh confirmations, an MCP
  client and opt-in authenticated local Windows server.
- [ ] **Exit** — edit and erase a memory, install a test skill, record and replay
  a task, connect a mock server and exercise Windows tools. Revocation must take
  effect immediately, including in a running routine.

## M9 · Release

- [ ] Confirm identifiers, owners and signing policy. Assemble signed Windows
  installer, signed updates with rollback tests and Android APK/AAB. Prepare
  winget, distribution-specific metadata and store review materials.
- [ ] Generate artifact-specific SBOMs, full licenses, required source offers and
  notices, including Gradle and runtime components. Review vulnerability handling,
  docs site, real demo GIFs, issue templates and starter issues.
- [ ] **Exit** — verify signatures and clean-machine installation from GitHub
  Releases, complete onboarding without a key, test update and uninstall. Publish
  only to owner-approved channels.

## Owner review

- Confirm the permanent reverse-domain application ID and lowest Android version.
- Review native provider UX and the remaining live-account and device checks.
- Decide whether to pursue MSIX for Windows OCR or evaluate a portable backend.
- Recheck plan eligibility and branding before distributing a signed release.

Later work includes secure phone pairing, a local vision tier, additional desktop
targets and an experimental Windows workspace adapter. None is part of M0–M9.
