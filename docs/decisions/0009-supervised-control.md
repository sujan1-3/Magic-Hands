# 0009 · Bound each Windows session to one selected window

Developer preview, 17 December 2026. Extends the fixed Windows and voice decisions.

## Decision

A foreground selection produces a one-use ticket. Native code retains process and window identity, display geometry, optional UIA target identity and exclusions. A second selection invalidates the first. A model has no authority to choose arbitrary coordinates, launch an executable or approve anything.

After explicit sharing consent, rebuild the UI Automation control view for each step. Inspect the full bounded observation for suspicious labels and protected controls before pruning. Prefer a unique explicit interactive label or an applicable pointed ID. Send only that node for an unambiguous request. The fallback is a bounded list with parent IDs. Keep the original ID mapping for local checks. A wrong explicit target fails at the policy boundary. The optional image covers the chosen window and needs separate opt-in.

Guide draws an arrow or text and never executes an effect. Do requires a new native approval for each effect. Pause the worker for the decision, then re-arm stop controls and compare the new observation before dispatch. Use UIA patterns first and a tagged, hit-tested click only when patterns are unavailable. Never retry a failed mutation. A completed action can remain after Stop.

Windows voice is dictation. Stream only after local speech detection and explicit destination consent. An editable final caption and a user action are required for handoff. Stop and Cancel interrupt while listening. Speech cannot dismiss native dialogs. Never use model output audio or generated text as a spoken command.

## Limits

UIA implementations vary. Races between inspection and dispatch, misleading labels, incomplete trees, screenshot-only instructions, opaque controls, transcription errors and incorrect model choices remain possible. The user must review the actual target and resulting state. A single-window policy prevents automatic cross-app workflows. Server-side speech and model prices can exceed local estimates. See the [Windows checks](../windows.md#acceptance-results) and [voice checks](../voice.md#reproduce-the-checks).
