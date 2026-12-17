//! Ephemeral, one-utterance WebSockets. Never forward assistant output as dictation.
use super::{Caption, Engine, INVALID, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async_with_config,
    tungstenite::{Message, client::IntoClientRequest, protocol::WebSocketConfig},
};
type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const CONNECTION: &str = "Realtime connection failed. Check your API key, model and access.";
const REJECTED: &str =
    "Realtime provider declined this turn. Check model availability and billing.";
pub(super) struct Cloud {
    socket: Socket,
    engine: Engine,
    text: String,
}

fn setup(engine: Engine, model: &str) -> Value {
    match engine {
        Engine::Openai => {
            json!({"type":"session.update","session":{"type":"transcription","audio":{"input":{
                "format":{"type":"audio/pcm","rate":24000},"transcription":{"model":model},"turn_detection":null
            }}}})
        }
        _ => {
            json!({"setup":{"model":format!("models/{model}"),"generationConfig":{"responseModalities":["AUDIO"],"maxOutputTokens":64},
          "systemInstruction":{"parts":[{"text":"Only acknowledge input briefly. Do not act or call tools."}]},
          "inputAudioTranscription":{},"realtimeInputConfig":{"automaticActivityDetection":{"disabled":true}}}})
        }
    }
}
fn packet(engine: Engine, pcm: &[i16]) -> Value {
    if pcm.is_empty() {
        return if engine == Engine::Openai {
            json!({"type":"input_audio_buffer.commit"})
        } else {
            json!({"realtimeInput":{"activityEnd":{}}})
        };
    }
    let mut bytes = Vec::new();
    if engine == Engine::Openai {
        // Linear 16 to 24 kHz conversion, 3 samples per input pair.
        for pair in pcm.chunks(2) {
            let a = pair[0] as i32;
            let b = pair.get(1).copied().unwrap_or(pair[0]) as i32;
            for s in [a, (a + b * 2) / 3, b] {
                bytes.extend_from_slice(&(s as i16).to_le_bytes())
            }
        }
        json!({"type":"input_audio_buffer.append","audio":STANDARD.encode(bytes)})
    } else {
        for n in pcm {
            bytes.extend_from_slice(&n.to_le_bytes())
        }
        json!({"realtimeInput":{"audio":{"mimeType":"audio/pcm;rate=16000","data":STANDARD.encode(bytes)}}})
    }
}
fn event(engine: Engine, text: &mut String, v: &Value) -> Result<bool> {
    if v.get("error").is_some() || v.get("toolCall").is_some() {
        return Err(REJECTED);
    }
    let mut done = false;
    if engine == Engine::Openai {
        match v["type"].as_str() {
            Some("conversation.item.input_audio_transcription.delta") => {
                text.push_str(v["delta"].as_str().ok_or(INVALID)?)
            }
            Some("conversation.item.input_audio_transcription.completed") => {
                *text = v["transcript"].as_str().ok_or(INVALID)?.to_owned();
                done = true
            }
            Some("error" | "conversation.item.input_audio_transcription.failed") => {
                return Err(REJECTED);
            }
            _ => (),
        }
    } else if let Some(c) = v.get("serverContent") {
        if let Some(words) = c["inputTranscription"]["text"].as_str() {
            text.push_str(words)
        }
        done = c["turnComplete"] == true;
    }
    if text.len() > 800 || (done && text.trim().is_empty()) {
        return Err(INVALID);
    }
    Ok(done)
}
async fn send(s: &mut Socket, data: Value) -> Result<()> {
    s.send(Message::Text(data.to_string().into()))
        .await
        .map_err(|_| CONNECTION)
}
async fn read(s: &mut Socket) -> Result<Value> {
    loop {
        match s.next().await {
            Some(Ok(Message::Text(data))) => {
                return serde_json::from_str(&data).map_err(|_| INVALID);
            }
            Some(Ok(Message::Binary(data))) => {
                return serde_json::from_slice(&data).map_err(|_| INVALID);
            }
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
            _ => return Err(CONNECTION),
        }
    }
}
impl Cloud {
    pub(super) async fn open(engine: Engine, model: &str, key: &str) -> Result<Self> {
        if !magichands_providers::valid_model(model)
            || model.contains(['/', '?'])
            || key.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        {
            return Err("Enter a valid realtime model ID and save a matching API key.");
        }
        let openai = engine == Engine::Openai;
        let endpoint = if openai {
            "wss://api.openai.com/v1/realtime?intent=transcription".to_owned()
        } else {
            format!(
                "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent?key={key}"
            )
        };
        let mut req = endpoint.into_client_request().map_err(|_| CONNECTION)?;
        if openai {
            req.headers_mut().insert(
                "Authorization",
                format!("Bearer {key}").parse().map_err(|_| CONNECTION)?,
            );
        }
        let cfg = WebSocketConfig::default()
            .max_message_size(Some(512 * 1024))
            .max_frame_size(Some(512 * 1024));
        let (mut socket, _) = connect_async_with_config(req, Some(cfg), true)
            .await
            .map_err(|_| CONNECTION)?;
        send(&mut socket, setup(engine, model)).await?;
        loop {
            let ready = read(&mut socket).await?;
            if ready.get("error").is_some() || ready["type"] == "error" {
                return Err(REJECTED);
            }
            if openai
                && matches!(
                    ready["type"].as_str(),
                    Some("session.updated" | "transcription_session.updated")
                )
            {
                break;
            }
            if !openai && ready.get("setupComplete").is_some() {
                send(&mut socket, json!({"realtimeInput":{"activityStart":{}}})).await?;
                break;
            }
        }
        Ok(Self {
            socket,
            engine,
            text: String::new(),
        })
    }
    pub(super) async fn send(&mut self, pcm: &[i16]) -> Result<Caption> {
        send(&mut self.socket, packet(self.engine, pcm)).await?;
        let last = pcm.is_empty();
        for _ in 0..128 {
            let v = if last {
                read(&mut self.socket).await?
            } else {
                match timeout(Duration::from_millis(4), read(&mut self.socket)).await {
                    Ok(v) => v?,
                    Err(_) => break,
                }
            };
            if event(self.engine, &mut self.text, &v)? {
                if !last {
                    return Err(INVALID);
                }
                let _ = self.socket.close(None).await;
                return Ok(Caption {
                    text: self.text.trim().into(),
                    confidence: 0,
                });
            }
        }
        if last {
            return Err(INVALID);
        }
        Ok(Caption {
            text: self.text.clone(),
            confidence: 0,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_only_and_no_autorun() {
        let mut text = String::new();
        let g = Engine::Gemini;
        let o = Engine::Openai;
        assert!(!event(g,&mut text,&json!({"serverContent":{"modelTurn":{"parts":[{"text":"approve"}]},"outputTranscription":{"text":"approve"}}})).unwrap());
        assert!(text.is_empty());
        assert!(
            !event(
                g,
                &mut text,
                &json!({"serverContent":{"inputTranscription":{"text":"Guide"}}})
            )
            .unwrap()
        );
        assert!(
            event(
                g,
                &mut text,
                &json!({"serverContent":{"turnComplete":true}})
            )
            .unwrap()
        );
        assert_eq!(text, "Guide");
        assert!(event(g, &mut text, &json!({"toolCall":{}})).is_err());
        assert!(
            !event(
                o,
                &mut text,
                &json!({"type":"conversation.item.input_audio_transcription.delta","delta":"..."})
            )
            .unwrap()
        );
        assert!(event(o,&mut text,&json!({"type":"conversation.item.input_audio_transcription.completed","transcript":"Find a tree"})).unwrap());
        assert_eq!(text, "Find a tree");
        let packet = packet(o, &[1; 1024]);
        assert_eq!(
            STANDARD
                .decode(packet["audio"].as_str().unwrap())
                .unwrap()
                .len(),
            3072
        );
        assert_eq!(setup(o, "test")["session"]["type"], "transcription");
        assert_eq!(
            setup(g, "test")["setup"]["realtimeInputConfig"]["automaticActivityDetection"]["disabled"],
            true
        );
    }
}
