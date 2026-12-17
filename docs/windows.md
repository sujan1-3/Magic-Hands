# Let AI control a Windows app

Use the [Windows x64 developer build](getting-started.md#try-a-ci-build) on an English Windows 11 desktop with WebView2, Notepad, File Explorer, Settings and Edge. Run as a standard user. From source, follow [Windows setup](getting-started.md#windows-x64), run `npm run desktop:build` and open `target\debug\magichands.exe`. The **Windows tasks** button is exclusive to the packaged Windows build. The browser, development server and Android cannot drive Windows.

## Save your first real note

1. Close private work and use a test desktop. Select **Windows tasks → Notepad**. To try the built-in example without a model, skip to step 4.
2. Enter “Write a new note in Windows Notepad saying Pack a raincoat. Use the note action with the requested text.” Choose **Plan with AI**. Pick an installed model through [Ollama](providers.md#start-with-ollama-on-windows) or another supported provider.
3. Review the destination and task, tick **Send this text** and select **Generate plan**. Hosted providers may charge. Check the response, choose **Review Windows action** and verify the action reads `note Pack a raincoat`. Edit it if needed. Changing the original prompt clears the action.
4. Leave visual comparison off for your first run. Select **Review & run**. Read the native confirmation with its exact effect, target and any capture permission. **No** is the default. Approve once only if it matches your intent.
5. Keep the mouse and keyboard still. Watch the hand and border while the app opens Notepad, types and saves. Return to MagicHands after the Stop control disappears. The verified path appears below **Excluded apps**. Open the file to check it yourself.

The ordinary **Models** button plans sandbox scripts. An AI proposal in **Windows tasks** can choose one procedure and its argument. Rust validates it and performs the fixed steps. The model never receives your screen or permission to run a shell.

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
- **Excluded apps** accepts comma-separated names such as `Notepad, explorer.exe, msedge.exe, Settings`. The webview remembers this list locally. Only the four supported apps are eligible even when this field is empty.
- Focus must be readable and unprotected. The worker checks process, foreground window, monitor, DPI, size and position. Missing UI Automation information, a different layout or an unexpected dialog can stop a run. Do not elevate the app. Dismiss onboarding or finish protected steps manually, then review a new run.
- **Compare local window images and try OCR** is optional for file tasks. The target window can include visible tabs and other names. The app compares 32-pixel tiles in memory and attempts local OCR for secondary verification. It never sends frames or OCR to the planner. Capture requires a supported GPU and window up to 4096 pixels on each side and 9 million pixels total. OCR depends on the Windows environment and language support. If unavailable, turn off visual checks. File verification remains independent.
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
