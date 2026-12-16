# ADR 3 · Prefer Windows semantics and fail closed on missing access

Accepted as an M3 design constraint on 16 December 2026.

1. Start with visible [UI Automation properties](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids).
   Bind short IDs to the current process, window and observation. Drop values
   from password nodes before composing context. Uncertain focus or a protected
   desktop suspends acting.
2. Ask the user to choose a window or screen using [Windows.Graphics.Capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture).
   Check support, frame size changes, monitor coordinates and DPI. End capture
   and invalidate queued actions when the target closes or changes identity.
3. Use a [layered, click-through annotation window](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features)
   and a separate operable Stop control. Pause if visibility cannot be maintained.
   The WebView must not own global input. Keep [keyboard hook](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)
   callbacks short and monitor liveness. If the [shortcut](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)
   is taken, report it and let the user choose another.
4. Only the checked executor can dispatch. [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput)
   is subject to integrity restrictions. A partial result or unverified target is
   a handoff. Do not elevate or bypass protected surfaces.
5. **Correction to the brief.** [Windows.Media.Ocr](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr)
   requires package identity for supported desktop use. An ordinary MSI/NSIS
   install cannot assume that capability. Keep OCR optional, test an MSIX build
   or evaluate a compatible offline OCR library before promising fallback.
   Without either, offer user guidance using available context only.

Keep [Windows MCP](https://learn.microsoft.com/en-us/windows/ai/mcp/overview)
and the [experimental workspace](https://support.microsoft.com/en-us/windows/ai/ai-features/experimental-agentic-features)
behind a future adapter. Neither is an M0 dependency. Windows 10 capability checks
are required even if a Windows 11 development machine passes.
