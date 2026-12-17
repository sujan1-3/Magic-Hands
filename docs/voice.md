# Speak a Windows task

Use a [packaged Windows x64 build](getting-started.md#try-a-ci-build). The HTML, Android and development previews offer typed rehearsal in virtual apps. They have no Windows microphone or control path.

## Your first voice task

1. Open [Models](providers.md) and **Save profile for planner**. A local speech engine and a local planner are separate choices. For local testing, choose a trusted loopback Ollama server and installed model.
2. Open the [worksheet](../tests/fixtures/worksheet.html) from the checkout in Edge. Return to MagicHands and open **Voice**. The microphone starts off. Windows offline speech needs an installed English recognizer. Other options are below.
3. Hold **Hold to talk** or focus it and hold Space. Say “Show me the Season field”. Release and check the final caption. In **Hands-free**, pause after speaking. Tap the caption to stop capture and edit it. Partial words cannot start a task. Another utterance replaces the draft.
4. Choose **Guide** or **Do** and **Review request**. This closes capture and opens an editable Windows draft. Use **Pick window** unless you already pointed. Confirm the target, model and data, then follow the [Windows steps](windows.md). Guide only draws. Do needs a separate native approval for every change.
5. Say “Stop” or “Cancel” while listening. Other phrases, including “approve”, are ordinary text. During a Windows run the mic is off. Move the mouse or press any key to stop. A completed change may remain.

![Windows dictation with microphone settings and an editable example caption](voice.png)

## Point and speak

With capture off, select **Point in 5s**. Switch to an app and hover the real control until the countdown ends. Return and check the application, role and name. Start dictation and try “What is this field?” with Guide or “Click this checkbox” with Do. A new utterance clears the old selection. A different window, stale identity, movement or a changed exclusion requires a fresh pick. One selection can start one session.

Try “Show me how to turn on Bluetooth” in Guide with the Bluetooth settings page open. The overlay can point and explain each step. Taking over ends that session. To continue after navigating, select the new screen. Text formatting depends on the app exposing the relevant controls.

## Local Whisper

From a checkout with Python 3.11 or 3.12, use a dedicated directory. This optional setup downloads [faster-whisper](https://github.com/SYSTRAN/faster-whisper) and the English [base.en model](https://huggingface.co/Systran/faster-whisper-base.en), both MIT licensed. No weights ship in the app.

```powershell
$homeDir = Join-Path $env:LOCALAPPDATA "MagicHands-Whisper"
python -m venv "$homeDir\venv"
$python = Join-Path $homeDir "venv\Scripts\python.exe"
& $python -m pip install faster-whisper==1.2.1 websockets==15.0.1
& $python scripts/whisper-server.py "$homeDir\base.en" --download
```

Wait for **Verified Whisper base.en ready**. Select **Whisper · local** and enable the loopback audio checkbox. The [server](../scripts/whisper-server.py) verifies all four pinned SHA-256 hashes before loading on CPU. On later starts omit `--download`. An altered file, unexpected file or symlink prevents startup. Whisper returns the final text after the utterance. Use Ctrl+C to stop a local server. Check who is listening before sending any audio to a loopback port.

## Realtime transcription with Vosk

The optional [Vosk streaming server](https://alphacephei.com/vosk/server) can show partial words while you speak. MagicHands includes a small compatible [server script](../scripts/voice-server.py). The model runs on your machine. No API key or hosted speech service is needed.

In PowerShell, from the cloned repository, use Python 3.11 or 3.12 and a fresh directory outside the checkout. Download and check the English model before extracting it.

```powershell
$voice = Join-Path $env:LOCALAPPDATA "MagicHands-VoiceDemo"
New-Item -ItemType Directory -Force -Path $voice | Out-Null
python -m venv "$voice\venv"
$python = Join-Path $voice "venv\Scripts\python.exe"
& $python -m pip install vosk==0.3.45 websockets==15.0.1
$model = "vosk-model-small-en-us-0.15"
Invoke-WebRequest "https://alphacephei.com/vosk/models/$model.zip" -OutFile "$voice\$model.zip"
if ((Get-FileHash "$voice\$model.zip").Hash -ne "30F26242C4EB449F948E42CB302DD7A686CB29A3423A8367F99FF41780942498") {
    throw "Unexpected English model checksum"
}
Expand-Archive -LiteralPath "$voice\$model.zip" -DestinationPath $voice
& $python scripts/voice-server.py "$voice\$model"
```

Wait for **Vosk ready**, choose **Vosk · realtime** and enable audio to port 2700. Vosk can stream partial words. Only the final result becomes editable. For Hindi, use the [Hindi model](https://alphacephei.com/vosk/models) and select Hindi feedback. The installed speech model determines recognition. Live Hindi speech has not been verified.

## Optional realtime speech

In **Models**, select the matching developer API and **Save key**. In **Voice → Recognition**, choose [OpenAI Realtime transcription](https://developers.openai.com/api/docs/guides/realtime-transcription) or [Gemini Live](https://ai.google.dev/gemini-api/docs/live-api/get-started-websocket). Enter an available transcription or Live model ID without a provider prefix, your estimated USD per audio minute and enable sharing. Model access and billing vary by account. Check [OpenAI prices](https://openai.com/api/pricing/) or [Gemini prices](https://ai.google.dev/gemini-api/docs/pricing) first. Never post a key in a report.

Audio goes to that provider after speech detection, including a short lead-in. The planner may be different. Only the separately reviewed text goes into Windows tasks. MagicHands ignores model replies and tool calls as sources of authorization. The live number estimates input audio from submitted samples. It does not reconcile provider invoices, output charges or token costs. Gemini can produce billable output even if discarded. Use provider-side limits as well.

The idle cutoff can be 5, 10, 20 or 30 seconds. Speech is bounded to about 14 seconds per turn. Focus loss, Stop, tab hiding or closing the panel shuts capture down. With a local playback voice enabled, speech onset interrupts the spoken status prompt. No idle socket, wake word or automatic cloud fallback is used. See [privacy](privacy.md).

## Reproduce the checks

Run `npm run check` and `python tests/browser.py` with Playwright and Chromium installed. The browser test simulates speech and native IPC. The legacy `scripts/voice-smoke.ps1` checks the old Windows grammar and Vosk against a sandbox note only.

With the English Whisper server running, use `pwsh -NoProfile -File scripts/dictation-smoke.ps1`. This synthesizes eight fixed English samples and checks recognition through the native audio bridge. It deletes temporary PCM files on exit. For an optional paid Gemini check, set `MH_LIVE_MODEL` and configure `GEMINI_API_KEY` locally, then add `-Engine gemini`. OpenAI uses `-Engine openai`, `MH_LIVE_MODEL` and `OPENAI_API_KEY`. The script uses generated speech only. The app uses credentials saved in Models.

For end-to-end tests, verify each transcript before review, inspect the native dialog and check the real app after each step. Repeat five requests per engine, two separate hover requests and one Guide request. Record false proposals and declines. Never count transcription alone as a completed task.

## Observed on Windows 11

On 17 December 2026 the local Whisper test matched all eight generated phrases after case and punctuation normalization. A separate run used generated English speech as the WebView2 audio input, the real speech detector, local Whisper, an editable caption, local Ollama and real Edge controls. No microphone recording or external speech service was involved.

| Generated request | Observed after review |
| --- | --- |
| Click the green radio button | Green selected |
| Click the blue button | Blue section expanded |
| Click the next button | Route two visible |
| Click the include lunch checkbox | Lunch checked |
| Click the red radio button | Initially proposed Green, declined. Red selected after the target check was added. |
| Show me the season field | Initial arrow missed. After correction, Guide highlighted Season without typing. |
| Show me this field, pointing at Search | Guide highlighted Search, 4,485 ms |
| Type summer into this field, pointing at Season | Approved replacement verified as summer, 2,101 ms |

These are single-step local results across development builds. Check [the Windows report](windows.md#acceptance-results) for retries and limits. Protocol tests use simulated OpenAI and Gemini events. A live realtime provider run and physical microphone validation remain open.
