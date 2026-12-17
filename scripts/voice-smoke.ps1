# Run from the repo root with Windows PowerShell, US English speech and the
# local Vosk test server. Only a generated phrase is sent to loopback.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Speech
$previous = $env:MH_SPEECH_PCM
$sample = [System.IO.Path]::GetTempFileName()
try {
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(
        16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,
        [System.Speech.AudioFormat.AudioChannel]::Mono)
    $buffer = [System.IO.MemoryStream]::new()
    $speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
    try {
        $speaker.SelectVoiceByHints(
            [System.Speech.Synthesis.VoiceGender]::NotSet,
            [System.Speech.Synthesis.VoiceAge]::NotSet, 0,
            [System.Globalization.CultureInfo]::GetCultureInfo("en-US"))
        $speaker.SetOutputToAudioStream($buffer, $format)
        $speaker.Speak("save an article")
        [System.IO.File]::WriteAllBytes($sample, $buffer.ToArray())
    } finally {
        $speaker.Dispose()
        $buffer.Dispose()
    }
    $env:MH_SPEECH_PCM = $sample
    cargo test --locked -p magichands --lib voice::tests::two_real_recognizers -- --ignored --nocapture
    if ($LASTEXITCODE) { throw "Speech check failed. Check the US speech pack and Vosk server." }
} finally {
    $env:MH_SPEECH_PCM = $previous
    Remove-Item -LiteralPath $sample
}
