# Run an agent inside the sandbox

[Download the standalone sandbox](https://github.com/sujan1-3/Magic-Hands/raw/refs/heads/main/docs/preview.html)
and open it in a browser with JavaScript and WebAssembly enabled. You can go offline after the download.
The same engine runs in the [Windows and Android builds](../docs/getting-started.md).

Select a task and press **Run task**. The simulated cursor outlines the next
control, then the desktop updates. Switch between apps after a run to inspect
their contents. The controls inside the simulated windows show the agent's
targets. Use the task library, inputs and review card to direct the agent.

## Try these experiments

| Task | What to look for |
| --- | --- |
| Save an article | Browser copies the Kyoto travel tips. Notes opens, becomes ready, pastes the tips and saves. Inspect both tabs. |
| Email Dana | Change the draft before starting. Select **Edit** at the prompt, revise the message, then **Check edit**. Only **Approve once** changes the mock mailbox. Repeat and deny to keep the draft. |
| Rename a file | Enter a filename and watch the row change in Files. |
| Write a note | Enter a short note. The agent uses simulated Ctrl+S. |
| Search the web | Try “Kyoto” and then “Paris”. Only the bundled article is indexed. |
| Archive the draft | The draft moves to Archive. |
| Switch to dark mode | Approve to change the virtual Settings surface. The host appearance stays the same. |
| Delete a file | Deny to keep the virtual file or approve to remove it. Reset restores it. |
| Point out a control | The agent highlights Copy without operating it. |
| Read further | A scroll reveals the local tips section. |
| Try a protected field | A restricted control blocks the proposal before anything is written. |
| Custom script | Use the editor to compose your own flow with the commands below. |

**Describe a task** compares your words to local examples with bag-of-words
cosine similarity. Try “please email Dana” and press Enter to select the suggestion.
It never executes a match automatically. The matcher selects a template. It cannot
generate plans, extract arbitrary details or answer open-ended questions. Use the
editable field for the payload. The scripted provider emits two chunks per proposal.
The demo uses no remote or local language model.

## Interrupt or limit a run

- Press **Stop** or Escape, switch away from the window or click the simulated desktop during playback. **Resume** reconstructs the interrupted proposal. The old approval is invalid.
- Change playback speed to 0.5× for inspection or 8× for quick tests. The fake clock advances 250 ms per tick regardless of playback speed.
- In **Usage & audit**, set the session limit to 2 and run **Save an article**. The next reservation pauses. Raise the cap and choose **Resume**.
- Each streamed line, including Done or a restarted line, reserves one simulated credit ($0.001). The estimate rounds UTF-8 bytes divided by four up to whole tokens per proposal. Alerts appear at 50%, 80% and 100%. Daily and monthly counters roll over at the next run using local calendar dates.
- Every run starts with a fresh desktop. The last 256 audit entries and daily/monthly totals stay in tab memory. Export JSON or clear the log. Reload to erase everything. Use only fictional data.

## Write a custom task

Choose **Custom script**, replace the sample and press **Run task**. This example
mixes compact actions and a JSON proposal. It ends with a review before the simulated send.

```text
open app "Mail"
wait ready 500
type @body "Meet at the station at noon." "Write to Dana"
{"v":1,"op":"click","target":"@send","value":"","label":"Send to Dana"}
done
```

Each non-comment line is one proposal. Use double-quoted JSON strings for text,
including escaped quotes. Omit an optional label to get the standard one.
The [JSON schema](action.schema.json) defines the envelope. The [Rust decoder](../crates/core/src/dsl.rs)
enforces per-command arguments, control characters, byte limits and coordinates.
Never paste credentials, a real message or a screen recording.

| Compact input | Meaning |
| --- | --- |
| `open app "Notes"` then `wait ready 500` on its own line | Open a known app and acknowledge deterministic readiness. Timeouts are bounded to 1–5000 ms. |
| `type @note "Bring tea" "Write reminder"` | Replace text in a writable field. |
| `click @save "Save note"` or `key ctrl+s` | Save the Notes document. |
| `click 640,412 "Save note"` | Coordinate fallback on the virtual 960 × 640 grid. Only the Notes save rectangle resolves. |
| `point @copy "Copy here"` | Highlight a control without a click. |
| `scroll @article down 3` | Scroll 1–10 increments, up or down. |
| `say "Saved"`, `note 300,120 "Tip"` | Display a text cue. The note coordinates are validated and the message appears below the app. |
| `confirm "Continue?"`, `ask "Use the suggested option?"` | Wait for a yes or no decision. |
| `done` | Required terminal action. It must be last. |

The parser recognizes drag syntax but the desktop has no draggable controls.
Unsupported operations, unavailable targets and missing readiness fail closed.
The provider streams one line at a time, up to 32 actions per run and 8 KiB per
script. Each line is limited to 2048 bytes, with up to 512 bytes for a value
and 180 bytes for a label. The interpreter verifies each change, with no automatic
retry of an uncertain effect. Earlier verified changes remain visible on failure.

| App | Type targets | Other targets |
| --- | --- | --- |
| Browser | `@query` | `@search`, `@article`, `@copy` |
| Notes | `@note` | `@paste`, `@save` |
| Files | `@name` | `@rename`, `@archive`, `@delete` |
| Mail | `@body` | `@send` with fixed fictional recipient Dana |
| Settings | none | `@theme`, blocked `@secret` |

## Extend the demo

Add a template and examples in [provider.rs](../crates/core/src/provider.rs).
Define new controls in [desktop.rs](../crates/core/src/desktop.rs), mirror their
state in [VirtualDesktop.tsx](../apps/ui/src/VirtualDesktop.tsx), then add a
positive task and an interruption or denial case in [tasks.rs](../crates/core/tests/tasks.rs).
Update the catalog assertions, refresh the preview and follow [the checks](../CONTRIBUTING.md).
