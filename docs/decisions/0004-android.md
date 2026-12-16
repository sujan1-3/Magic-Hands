# ADR 4 · Separate Android distribution paths at build time

Accepted as an M5 constraint on 16 December 2026. M0 generates a single blank host.

[Play policy](https://support.google.com/googleplay/android-developer/answer/10964491?hl=en)
prohibits general assistants using AccessibilityService for autonomous planning
and action. The narrow disability-tool exemption does not follow from having
accessible UI. Static, human-defined rules are distinct, and all other applicable
Play rules still apply. Recheck policy and disclosures before submission.

| Surface | play | full |
| --- | --- | --- |
| Chat and voice | Opt-in | Opt-in |
| Guide | MediaProjection and approved application overlay | Same, or a service overlay where appropriate |
| Routines | User-defined steps through allowed intents or eligible functions | Same policy gates as manual requests |
| Autonomous control | Service, binding permission, plugin classes and bridge calls absent | Separately distributed, disclosed, explicitly enabled and interruptible |

Use distinct source sets and dependencies. Verify merged manifests, DEX symbols
and capabilities of the final Play artifact. Disable privileged operations in
the Rust build too. Do not rely on a runtime switch or claim store approval.
For external distribution investigate repository rules and dependencies before
promising F-Droid. No privileged debugging backends in the default installation.

## Capability checks

- [AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)
  needs user enablement and explicit capabilities for window content, gestures
  or screenshots. Gestures require API 24+, service screenshots API 30+.
  Check [node sensitivity](https://developer.android.com/reference/android/view/accessibility/AccessibilityNodeInfo#isPassword())
  before inspecting values. A service can lose access. Fail closed.
- [MediaProjection](https://developer.android.com/media/grow/media-projection)
  needs consent for each session. Android 14+ enforces one use per capture
  token and virtual display. Declare the projection foreground-service type and
  permission, register the stop callback and release the surface on revocation.
- [Application overlays](https://developer.android.com/reference/android/view/WindowManager.LayoutParams#TYPE_APPLICATION_OVERLAY)
  require special access. A [service overlay](https://developer.android.com/reference/android/view/WindowManager.LayoutParams#TYPE_ACCESSIBILITY_OVERLAY)
  requires an enabled service. Neither guarantees visibility or touch priority
  over every system window. Test occlusion and hand control back when uncertain.
- [Assistant role](https://developer.android.com/reference/android/app/role/RoleManager#ROLE_ASSISTANT),
  [voice interaction](https://developer.android.com/reference/android/service/voice/VoiceInteractionService)
  and [Quick Settings](https://developer.android.com/develop/ui/views/quicksettings-tiles)
  require separate lifecycle work. Availability, power-button mapping and a
  volume-key stop vary by device. Always provide visible Stop and a notification
  action. If physical takeover cannot be detected reliably, disable Do.
- [AppFunctions](https://developer.android.com/ai/appfunctions) remains experimental.
  Caller permissions and eligible exposed functions limit coverage. Keep share
  intents as a fallback. Do not promise universal cross-app control.
