# Privacy

The standalone sandbox embeds its assets and a Rust WebAssembly module with no host imports. It keeps drafts, scripts and simulated usage in memory. Only an explicit audit export saves a redacted log. Reloading clears this session. There is no MagicHands server, telemetry, microphone or screen capture.

In a packaged build, [Models](providers.md) lets you connect to a provider. Discovery sends the selected service a request with that route’s credentials, if any. Sign-in uses the system browser. Sandbox generation sends the text you submit and the relevant task instructions to the selected endpoint. It does not send your audit, files, real screen or clipboard. Providers and upstream routers may log or retain requests and may charge for cancelled work. Check their terms and use fictional data.

Keys pass from the password field to the native host when saved. Windows uses user-bound DPAPI ciphertext in the app data folder. Android uses Keystore-backed encryption in private app storage. Stored secrets are never returned to the UI. Use **Forget** for each API route or **Sign out** for plan tokens before removing the app. The plan registration and identity binding remain after sign-out. Deleting the Windows executable alone leaves app data in place.

Native webview storage keeps non-secret model choices, endpoint URLs, capability settings, estimates and limits. Avoid secrets in URLs, model names or prompts. Clear app data to reset local preferences. This does not revoke a provider credential.

Installing dependencies and running
a development server involve normal developer tooling and loopback networking.
The generated Android debug manifest includes internet and local-network
permissions for the host. The Android shell does not request screen or microphone access.

## Windows voice

[Voice](voice.md) starts with the microphone off. Only the packaged Windows app captures audio. Windows speech runs locally. Whisper and Vosk send detected speech with a short lead-in to 127.0.0.1 on ports 2701 and 2700 respectively. Both need explicit opt-in. Verify the listening server yourself. The supplied servers hold audio in memory. Alternatively, explicit consent can send audio to OpenAI Realtime or Gemini Live using your own key. These providers can bill for audio, transcription and model output, and may retain data. No automatic cloud fallback occurs. A new planner request requires separate review.

The app uses only installed local voices for short status messages. Closing the voice panel, switching away or reaching the silence cutoff releases the microphone. MagicHands does not persist recordings or transcript logs. A confirmed value may remain in the active task or be used in an approved Windows action.

## Windows tasks

[Windows tasks](windows.md) has two paths. Four examples can create files in local app data, change personalization or send a search to Bing in Edge. Its optional file verification frames and OCR stay in local memory. Both tabs honor excluded apps saved in the webview. Recent files, browser history and personalization sync may retain changes.

After approval, Supervised control shares the task, previous steps, executable name, visible control names and roles, states, bounds and optional pointed ID with the chosen planner. An additional opt-in sends a reduced PNG of the entire chosen window each step. This can include private information. Close unrelated tabs and avoid private apps. A consented local service can forward data. Control names can appear in the session report. The sandbox audit receives no images, transcripts or window tree.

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
