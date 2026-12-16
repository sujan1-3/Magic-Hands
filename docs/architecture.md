# Architecture

## What runs now

`apps/ui/src/main.tsx` renders [Shell](../apps/ui/src/Shell.tsx). Browser development
uses loopback and Vite. Native builds embed the same static assets in the Tauri
host. [main.rs](../apps/desktop/src/main.rs) calls the shared [Rust entry
point](../apps/desktop/src/lib.rs). Android loads the same entry via Tauri's
mobile macro. No IPC commands, action executors, background services or AI clients
are registered. The empty crates establish ownership boundaries.

## Proposed contracts for M1 and later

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

The first implementation is a [sandbox](../sandbox/README.md). See
[the plan](../PLANS.md) for device-specific gates and
[the shell decision](decisions/0001-shell.md) for alternatives.
