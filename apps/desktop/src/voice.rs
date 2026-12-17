//! One bounded speech turn. No URLs or credentials come from the webview.
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::Value;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::{State, WebviewWindow};
use tokio::{net::TcpStream, sync::Mutex, time::timeout};
use tokio_tungstenite::{
    WebSocketStream, client_async_with_config,
    tungstenite::{Message, protocol::WebSocketConfig},
};
mod realtime;
use realtime::Cloud;
#[derive(Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Stream,
    Whisper,
    Openai,
    Gemini,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechConfig {
    engine: Engine,
    model: String,
    consent: bool,
}
enum Channel {
    Local(Box<WebSocketStream<TcpStream>>),
    Remote(Box<Cloud>),
}

type Result<T> = std::result::Result<T, &'static str>;
const OFFLINE: &str =
    "Vosk unavailable. Start the local server on port 2700 or choose Windows speech.";
const INVALID: &str = "Speech response unavailable. Check the local model and try again.";
const CHANGED: &str = "Voice session ended. Start a new turn.";
const MAX: usize = 16_000 * 15;

#[derive(Default, Serialize, Debug)]
pub struct Caption {
    text: String,
    confidence: u8,
}
struct Turn {
    id: String,
    socket: Channel,
    created: Instant,
    count: usize,
    caption: Caption,
}
#[derive(Default)]
pub struct Voice {
    socket: Arc<Mutex<Option<Turn>>>,
    active: std::sync::Mutex<Option<(String, tokio::sync::watch::Sender<()>)>>,
}
impl Voice {
    fn listen(&self, id: &str, first: bool) -> Result<tokio::sync::watch::Receiver<()>> {
        let mut active = self.active.lock().map_err(|_| CHANGED)?;
        if first {
            // Replacing the sender also interrupts a still-connecting previous turn.
            let (tx, rx) = tokio::sync::watch::channel(());
            *active = Some((id.to_owned(), tx));
            return Ok(rx);
        }
        active
            .as_ref()
            .filter(|(key, _)| key == id)
            .map(|(_, tx)| tx.subscribe())
            .ok_or(CHANGED)
    }
    fn interrupt(&self, id: &str) -> Result<()> {
        self.active
            .lock()
            .map_err(|_| CHANGED)?
            .take_if(|(key, _)| key == id);
        Ok(())
    }
}

fn append(caption: &mut Caption, response: &Value, last: bool) -> Result<Caption> {
    let partial = response.get("partial");
    let phrase = if let Some(v) = partial {
        if last {
            return Err(INVALID);
        }
        v
    } else {
        &response["text"]
    }
    .as_str()
    .ok_or(INVALID)?
    .trim();
    if phrase.chars().any(char::is_control) || caption.text.len() + phrase.len() > 480 {
        return Err(INVALID);
    }
    let text = format!("{} {}", caption.text, phrase).trim().to_owned();
    if partial.is_some() {
        return Ok(Caption {
            text,
            confidence: 0,
        });
    }
    if !phrase.is_empty() {
        let tokens = response["result"].as_array();
        let conf = tokens
            .filter(|list| list.len() == phrase.split_whitespace().count())
            .and_then(|list| {
                list.iter()
                    .zip(phrase.split_whitespace())
                    .map(|(v, w)| {
                        if v["word"] != w {
                            return 0;
                        }
                        v["conf"]
                            .as_f64()
                            .filter(|c| (0.0..=1.0).contains(c))
                            .map_or(0, |c| (100.0 * c) as u8)
                    })
                    .min()
            })
            .unwrap_or(0);
        caption.confidence = if caption.text.is_empty() {
            conf
        } else {
            conf.min(caption.confidence)
        };
        caption.text.clone_from(&text);
    }
    Ok(Caption {
        text,
        confidence: caption.confidence,
    })
}
impl Turn {
    async fn open(id: String, engine: Engine, model: &str, key: &str) -> Result<Self> {
        if matches!(engine, Engine::Openai | Engine::Gemini) {
            let channel = Cloud::open(engine, model, key).await?;
            return Ok(Self {
                id,
                socket: Channel::Remote(Box::new(channel)),
                created: Instant::now(),
                count: 0,
                caption: Caption::default(),
            });
        }
        let port = if engine == Engine::Whisper {
            2701
        } else {
            2700
        };
        let stream = TcpStream::connect(("127.0.0.1", port)).await.map_err(|_| {
            if engine == Engine::Whisper {
                "Start the verified Whisper server on port 2701."
            } else {
                OFFLINE
            }
        })?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(32_768))
            .max_frame_size(Some(32_768));
        let (mut socket, _) =
            client_async_with_config(format!("ws://127.0.0.1:{port}/"), stream, Some(config))
                .await
                .map_err(|_| OFFLINE)?;
        socket
            .send(Message::Text(
                r#"{"config":{"sample_rate":16000,"words":true}}"#.into(),
            ))
            .await
            .map_err(|_| OFFLINE)?;
        Ok(Self {
            id,
            socket: Channel::Local(Box::new(socket)),
            created: Instant::now(),
            count: 0,
            caption: Caption::default(),
        })
    }
    async fn send(&mut self, pcm: &[i16]) -> Result<Caption> {
        let last = pcm.is_empty();
        self.count += pcm.len();
        if self.count > MAX || self.created.elapsed() > Duration::from_secs(22) {
            return Err(CHANGED);
        }
        let socket = match &mut self.socket {
            Channel::Local(s) => s,
            Channel::Remote(s) => return s.send(pcm).await,
        };
        let packet = if last {
            Message::Text(r#"{"eof" : 1}"#.into())
        } else {
            Message::Binary(
                pcm.iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect::<Vec<_>>()
                    .into(),
            )
        };
        socket.send(packet).await.map_err(|_| OFFLINE)?;
        let Some(Ok(Message::Text(data))) = socket.next().await else {
            return Err(INVALID);
        };
        append(
            &mut self.caption,
            &serde_json::from_str(&data).map_err(|_| INVALID)?,
            last,
        )
    }
}

#[tauri::command]
pub async fn speech_local(window: WebviewWindow, pcm: Vec<i16>) -> Result<Caption> {
    crate::providers::trusted(&window)?;
    if pcm.len() > MAX || !window.is_focused().unwrap_or(false) {
        return Err(CHANGED);
    }
    let (text, confidence) = tauri::async_runtime::spawn_blocking(move || {
        magichands_platform_win::speech::dictate(&pcm)
    })
    .await
    .map_err(|_| INVALID)??;
    if !window.is_focused().unwrap_or(false) {
        return Err(CHANGED);
    }
    Ok(Caption { text, confidence })
}

#[tauri::command]
pub async fn speech_stream(
    window: WebviewWindow,
    voice: State<'_, Voice>,
    config: SpeechConfig,
    id: String,
    first: bool,
    pcm: Vec<i16>,
) -> Result<Caption> {
    crate::providers::trusted(&window)?;
    if id.len() != 36
        || pcm.len() > 16_384
        || (first && pcm.is_empty())
        || !config.consent
        || !window.is_focused().unwrap_or(false)
    {
        return Err(CHANGED);
    }
    let mut cancelled = voice.listen(&id, first)?;
    let finished = pcm.is_empty();
    let response = tokio::select! {
        biased;
        _ = cancelled.changed() => Err(CHANGED),
        result = exchange(&window, &voice, config, id.clone(), first, pcm) => result,
    };
    if finished || response.is_err() {
        voice.interrupt(&id)?;
    }
    response
}

async fn exchange(
    window: &WebviewWindow,
    voice: &Voice,
    config: SpeechConfig,
    id: String,
    first: bool,
    pcm: Vec<i16>,
) -> Result<Caption> {
    let mut slot = voice.socket.lock().await;
    let mut turn = if first {
        *slot = None;
        let state = voice.socket.clone();
        let key = id.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(24)).await;
            let mut active = state.lock().await;
            if active.as_ref().is_some_and(|v| v.id == key) {
                *active = None;
            }
        });
        let key = if matches!(config.engine, Engine::Openai | Engine::Gemini) {
            use magichands_providers::{Provider, Route};
            use tauri::Manager;
            let provider = if config.engine == Engine::Gemini {
                Provider::Gemini
            } else {
                Provider::Openai
            };
            let slot = Route {
                provider,
                endpoint: String::new(),
            }
            .slot()?;
            let key = crate::vault::read(window.app_handle(), &slot)?;
            if key.is_empty() || !config.consent {
                return Err("Enable cloud audio and save the matching API key in Models.");
            }
            key
        } else {
            String::new()
        };
        timeout(
            Duration::from_secs(10),
            Turn::open(id, config.engine, &config.model, &key),
        )
        .await
        .map_err(|_| "Speech connection timed out.")??
    } else {
        slot.take_if(|s| s.id == id).ok_or(CHANGED)?
    };
    if !window.is_focused().unwrap_or(false) {
        return Err(CHANGED);
    }
    let response = timeout(Duration::from_secs(10), turn.send(&pcm))
        .await
        .map_err(|_| "Transcription timed out.")??;
    if !pcm.is_empty() {
        *slot = Some(turn);
    }
    Ok(response)
}

#[tauri::command]
pub async fn speech_cancel(
    window: WebviewWindow,
    voice: State<'_, Voice>,
    id: String,
) -> Result<()> {
    crate::providers::trusted(&window)?;
    // Signal before taking the socket lock. A slow handshake must never delay Stop.
    voice.interrupt(&id)?;
    voice.socket.lock().await.take_if(|v| v.id == id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use magichands_core::{
        Command, Session,
        voice::{Decision, decide},
    };
    #[test]
    fn cancellation_interrupts_only_the_matching_audio_turn() {
        let voice = Voice::default();
        let old = voice.listen("old", true).unwrap();
        let current = voice.listen("new", true).unwrap();
        assert!(old.has_changed().is_err());
        voice.interrupt("old").unwrap();
        assert!(current.has_changed().is_ok());
        voice.interrupt("new").unwrap();
        assert!(current.has_changed().is_err());
        assert!(voice.listen("new", false).is_err());
    }
    #[test]
    fn partial_and_missing_confidence_cannot_authorize() {
        let mut c = Caption::default();
        let p = append(&mut c, &serde_json::json!({"partial":"save"}), false).unwrap();
        assert!(c.text.is_empty());
        assert_eq!(p.confidence, 0);
        assert!(append(&mut c, &serde_json::json!({"partial":"save"}), true).is_err());
        let c = append(&mut c, &serde_json::json!({"text":"save an article"}), true).unwrap();
        assert!(matches!(
            decide(&c.text, "", c.confidence),
            Decision::Sandbox { confirm: true, .. }
        ));
    }

    fn run(c: Caption) {
        let Decision::Sandbox {
            id: "clip",
            confirm: false,
            ..
        } = decide(&c.text, "", c.confidence)
        else {
            panic!("The synthetic command was not recognized at high confidence.")
        };
        let mut s = Session::default();
        s.command(Command::Start {
            id: "clip".into(),
            input: String::new(),
            day: 1,
            month: 1,
        });
        for _ in 0..30 {
            let v = serde_json::to_value(&s).unwrap();
            if v["status"] == "done" {
                assert_eq!(v["desk"]["saved"], true);
                return;
            }
            s.command(Command::Tick {
                epoch: serde_json::from_value(v["epoch"].clone()).unwrap(),
            });
        }
        panic!("Sandbox note was not saved.");
    }
    #[tokio::test]
    #[ignore = "requires generated audio, Windows US speech, and the local Vosk server"]
    async fn two_real_recognizers() {
        let bytes = std::fs::read(std::env::var("MH_SPEECH_PCM").unwrap()).unwrap();
        let pcm: Vec<i16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| i16::from_le_bytes(*v))
            .collect();
        let (text, confidence) = magichands_platform_win::speech::recognize(&pcm).unwrap();
        run(Caption { text, confidence });
        println!("Windows speech saved the virtual note.");
        let mut t = Turn::open("fixture".into(), Engine::Stream, "", "")
            .await
            .unwrap();
        for chunk in pcm.chunks(3200) {
            t.send(chunk).await.unwrap();
        }
        run(t.send(&[]).await.unwrap());
        println!("Streaming Vosk saved the virtual note.");
    }
    #[tokio::test]
    #[ignore = "requires generated phrases and selected dictation engine"]
    async fn real_dictation() {
        let base = std::path::PathBuf::from(std::env::var("MH_SAMPLES").unwrap());
        let (engine, key) = match std::env::var("MH_AUDIO_ENGINE").unwrap().as_str() {
            "whisper" => (Engine::Whisper, String::new()),
            "gemini" => (Engine::Gemini, std::env::var("GEMINI_API_KEY").unwrap()),
            "openai" => (Engine::Openai, std::env::var("OPENAI_API_KEY").unwrap()),
            _ => panic!("Select dictation engine explicitly."),
        };
        let model = std::env::var("MH_LIVE_MODEL").unwrap_or_default();
        let phrases = [
            "click the blue button",
            "enter spring in the season field",
            "select green",
            "click the next button",
            "show me the search box",
            "what is this button",
            "make this bold",
            "show me how to turn on bluetooth",
        ];
        let mut matches = 0;
        for (i, expected) in phrases.iter().enumerate() {
            let audio = std::fs::read(base.join(format!("{i}.pcm"))).unwrap();
            assert!(audio.len() < 200_000);
            let pcm: Vec<_> = audio
                .as_chunks::<2>()
                .0
                .iter()
                .map(|n| i16::from_le_bytes(*n))
                .collect();
            let sample = async {
                let mut t = Turn::open("fixture".into(), engine, &model, &key).await?;
                for frame in pcm.chunks(3072) {
                    t.send(frame).await?;
                }
                t.send(&[]).await
            };
            let result = timeout(Duration::from_secs(20), sample)
                .await
                .unwrap()
                .unwrap();
            let ok = result
                .text
                .trim()
                .trim_end_matches(['.', '!', '?'])
                .to_lowercase()
                == *expected;
            matches += usize::from(ok);
            println!("Synthetic sample {} exact={ok}", i + 1);
        }
        println!("Dictation only: {matches}/8 exact after case and punctuation normalization.");
        assert_eq!(matches, 8);
    }
}
