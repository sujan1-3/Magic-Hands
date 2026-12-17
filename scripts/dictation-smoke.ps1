# Synthesizes only the eight fixed, public test phrases. No microphone input.
param([ValidateSet("whisper","gemini","openai")][string]$Engine = "whisper")
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.Speech
$folder=Join-Path ([System.IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $folder | Out-Null
$oldFolder=$env:MH_SAMPLES
$oldEngine=$env:MH_AUDIO_ENGINE
$samples=@("Click the blue button","Enter spring in the season field","Select green","Click the next button","Show me the search box","What is this button","Make this bold","Show me how to turn on Bluetooth")
try{
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(
        16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,
        [System.Speech.AudioFormat.AudioChannel]::Mono)
    for($i=0;$i -lt $samples.Count;$i++){
        $buffer=[System.IO.MemoryStream]::new()
        $speaker=[System.Speech.Synthesis.SpeechSynthesizer]::new()
        try{
            $speaker.SelectVoiceByHints([System.Speech.Synthesis.VoiceGender]::NotSet,
                [System.Speech.Synthesis.VoiceAge]::NotSet,0,
                [System.Globalization.CultureInfo]::GetCultureInfo("en-US"))
            $speaker.SetOutputToAudioStream($buffer,$format)
            $speaker.Speak($samples[$i])
            [System.IO.File]::WriteAllBytes((Join-Path $folder "$i.pcm"),$buffer.ToArray())
        }finally{$speaker.Dispose();$buffer.Dispose()}
    }
    $env:MH_AUDIO_ENGINE=$Engine
    $env:MH_SAMPLES=$folder
    cargo test --locked -p magichands --lib voice::tests::real_dictation -- --ignored --nocapture
    if($LASTEXITCODE){throw "Dictation test failed."}
}finally{
    $env:MH_AUDIO_ENGINE=$oldEngine
    $env:MH_SAMPLES=$oldFolder
    for($i=0;$i -lt $samples.Count;$i++){
        $file=Join-Path $folder "$i.pcm"
        if(Test-Path -LiteralPath $file){Remove-Item -LiteralPath $file}
    }
    [System.IO.Directory]::Delete($folder)
}
