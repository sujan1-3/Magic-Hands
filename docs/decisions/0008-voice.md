# 0008 · Local Windows commands and realtime transcription

Accepted for the Windows developer preview. Keep the static HTML and Android previews free of microphone permissions. The Android audio lifecycle belongs with M5.

## Choice

Start with the installed US English Windows Speech recognizer, a finite grammar and installed speech synthesis voices. This gives Windows users a first task without installing model weights or creating an account. A bounded energy gate separates speech from idle audio. Noise, microphone gain and echo can affect it. Keep a hold-to-talk option and visible captions. A neural gate and a general local dictation model can be added independently later.

Support the [Vosk streaming protocol](https://alphacephei.com/vosk/server) on a fixed loopback WebSocket. This exercises real partial transcripts, language-specific models and final word confidence without a paid API or account grant. A Rust client using [tokio-tungstenite](https://docs.rs/tokio-tungstenite/latest/tokio_tungstenite/fn.connect_async_with_config.html) keeps the webview network policy unchanged. Require explicit selection. Never automatically switch services. The loopback service is a separate trust boundary.

Use only voices marked [localService](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisVoice/localService) and only short product status phrases for speech output. No engine, recorded voice or model weights ship in the repo. A missing voice leaves captions available. Keep wake word disabled.

## Boundaries

Final recognized commands map to a short allowlist of sandbox tasks. Pointing binds a named target for one turn. Uncertain matches require manual review. Voice can fill a Windows proposal, but it cannot approve one. No partial hypothesis can start a task. Loss of focus, Stop and track revocation invalidate the turn. Idle listening never opens a provider session. Never store audio or transcripts in logs.
