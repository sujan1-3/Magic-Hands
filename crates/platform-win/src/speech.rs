//! Windows Speech API, in-process grammar with an in-memory input stream.
//! SAPI never owns the microphone. It sees only one already completed utterance.
use magichands_core::voice::COMMANDS;
use std::{
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::HGLOBAL,
        Media::{Audio::WAVEFORMATEX, Speech::*},
        System::Com::{StructuredStorage::CreateStreamOnHGlobal, *},
    },
    core::{GUID, IUnknown, Interface, PCWSTR, PWSTR, w},
};

const UNAVAILABLE: &str =
    "Windows speech recognition unavailable. Install US English speech or choose Vosk.";
const WAVE: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);

pub fn recognize(audio: &[i16]) -> crate::Result<(String, u8)> {
    recognize_mode(audio, false)
}
pub fn dictate(audio: &[i16]) -> crate::Result<(String, u8)> {
    recognize_mode(audio, true)
}
fn recognize_mode(audio: &[i16], dictation: bool) -> crate::Result<(String, u8)> {
    if !(800..=16_000 * 15).contains(&audio.len()) {
        return Err("No usable speech or the command was too long.");
    }
    // SAFETY: the caller uses a blocking worker. All COM references are local to decode
    // and dropped before the matching CoUninitialize. Never change another apartment.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| UNAVAILABLE)?;
        let result = decode(audio, dictation);
        CoUninitialize();
        result.map_err(|_| UNAVAILABLE)
    }
}
fn decode(audio: &[i16], dictation: bool) -> windows::core::Result<(String, u8)> {
    // SAFETY: the stream owns its copied PCM buffer. SAPI input and grammar
    // are fully configured before enabling recognition. All pointers used
    // below are valid for the synchronous calls that consume them.
    unsafe {
        let pcm = CreateStreamOnHGlobal(HGLOBAL::default(), true)?;
        let mut data = Vec::with_capacity(audio.len() + 16_000);
        data.resize(3200, 0i16);
        data.extend_from_slice(audio);
        data.resize(data.len() + 12_800, 0);
        pcm.Write(data.as_ptr().cast(), (data.len() * 2) as u32, None)
            .ok()?;
        data.fill(0);
        pcm.Seek(0, STREAM_SEEK_SET, None)?;
        let format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: 16000,
            nAvgBytesPerSec: 32000,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let stream: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_INPROC_SERVER)?;
        stream.SetBaseStream(&pcm, &WAVE, &format)?;
        let recognizer: ISpRecognizer =
            CoCreateInstance(&SpInprocRecognizer, None, CLSCTX_INPROC_SERVER)?;
        // Keep the recognizer inactive until the grammar and event queue are ready.
        recognizer.SetRecoState(SPRST_INACTIVE)?;
        let ctx = recognizer.CreateRecoContext()?;
        ctx.SetNotifyWin32Event()?;
        let mask = (1u64 << SPEI_RESERVED1.0)
            | (1u64 << SPEI_RESERVED2.0)
            | (1u64 << SPEI_RECOGNITION.0)
            | (1u64 << SPEI_END_SR_STREAM.0);
        ctx.SetInterest(mask, mask)?;
        let grammar = ctx.CreateGrammar(1)?;
        grammar.ResetGrammar(0x0409)?;
        if dictation {
            grammar.LoadDictation(PCWSTR::null(), SPLO_STATIC)?;
        } else {
            let mut start = SPSTATEHANDLE::default();
            grammar.GetRule(
                w!("commands"),
                1,
                (SPRAF_TopLevel.0 | SPRAF_Dynamic.0) as u32,
                true,
                &mut start,
            )?;
            for command in COMMANDS {
                let phrase: Vec<u16> = command.encode_utf16().chain([0]).collect();
                grammar.AddWordTransition(
                    start,
                    SPSTATEHANDLE::default(),
                    PCWSTR(phrase.as_ptr()),
                    w!(" "),
                    SPWT_LEXICAL,
                    1.0,
                    null(),
                )?;
            }
            grammar.Commit(0)?;
        }
        recognizer.SetInput(&stream, false)?;
        if dictation {
            grammar.SetDictationState(SPRS_ACTIVE)?;
        } else {
            grammar.SetRuleState(w!("commands"), null_mut(), SPRS_ACTIVE)?;
        }
        recognizer.SetRecoState(SPRST_ACTIVE)?;
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut answer = None;
        while Instant::now() < deadline {
            ctx.WaitForNotifyEvent(100)?;
            let mut event = SPEVENT::default();
            let mut count = 0;
            ctx.GetEvents(1, &mut event, &mut count)?;
            if count == 0 {
                continue;
            }
            let id = event._bitfield & 0xffff;
            if id == SPEI_END_SR_STREAM.0 {
                return Ok(answer.unwrap_or_default());
            }
            if id == SPEI_RECOGNITION.0
                && (event._bitfield >> 16) == SPET_LPARAM_IS_OBJECT.0
                && event.lParam.0 != 0
            {
                // The event transfers a COM reference. Own it before any fallible call.
                let object = IUnknown::from_raw(event.lParam.0 as *mut _);
                let result: ISpRecoResult = object.cast()?;
                let info = result.GetPhrase()?;
                if info.is_null() {
                    return Ok(Default::default());
                }
                let confidence = (*info).Base.Rule.Confidence;
                CoTaskMemFree(Some(info.cast()));
                let mut text = PWSTR::null();
                result.GetText(0, u32::MAX, true, &mut text, None)?;
                if text.is_null() {
                    return Ok(Default::default());
                }
                let value = text.to_string().unwrap_or_default();
                CoTaskMemFree(Some(text.0.cast()));
                if let Some((previous, _)) = &mut answer {
                    if !dictation {
                        return Ok(Default::default());
                    }
                    *previous = format!("{previous} {value}");
                    continue;
                }
                // Coarse SAPI confidence is categorical, not a calibrated probability.
                answer = Some((value, if confidence > 0 { 100 } else { 50 }));
            }
        }
        Ok(Default::default())
    }
}
#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires an installed US English recognizer and generated PCM"]
    fn spoken_article() {
        let bytes = std::fs::read(std::env::var("MH_SPEECH_PCM").unwrap()).unwrap();
        let audio = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes(*p))
            .collect::<Vec<_>>();
        let (text, confidence) = super::recognize(&audio).unwrap();
        assert_eq!(text.to_lowercase(), "save an article");
        println!("Recognized the generated article command. Confidence band {confidence}.");
        assert!(confidence >= 85);
    }
}
