use crate::{INVALID, Output, PLAN_LIMIT, Provider, Result};
use serde_json::Value;
pub fn problem(status: u16, v: &Value, plan: bool) -> &'static str {
    let code = v
        .pointer("/error/code")
        .or_else(|| v.pointer("/response/error/code"))
        .or_else(|| v.get("code"))
        .or_else(|| v.get("error"))
        .and_then(Value::as_str)
        .unwrap_or("");
    match code {
        "subscription_sharing_usage_limit_exceeded" => PLAN_LIMIT,
        "subscription_sharing_user_not_eligible" | "subscription_sharing_route_not_supported" => {
            "This account or workspace cannot use this ChatGPT plan route."
        }
        "subscription_sharing_usage_unavailable" | "subscription_sharing_user_unavailable" => {
            "ChatGPT usage is temporarily unavailable. Retry later."
        }
        "subscription_sharing_unsupported_capability" => {
            "This capability is unavailable with your plan."
        }
        "invalid_grant" | "subscription_sharing_invalid_user" => {
            "Authorization expired or revoked. Sign in again."
        }
        _ => match status {
            401 => "Authentication failed. Check the key or sign in again.",
            403 => "Access denied. Check provider and workspace permissions.",
            429 if plan => PLAN_LIMIT,
            429 => "Rate or usage limit reached. No fallback was attempted.",
            400..=499 => {
                "Provider rejected the request. Check the selected model, URL and permissions."
            }
            _ => "Provider request failed. No action was loaded.",
        },
    }
}
pub fn decode(provider: Provider, raw: &[u8]) -> Result<Output> {
    if matches!(provider, Provider::Openai | Provider::Plan) {
        return sse(raw, provider == Provider::Plan);
    }
    let v: Value = serde_json::from_slice(raw).map_err(|_| INVALID)?;
    if v.get("error").is_some() {
        return Err(problem(0, &v, false));
    }
    let usage = &v["usage"];
    let result = match provider {
        Provider::Anthropic => {
            if v["stop_reason"] != "end_turn" {
                return Err(INVALID);
            }
            let script = v["content"]
                .as_array()
                .ok_or(INVALID)?
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect::<String>();
            Output {
                script,
                input: usage["input_tokens"].as_u64(),
                output: usage["output_tokens"].as_u64(),
            }
        }
        Provider::Gemini => {
            let c = &v["candidates"][0];
            if c["finishReason"] != "STOP" {
                return Err(INVALID);
            }
            let script = c["content"]["parts"]
                .as_array()
                .ok_or(INVALID)?
                .iter()
                .filter(|p| p["thought"] != true)
                .filter_map(|p| p["text"].as_str())
                .collect::<String>();
            let u = &v["usageMetadata"];
            Output {
                script,
                input: u["promptTokenCount"].as_u64(),
                output: u["candidatesTokenCount"]
                    .as_u64()
                    .map(|n| n.saturating_add(u["thoughtsTokenCount"].as_u64().unwrap_or(0))),
            }
        }
        _ => {
            let c = &v["choices"][0];
            if c["finish_reason"] != "stop" {
                return Err(INVALID);
            }
            Output {
                script: c["message"]["content"].as_str().ok_or(INVALID)?.into(),
                input: usage["prompt_tokens"].as_u64(),
                output: usage["completion_tokens"].as_u64(),
            }
        }
    };
    clean(result)
}
fn clean(mut out: Output) -> Result<Output> {
    let body = out.script.trim();
    let body = if body.starts_with("\u{60}\u{60}\u{60}") && body.ends_with("\u{60}\u{60}\u{60}") {
        body.split_once('\n')
            .and_then(|(_, b)| b.strip_suffix("\u{60}\u{60}\u{60}"))
            .ok_or(INVALID)?
            .trim()
    } else {
        body
    };
    if body.is_empty() || body.len() > 8192 {
        return Err(INVALID);
    }
    out.script = body.into();
    Ok(out)
}

// Never surface deltas to the executor. Require the final event and reject a failed turn.
fn sse(raw: &[u8], plan: bool) -> Result<Output> {
    let text = std::str::from_utf8(raw)
        .map_err(|_| INVALID)?
        .replace("\r\n", "\n");
    let mut script = String::new();
    let mut usage = None;
    for block in text.split("\n\n") {
        let data = block
            .lines()
            .filter_map(|l| l.strip_prefix("data:"))
            .map(str::trim_start)
            .collect::<Vec<_>>()
            .join("\n");
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        let v: Value = serde_json::from_str(&data).map_err(|_| INVALID)?;
        match v["type"].as_str() {
            Some(
                "error" | "response.failed" | "response.incomplete" | "response.refusal.delta",
            ) => return Err(problem(0, &v, plan)),
            Some("response.output_text.delta") if usage.is_none() => {
                script.push_str(v["delta"].as_str().ok_or(INVALID)?);
                if script.len() > 16384 {
                    return Err(INVALID);
                }
            }
            Some("response.completed") if usage.is_none() => {
                let r = &v["response"];
                if r["status"] != "completed" || !r["error"].is_null() {
                    return Err(problem(0, &v, plan));
                }
                usage = Some(r["usage"].clone());
                if script.is_empty() {
                    for part in r["output"]
                        .as_array()
                        .ok_or(INVALID)?
                        .iter()
                        .filter_map(|m| m["content"].as_array())
                        .flatten()
                    {
                        if part["type"] == "output_text" {
                            script.push_str(part["text"].as_str().ok_or(INVALID)?)
                        }
                    }
                }
            }
            _ if usage.is_some() => return Err(INVALID),
            _ => {}
        }
    }
    let u = usage.ok_or(INVALID)?;
    clean(Output {
        script,
        input: u["input_tokens"].as_u64(),
        output: u["output_tokens"].as_u64(),
    })
}
