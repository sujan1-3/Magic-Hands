# Try voice on Windows

Use a [packaged Windows x64 build](getting-started.md#try-a-ci-build) and a working microphone. To explore the commands without audio, open **Voice** in the [standalone sandbox](../README.md) or Android app, type a phrase, choose **Check** and review it. The HTML, Android and development previews have text rehearsal only.

## Your first voice task

1. Open **Voice**. Leave **Recognition** on **Windows · offline**. You need the installed Windows US English speech recognizer. Opening the panel leaves the microphone off.
2. Select **Hands-free**, allow microphone access if asked, then wait for **Listening hands-free**. Say **“Save an article”** and pause. Alternatively press and hold **Hold to talk** while speaking, then release. A focused button also accepts Space or Enter.
3. Watch the virtual Browser copy the Kyoto travel tips. Check **Notes** for **Saved** and the activity list for six verified steps. If the command needs confirmation, check the transcript or edit it and choose **Check** again before confirming.
4. To point first, choose **Kyoto article** under **Point to**, start listening and say **“Run this”**. The selection expires after one turn. Try **Travel guide** with **“Read this”**. Pointing targets the four named sandbox items only.
5. For spoken completion messages, select an installed local voice in **Spoken replies** before starting. Captions are the default. With hands-free listening active, start speaking to interrupt playback. Say **“Stop”** to end the session. Press Escape or click **Stop** at any time during capture.

![The voice panel with Kyoto article selected in the Windows UI test fixture](voice.png)

Use a headset if loudspeaker audio triggers another turn. A level meter shows detected sound. Noise can activate the detector. Silence switches the microphone off after 10 seconds by default. Choose 5, 10, 20 or 30 seconds under **Idle cutoff**. One utterance is limited to about 14 seconds. Stop, focus loss, microphone revocation and closing the panel discard any outstanding recognition result. A Windows action has its own [stop controls](windows.md).

## What you can say

| English command | Outcome |
| --- | --- |
| Save an article, Save the article | Save Kyoto travel tips in virtual Notes |
| Write a note, Search the web, Read further, Show me | Run the matching sandbox example |
| Run this, Save this, Read this | Use a matching selected target once |
| Stop, Cancel | Interrupt voice and pause a running sandbox task |
| Windows note bring tea, Windows search Kyoto gardens | Offer a draft for separate Windows review |
| Write a note saying bring tea, Search for Kyoto gardens | Dictate a sandbox value with Vosk or type it, then review |

Windows speech listens for the fixed phrases in the [command list](../crates/core/src/voice.rs). It can mistake background speech for a command. A high-confidence final match can start only a fixed, low-risk virtual task. Typed commands, dictated values and low or missing confidence require review. Partial words never start work. A Windows draft needs **Review Windows draft**, **Review & run** and a separate native approval. Saying “approve” grants no permissions.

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

Wait for **Vosk ready**. In **Voice → Recognition**, choose **Vosk · realtime**. Confirm the language and check the box to allow speech to reach your server. Repeat “Save an article” in hands-free mode. Use Ctrl+C in the server terminal when finished. If port 2700 is already in use, verify the service before sending any audio. MagicHands cannot authenticate another process listening on that port.

For Hindi, extract [vosk-model-small-hi-0.22](https://alphacephei.com/vosk/models/vosk-model-small-hi-0.22.zip), restart the server with that model directory and choose **हिन्दी · Hindi**. Try “लेख सहेजो”, “नोट लिखो”, “इसे चलाओ” or “रुको”. The language selector changes prompts and replies. The server's loaded model determines transcription. Select a matching installed voice for spoken feedback. Hindi command parsing has automated coverage. Live Hindi transcription remains unverified.

## Audio, costs and troubleshooting

- Windows speech receives a completed utterance in memory. Streaming sends 16 kHz mono PCM to `127.0.0.1:2700` only after speech onset, including up to about 320 ms of buffered lead-in. A short pause ends a hands-free utterance. Idle silence opens no socket and consumes no model tokens. The sandbox footer shows simulated task usage.
- The app and supplied server do not write speech recordings or transcripts to logs. A reviewed command can populate a sandbox field or a Windows draft. Avoid sensitive text. A separately approved real task can create files or send a search to Bing. Read the [privacy notes](privacy.md).
- If permission is denied, check Windows microphone privacy settings and the selected input device, then start listening again. If Windows speech cannot start, check the installed US English speech pack or choose Vosk. If Vosk is offline, restart the server or switch routes manually.
- Speech output uses only voices reported as [local by the browser](https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisVoice/localService). Windows and installed voices remain subject to their installed licenses. No voices or weights ship here. The optional [Vosk API](https://github.com/alphacep/vosk-api/blob/master/COPYING) and both listed [models](https://alphacephei.com/vosk/models) use Apache 2.0. The optional [websockets package](https://pypi.org/project/websockets/15.0.1/) uses BSD-3-Clause.
- There is no background wake word, automatic cloud fallback or voice authorization. See the [design decision](decisions/0008-voice.md) for the detector and provider choices.

## Reproduce the checks

Run `npm ci` and `npm run check` with the [build prerequisites](getting-started.md). With Python Playwright and Chromium installed, run `python tests/browser.py` to exercise the exported sandbox and simulated capture, denied access, barge-in, Stop, focus loss, delayed results, review and zero idle requests.

For a real two-recognizer test, run the English server above. From a second terminal at the repository root, run `powershell.exe -NoProfile -File scripts/voice-smoke.ps1`. It synthesizes “save an article”, sends the same generated sample through both recognizers and verifies that each saved the virtual note. It removes the temporary PCM file on exit. This opt-in check uses no microphone. Test hardware, accents and noise separately.
