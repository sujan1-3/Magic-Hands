# Architecture

## What runs now

`apps/ui/src/main.tsx` renders [Shell](../apps/ui/src/Shell.tsx). Browser development
uses loopback and Vite. Native builds embed the same static assets in the Tauri
host. [main.rs](../apps/desktop/src/main.rs) calls the shared [Rust entry
point](../apps/desktop/src/lib.rs). Android loads the same entry via Tauri's
mobile macro. The packaged app also exposes [two native commands](../apps/desktop/src/providers.rs) for model requests and cancellation. They connect [model settings](../apps/ui/src/Providers.tsx) to the [Rust adapters](../crates/providers/src/lib.rs) and [protected storage](../apps/desktop/src/vault.rs). A text response reaches the script editor only after validation and review. Execution requires a separate Run. See [the native provider decision](decisions/0006-native-providers.md).

[The core](../crates/core/src/lib.rs) owns a single session and runs both natively
in tests and via an [import-free Wasm bridge](../crates/sandbox-web/src/lib.rs).
The embedded module exchanges bounded UTF-8 requests with [the UI](../apps/ui/src/engine.ts).
A session holds at most one streamed action or pending proposal. Each tick parses,
checks or commits a candidate against the virtual desktop revision. An interrupt
increments the epoch independently of the bounded event history. Old ticks and
review tickets cannot authorize subsequent work. Rust checks a staged copy before
replacing the desktop. The UI exposes the latest 256 redacted events.

[The scripted provider](../crates/core/src/provider.rs) selects templates by word
overlap. A fixed virtual clock and stable IDs make runs reproducible. A script
can change only the five mock apps. See [the Windows driver decision](decisions/0007-supervised-windows.md) for the independent device path. See [the sandbox reference](../sandbox/README.md).

## Packaged Windows builds

[Windows tasks](../apps/ui/src/WindowsTasks.tsx) accepts an example, a manual edit or a validated model proposal. The packaged Windows host exposes two additional commands for execution and cancellation. The worker reparses [one intent](../crates/core/src/windows_task.rs), requests native approval and runs a [fixed procedure](../crates/platform-win/src/desktop.rs) with independent stop controls. [Try the four procedures](windows.md).

[Voice](voice.md) captures mono frames with an AudioWorklet. The [listener](../apps/ui/src/speech.ts) gates audio, cancels stale turns and closes the microphone. The [native speech bridge](../apps/desktop/src/voice.rs) accepts a bounded utterance for Windows speech or streams to one loopback Vosk server. The [Rust command matcher](../crates/core/src/voice.rs) handles final transcripts and single-use targets. Only a fixed sandbox task can run hands-free. A Windows proposal goes to the same review flow as manual input.

## Future contracts for broader device control

```mermaid
flowchart LR
  View[Shared view] -->|Intent| Session[Session owner]
  Session -->|Redacted context| Model[Provider]
  Model -->|Partial events| Parse[Parser]
  Parse -->|Complete proposal| Policy[Policy]
  Policy -->|Review| View
  Policy -->|Single-use approval| Driver[Platform driver]
  Driver -->|Fresh observation| Session
  Input[Physical input or Stop] -->|Cancel and release| Driver
  Input -->|Invalidate session epoch| Session
```

| Contract | Ownership and invariants |
| --- | --- |
| Session | Own mode, budgets, observation revision and a monotonic cancellation epoch. One owner serializes decisions. |
| ModelProvider | List models, return capabilities, stream typed deltas, tool proposals, usage and terminal errors. An unsupported realtime path returns unavailable. Cancellation aborts transport. |
| PlatformDriver | Deliver pruned tree, in-memory keyframes, visible overlay and physical-input events. Only a checked, unexpired proposal can reach execution. |
| Observation | Bind target IDs to snapshot revision, foreground window and coordinates. Expire on focus, geometry or privacy changes. Never include protected content. |
| SessionEvent | Include version, session, sequence, monotonic time and typed payload. UI and tests subscribe to the same sequence. Durable audit receives a redacted projection only. |
| Approval | Bind to exact intent, payload, target, revision and epoch. Editing requires another policy pass. Changes and interrupts invalidate outstanding grants. |

Separate the interrupt channel from the bounded event stream. Never wait for a
renderer, disk or provider callback to stop. Drop expendable frame updates under
pressure. Losing a mandatory policy or stop event requires a pause.

A local gate should measure tile changes and readiness before sending observations.
Start with first frame, change threshold and timed heartbeat. Benchmark against
sending every frame. Verify after dispatch and allow one alternative only for a
safe, idempotent step. For an uncertain send or deletion, ask without retry.

The current implementation is a [sandbox](../sandbox/README.md). See
[the plan](../PLANS.md) for device-specific gates and
[the shell decision](decisions/0001-shell.md) for alternatives.
