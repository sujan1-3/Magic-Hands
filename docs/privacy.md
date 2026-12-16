# Privacy

The M0 view embeds local assets. It has no account setup, telemetry, crash
reporting, provider requests, microphone, screen capture, memory or session log.
The standalone HTML preview works offline. Installing dependencies and running
a development server involve normal developer tooling and loopback networking.
The generated Android debug manifest includes internet and local-network
permissions for the host. The shell does not request screen or microphone access.

## Constraints for future work

- No MagicHands server. Explain which service receives each modality before
  enabling it. Switching roles or providers must not silently add recipients.
- Keep keyframes and thumbnails in a bounded RAM ring. Stop capture and evict
  stale material on pause, app denial, session end and loss of consent. Explicit
  debug recording would require a separate reviewed opt-in and visible indicator.
- Use Windows credential protection or Android Keystore-backed encryption. Never
  expose tokens to the renderer, plain files, URLs in logs or crash reports.
- Local memory is optional, user-readable, editable and erasable. Require encryption
  and key removal tests before persistence. Audit summaries cannot include typed
  secrets, raw media or credentials.
- Stop the mic after configurable silence and close paid streaming sessions.
  Verify idle billing with provider usage events. Provider retention and pricing
  terms must be disclosed independently of our local policy.
