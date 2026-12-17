# Privacy

The standalone sandbox embeds its assets and a Rust WebAssembly module with no host imports. It keeps drafts, scripts and simulated usage in memory. Only an explicit audit export saves a redacted log. Reloading clears this session. There is no MagicHands server, telemetry, microphone or screen capture.

In a packaged build, [Models](providers.md) lets you connect to a provider. Discovery sends the selected service a request with that route’s credentials, if any. Sign-in uses the system browser. Generation sends the text you submit and the relevant task instructions to the selected endpoint. It does not send your audit, files, real screen or clipboard. Providers and upstream routers may log or retain requests and may charge for cancelled work. Check their terms and use fictional data.

Keys pass from the password field to the native host when saved. Windows uses user-bound DPAPI ciphertext in the app data folder. Android uses Keystore-backed encryption in private app storage. Stored secrets are never returned to the UI. Use **Forget** for each API route or **Sign out** for plan tokens before removing the app. The plan registration and identity binding remain after sign-out. Deleting the Windows executable alone leaves app data in place.

Native webview storage keeps non-secret model choices, endpoint URLs, capability settings, estimates and limits. Avoid secrets in URLs, model names or prompts. Clear app data to reset local preferences. This does not revoke a provider credential.

Installing dependencies and running
a development server involve normal developer tooling and loopback networking.
The generated Android debug manifest includes internet and local-network
permissions for the host. The Android shell does not request screen or microphone access.

## Windows voice

[Voice](voice.md) starts with the microphone off. Only the packaged Windows app offers capture. Windows speech processes a completed phrase locally. The optional Vosk route sends audio after speech detection, including a short lead-in, to a separate process at 127.0.0.1 on port 2700 with your consent. Use a server you trust. The app cannot verify its identity or its data handling. The supplied server keeps audio in memory. Neither route sends audio to a model account.

The app uses only installed local voices for short status messages. Closing the voice panel, switching away or reaching the silence cutoff releases the microphone. MagicHands does not persist recordings or transcript logs. A confirmed value may remain in the active task or be used in an approved Windows action.

## Windows tasks

[Supervised actions](windows.md) can create files in local app data, change personalization or send a search to Bing in Edge. Recent files, browser history and personalization sync may retain these effects. The webview remembers excluded app names. UI Automation reads focus and target metadata locally. Optional per-run window comparison can include visible tabs and file names. Frames and OCR are processed locally in memory. They do not go to the model or sandbox audit. Close private material before testing.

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
