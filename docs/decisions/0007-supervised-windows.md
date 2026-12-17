# 0007 · Supervised Windows tasks

Accepted for the Windows developer preview.

## Decision

Support four reviewable outcomes. A planner can supply an action and a short value. The host parses the result again, applies the exclusion list and asks for one native approval. Neither the prompt nor an app's text can specify a shell command, executable, path, HWND, screen point or sequence of keys. Sandbox scripts have no device adapter. Windows builds register separate execution and stop commands. Execution requires the bundled origin.

The worker pins the target and reads [UI Automation properties](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) before input. It uses small [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) batches, UI Automation patterns for Settings and an independent message loop for interrupt signals and the visual cue. The worker refuses to drive another app when a control is unavailable. Stop discards the run. A fresh approval is required to try again.

Window comparison is off by default. An approved file task selects its own window using [CreateForWindow](https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow). Capturing a monitor would include unrelated apps. Bound the frame pool and tile hashes, keep pixels away from providers and use [Windows OCR](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine) only as secondary evidence when available. Missing semantic focus never authorizes blind input.

## Consequences

The preview can control a small set of English Windows apps. Timing, scaling, UI changes, first-run experiences, localization and disabled accessibility providers can prevent completion. User input may race an already submitted batch. File tasks use a new local app-data directory per run, avoiding a potentially synced Documents folder. Users can inspect the exact paths, recover partial results and remove these folders themselves. See [the verification guide](../windows.md).
