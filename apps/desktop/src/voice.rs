//! One bounded local speech turn. No URLs or credentials come from the webview.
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
    socket: WebSocketStream<TcpStream>,
    created: Instant,
    count: usize,
    caption: Caption,
}
#[derive(Default)]
pub struct Voice(Arc<Mutex<Option<Turn>>>);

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
    async fn open(id: String) -> Result<Self> {
        let stream = TcpStream::connect("127.0.0.1:2700")
            .await
            .map_err(|_| OFFLINE)?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(32_768))
            .max_frame_size(Some(32_768));
        let (mut socket, _) =
            client_async_with_config("ws://127.0.0.1:2700/", stream, Some(config))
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
            socket,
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
        self.socket.send(packet).await.map_err(|_| OFFLINE)?;
        let Some(Ok(Message::Text(data))) = self.socket.next().await else {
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
        magichands_platform_win::speech::recognize(&pcm)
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
    id: String,
    first: bool,
    pcm: Vec<i16>,
) -> Result<Caption> {
    crate::providers::trusted(&window)?;
    if id.len() != 36
        || pcm.len() > 16_384
        || (first && pcm.is_empty())
        || !window.is_focused().unwrap_or(false)
    {
        return Err(CHANGED);
    }
    let mut slot = voice.0.lock().await;
    let mut turn = if first {
        *slot = None;
        let state = voice.0.clone();
        let key = id.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(24)).await;
            let mut active = state.lock().await;
            if active.as_ref().is_some_and(|v| v.id == key) {
                *active = None;
            }
        });
        timeout(Duration::from_secs(3), Turn::open(id))
            .await
            .map_err(|_| OFFLINE)??
    } else {
        slot.take_if(|s| s.id == id).ok_or(CHANGED)?
    };
    if !window.is_focused().unwrap_or(false) {
        return Err(CHANGED);
    }
    let response = timeout(Duration::from_secs(4), turn.send(&pcm))
        .await
        .map_err(|_| OFFLINE)??;
    if !pcm.is_empty() {
        *slot = Some(turn);
    }
    Ok(response)
}

#[tauri::command]
pub async fn speech_cancel(voice: State<'_, Voice>, id: String) -> Result<()> {
    voice.0.lock().await.take_if(|v| v.id == id);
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
        let mut t = Turn::open("fixture".into()).await.unwrap();
        for chunk in pcm.chunks(3200) {
            t.send(chunk).await.unwrap();
        }
        run(t.send(&[]).await.unwrap());
        println!("Streaming Vosk saved the virtual note.");
    }
}
