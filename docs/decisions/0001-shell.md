# ADR 1 · Share the interface and policy, isolate native authority

Accepted for M0 on 16 December 2026. Revisit after the M3 and M5 device tests.

## Decision

Use Tauri 2, Rust and one React frontend. Keep app lifecycle in a single Tauri
crate under `apps/desktop`. Its desktop executable and Android shared library
call the same Rust entry point. Generate the Gradle host from that crate. Keep
handwritten Android work in `apps/android`. This avoids maintaining two sets of
Tauri identifiers, configuration and capabilities. In M5, promote the flavor
definitions and service manifests to reviewed, versioned inputs.

| Option | Windows overlay and input | Android service and UI | Consequence for MagicHands |
| --- | --- | --- | --- |
| [Tauri 2](https://v2.tauri.app/develop/plugins/develop-mobile/) | Rust can own the native window, UIA thread, hooks and dispatch directly. | A Kotlin plugin can own services while the WebView renders the shared settings and status. | No extra foreign-function boundary between the Windows executor and policy. Requires WebView2 and careful IPC review. |
| [Flutter](https://docs.flutter.dev/platform-integration/platform-channels) | A Windows runner or plugin would still handle hit testing, hooks and input. | Strong custom drawing and semantics. Kotlin still owns the service lifecycle. | Dart, platform channels and a Rust bridge add maintenance for this team. Reconsider if WebView rendering misses accessibility or drawing targets. |
| [Compose Multiplatform](https://kotlinlang.org/docs/multiplatform/compose-multiplatform-and-jetpack-compose.html) | Desktop JVM needs bindings to Win32 and the Rust core. | Direct fit for Android services, Material and system gestures. | Attractive if Android becomes the primary target. Today the Windows native boundary and JVM packaging add more work. |

All three need OS permissions and a dedicated native input path. No framework
solves cross-app drawing or reliable interruption automatically. The overlay
must work when the main view loses focus. Do not block an input hook on JS,
model output or logging. The renderer must never accept navigation to arbitrary
agent-controlled pages.

## Acceptance and rollback

M0 establishes that the host and frontend package together. It makes no latency,
binary-size or device control claim. In M3 test mixed-DPI hit testing, narrator
focus and emergency stops under load. In M5 test service death, rotation and
capture revocation. If the WebView cannot meet accessibility or lifecycle goals,
retain Rust contracts and replace the affected surface before expanding control.
