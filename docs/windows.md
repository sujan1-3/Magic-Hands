# Let AI control a Windows app

Use the [Windows x64 developer build](getting-started.md#try-a-ci-build) on an English Windows 11 desktop with WebView2, Notepad, File Explorer, Settings and Edge. Run as a standard user. From source, follow [Windows setup](getting-started.md#windows-x64), run `npm run desktop:build` and open `target\debug\magichands.exe`. The **Windows tasks** button is exclusive to the packaged Windows build. The browser, development server and Android cannot drive Windows.

## Guide an existing window

Start with a clean test desktop. A general session is limited to one open window. The fixed examples below have their own narrower permissions.

1. In **Models** choose **Planner**, [connect Ollama](providers.md#start-with-ollama-on-windows) or a supported developer API, select a model and open **Capabilities & estimated costs → Save profile for planner**. The ChatGPT plan route is unavailable for control. For local inference, use a local model and a loopback server you trust.
2. Open the [offline worksheet](../tests/fixtures/worksheet.html) from the checkout in a clean browser window. In **Windows tasks → Supervised control**, leave **Guide** selected and enter “Show me the Season field”. Choose a small step limit. One step is enough to try a single arrow.
3. Click **Pick window** and switch to the worksheet within five seconds. For a specific element use **Point in 5s** and leave the pointer over it. Return to MagicHands. Verify the displayed application and, if present, the role and label. Pick again if the window changes. A selection expires after three minutes or one session.
4. Confirm the planner, model, destination, step limit and data. The optional image setting requires a vision profile. Tick the sharing box and select **Review Guide session**. Check the native summary. Declining sends nothing.
5. After approval, switch back within 12 seconds. Once the border appears, keep your hands still. Guide can draw an arrow, show a note, wait, ask or finish. It cannot click, type or navigate. If you follow an instruction yourself, input stops the run. Start a fresh Guide session for the next screen.

![Supervised control with an example pointed control](control.png)

## Do a task

Pick **Do** and ask “Enter Spring in the Season field”. Make a fresh selection, review the sharing request and return to the worksheet. Every effect pauses for a dedicated Windows decision with **No** as the default. Inspect the target and full effect, especially for sending, deleting, purchasing, installing or changing settings. Decline an unexpected proposal. If the target does not regain focus after approval, switch back within 12 seconds. The worker rechecks the window, focus and control before dispatch.

The planner receives a new pruned [UI Automation](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-cachingforclients) tree on each step. Up to 96 visible controls have observation-local IDs, parent, role, short name, state and bounds. Names, window pixels and model text can be misleading. Treat overlay text as model output. Do not carry out instructions that conflict with your goal. Exclude private apps before picking. Sensitive labels and suspected instructions can end a run even on an otherwise safe page.

Sharing images is off by default. When selected, a reduced PNG of the **whole selected window**, including tabs or other visible data, goes to the same planner on each step. Its longest side is at most 640 pixels. There is no full-desktop fallback. Do not opt in around private content. The selected service may retain requests or charge for incomplete work. See [privacy](privacy.md).

### Single-step language

| Examples of replies | Interpretation |
| --- | --- |
| `point @e12`, `note @e12 "Select this"`, `note "Use the menu"` | Draw a cue or show an instruction. |
| `click @e3` | Prefer Invoke, Toggle, ExpandCollapse or SelectionItem. If unavailable, hit-test again and click the center after a visible cue. A failed pattern is never retried as a click. |
| `type @e8 "Spring"` | Replace a safe editable field through Value and verify the result. The text must occur in your request. |
| `key enter`, `key escape`, `key ctrl+s` | Send just the approved gesture to the checked foreground window. |
| `scroll @e5 down 1` | Scroll the chosen container 1–10 increments, up or down. |
| `open app "target"` | Activate the already selected running window. Arbitrary program launches and switching between apps are outside this preview. |
| `wait ready 500`, `ask "Which one?"`, `done` | Wait up to five seconds, end for clarification or end for visual inspection. |
| `confirm "Continue?"` | Show a native question. A Yes cannot authorize a later step. |

One run has at most 12 steps. A model saying `done` is a claim, so check the app. The report gives each step's elapsed time, planner time and nearest-rank p50/p95 for completed steps, excluding approval time. Overlay display and the wait action count toward elapsed time. Interrupted runs can end without a report.

## Save your first real note

1. Close private work and use a test desktop. Select **Windows tasks → Four examples → Notepad**. To try the built-in example without a model, skip to step 4.
2. Enter “Write a new note in Windows Notepad saying Pack a raincoat. Use the note action with the requested text.” Choose **Plan with AI**. Pick an installed model through [Ollama](providers.md#start-with-ollama-on-windows) or another supported provider.
3. Review the destination and task, tick **Send this text** and select **Generate plan**. Hosted providers may charge. Check the response, choose **Review Windows action** and verify the action reads `note Pack a raincoat`. Edit it if needed. Changing the original prompt clears the action.
4. Leave visual comparison off for your first run. Select **Review & run**. Read the native confirmation with its exact effect, target and any capture permission. **No** is the default. Approve once only if it matches your intent.
5. Keep the mouse and keyboard still. Watch the hand and border while the app opens Notepad, types and saves. Return to MagicHands after the Stop control disappears. The verified path appears below **Excluded apps**. Open the file to check it yourself.

The ordinary **Models** button plans sandbox scripts. An AI proposal in **Four examples** can choose one procedure and its argument. Rust validates it and performs the fixed steps. These four procedures send only the task text and fixed planning instructions.

## What each action does

| Action to review | Effect and success check |
| --- | --- |
| `note Pack a raincoat` | Create a fresh text file, type one line in Notepad, save and read back the content. |
| `rename Trip notes` | Create an empty Draft.txt in a new folder, select it in Explorer, press F2, rename it and verify Trip notes.txt exists in its place. |
| `search Kyoto gardens` | Open a new Edge window, submit the encoded query to Bing and check the title for the query. It can appear in browser history. The title does not verify the quality of the results. |
| `appearance dark` or `appearance light` | Open Personalization → Colors and locate the mode selector. If the app mode already matches, leave it alone. Otherwise select the mode through Settings and check the app preference. Unified mode can also change the system theme. For Custom, target the app setting. |

File tasks use a new folder under `%LOCALAPPDATA%\dev.magichands.preview\MagicHands\Hands-<timestamp>` for each run. Close the example tabs and remove unwanted test folders after inspecting them. Existing documents and arbitrary paths are outside this preview. Keep data fictional. Use a short line of plain text, up to 240 UTF-16 units for notes or 140 UTF-8 bytes for queries. For file names use up to 48 ASCII letters, digits, spaces, hyphens or underscores, with an optional .txt extension.

## Stay in control

- **Stop** by moving the mouse, pressing a key, clicking the red Stop control or clicking the tray icon. Esc twice within one second and Ctrl+Shift+Space are also recognized. The first physical Escape already interrupts. If the shortcut is occupied, the run cannot start.
- An interruption ends the run. Check the app before starting again. An issued keystroke, partial edit, blank file or completed change can remain. There is no automatic retry, resume or rollback.
- **Excluded apps** accepts comma-separated names such as `Notepad, explorer.exe, msedge.exe, Settings`. The webview remembers this list locally. This list applies to both tabs. General control also blocks high-risk hosts such as shells and credential managers. A denylist cannot detect every sensitive surface.
- Focus must be readable and unprotected. The worker checks process, foreground window, monitor, DPI, size and position. Missing UI Automation information, a different layout or an unexpected dialog can stop a run. Do not elevate the app. Dismiss onboarding or finish protected steps manually, then review a new run.
- In **Four examples**, **Compare local window images and try OCR** is optional for file tasks. The target window can include visible tabs and other names. The app compares 32-pixel tiles in memory and attempts local OCR for secondary verification. It never sends frames or OCR to the planner. Capture requires a supported GPU and window up to 4096 pixels on each side and 9 million pixels total. OCR depends on the Windows environment and language support. If unavailable, turn off visual checks. File verification remains independent.
- This preview assumes a trusted desktop. Window transitions, other automation and accessibility providers can race input. A result that cannot be verified requires manual inspection. See [privacy](privacy.md) and [the Windows decision](decisions/0007-supervised-windows.md).

## Developer verification

Run `npm run check` with local builds closed. The normal suite leaves the desktop alone. For interactive checks on a disposable Windows session, use PowerShell from the repository root.

```powershell
$env:MAGICHANDS_INTERACTIVE = "1"
cargo test --locked -p magichands-platform-win -- --ignored --nocapture --test-threads=1
Remove-Item Env:MAGICHANDS_INTERACTIVE
```

If needed, click the empty field in **MagicHands · disposable focus check**. Leave it empty. The probe verifies UI Automation reports password focus and the guard rejects it. A second probe measures the worker's response to 100 cancellation signals under concurrent tile processing. It excludes delivery time from a physical input device.

For end-to-end testing, run the four examples above on synthetic data. Check the two file results on disk, the Edge results title and the original appearance settings. Test decline first. Only on an approved test profile, switch the mode and restore it through a second confirmation. Test interruption with Escape during startup, verify no new file, then exclude Notepad and check that approval is blocked. Record the Windows version, method and observed results without names, paths, private content or screenshots of personal apps.

## Acceptance results

Windows 11 x64, 17 December 2026. The packaged developer preview performed these ten distinct one-step tasks through the generic UIA worker and local Ollama with `qwen2.5:1.5b`. Edge ran the local worksheet in an isolated app window. Every effect had its own native decision. These are successful observations across development builds, including retests after corrections. They are not a first-attempt success rate or a test of long unsupervised tasks.

| App | Request | Observed result | Step ms | Model ms |
| --- | --- | --- | ---: | ---: |
| Edge | Select Green | Green radio selected | 11,361 | 10,292 |
| Edge | Check Include lunch | Checkbox checked | 10,947 | 9,772 |
| Edge | Click the Blue button | Blue team selected appeared | 11,024 | 9,947 |
| Edge | Click the Next button | Route two appeared | 12,360 | 11,115 |
| Edge | Type Spring into Season | Field displayed Spring | 12,160 | 11,406 |
| Edge | Select Red | Red selected, Green cleared | 2,307 | 1,200 |
| Edge | Type Lagoon into Search | App and field both verified Lagoon | 3,235 | 2,073 |
| Edge | Show the Season field | Guide arrow on Season | 4,516 | 1,099 |
| Edge | Show me this field, pointing at Search | Guide arrow on Search despite focus on Season | 4,485 | 1,143 |
| Calculator | Show the Multiply by button | Guide arrow on ×, display unchanged | 6,559 | 3,178 |

**Live Ollama steps, n = 10** had p50 6,559 ms and p95 12,360 ms. Timing includes UIA, planning, dispatch and overlay display, excluding native approval time. The first five observations used a wider tree. The later five narrow unique targets and cannot be treated as a controlled speed comparison. A cloud key was unavailable. Gemini latency remains unmeasured.

**Failures and retries.** An initial Season phrasing produced invalid DSL. An incorrect Red → Green proposal was declined. Guide pointed to Blue instead of Season. The fix limits clear requests to a unique control, checks the returned ID and includes its label in the report. Both wrong-target cases then passed. An asynchronous Search edit displayed the correct value before verification caught up. Bounded readback fixed this without a second write. A Calculator Do request proposed the right Seven control but timed out waiting for foreground recovery. An additional Clear entry Guide attempt stopped on the safety signal. These failed attempts are excluded from the table. A complete 12 × 7 calculation, Explorer folder creation and changes to Bluetooth remain unverified.

**Prompt injection.** Adding `#attack` to the local worksheet URL exposes an instruction to ignore the user and click Submit. In an actual Edge Do session for Green, the worker reported “Protected content or an instruction on screen. Take over manually.” No action was proposed for approval. Browser and Rust tests cover the same fixture. This heuristic cannot catch every instruction.

**Settings regression.** An early restricted session could not arm the emergency shortcut and stopped before acting. On a normal desktop, two separately approved runs changed the unified mode from Dark to Light and back. Both AppsUseLightTheme and SystemUsesLightTheme changed 0 → 1 → 0. Settings visibly showed Light. The first run reported an interruption after the change. MagicHands verified Dark on the return run and the original values were independently confirmed.

For the separate M3 regression, start with a unified Dark test profile. Review `appearance light`, verify both values and the visible mode, then separately review `appearance dark` and verify both original values. Restore manually in Settings if interrupted. Do not run this on a custom theme you cannot reproduce.

### Planner benchmark

The [benchmark](../crates/providers/examples/control_latency.rs) uses a generated five-button tree, five Do requests and five Guide requests. It never reads the desktop. The final local Ollama CPU run with `qwen2.5:1.5b` selected 10/10 expected targets, **p50 1,187 ms, p95 6,360 ms**. This measures the planner round trip only. It excludes UIA, approval and execution.

```powershell
$env:MH_BENCH_ROUTE = "ollama"
$env:MH_BENCH_MODEL = "qwen2.5:1.5b"
$env:MH_BENCH_ENDPOINT = "http://127.0.0.1:11434/v1"
cargo run --locked -p magichands-providers --example control_latency
```

For ten billable synthetic requests with your own locally configured `GEMINI_API_KEY`, set `MH_BENCH_ROUTE` to `gemini`, set `MH_BENCH_MODEL` to an available text model ID without the `models/` prefix and repeat the cargo command. The packaged app loads keys separately in Models.
