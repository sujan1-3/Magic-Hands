//! Native provider boundary. Only sanitized errors and proposed sandbox scripts leave here.
#![forbid(unsafe_code)]
mod adapter;
pub mod oauth;
mod stream;
pub mod supervised;
pub use adapter::{
    Model, Output, Profile, Provider, Role, Route, models, valid_model, validate_script,
};
use reqwest::{Client, RequestBuilder};
use serde_json::Value;
use std::time::Duration;
pub use stream::{decode, problem};

pub type Result<T> = std::result::Result<T, &'static str>;
pub const NETWORK: &str = "Connection failed or timed out. Check the endpoint and retry.";
pub const INVALID: &str = "Invalid provider response. No actions loaded.";
pub const PLAN_LIMIT: &str =
    "ChatGPT usage limit reached. Pause or choose OpenAI API explicitly. No paid request was sent.";
pub const MAX_RESPONSE: usize = 2 * 1024 * 1024;

// The portable ring backend supports the Android and Windows GNU toolchains used here. No post-quantum groups yet.
#[allow(deprecated)]
pub fn client() -> Result<Client> {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|_| NETWORK)?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Client::builder()
        .use_preconfigured_tls(tls)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(120))
        .no_proxy()
        .build()
        .map_err(|_| NETWORK)
}

async fn read(req: RequestBuilder, plan: bool) -> Result<Vec<u8>> {
    let mut response = req.send().await.map_err(|_| NETWORK)?;
    let status = response.status();
    let mut data = Vec::new();
    while let Some(bytes) = response.chunk().await.map_err(|_| NETWORK)? {
        if data.len() + bytes.len() > MAX_RESPONSE {
            return Err("Provider reply exceeds 2 MiB.");
        }
        data.extend_from_slice(&bytes);
    }
    if !status.is_success() {
        let v: Value = serde_json::from_slice(&data).unwrap_or(Value::Null);
        return Err(problem(status.as_u16(), &v, plan));
    }
    Ok(data)
}

pub async fn list(client: &Client, route: &Route, secret: &str) -> Result<Vec<Model>> {
    let base = route.base()?;
    let plan = route.provider == Provider::Plan;
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..10 {
        let mut url = base.join("models").map_err(|_| INVALID)?;
        if let Some(next) = cursor.take() {
            url.query_pairs_mut().append_pair(
                if route.provider == Provider::Gemini {
                    "pageToken"
                } else {
                    "after_id"
                },
                &next,
            );
        }
        let req = route.authorize(client.get(url), secret)?;
        let raw = read(req, plan).await?;
        let v: Value = serde_json::from_slice(&raw).map_err(|_| INVALID)?;
        all.extend(models(route.provider, &v)?);
        cursor = match route.provider {
            Provider::Gemini => v["nextPageToken"].as_str(),
            Provider::Anthropic if v["has_more"] == true => v["last_id"].as_str(),
            _ => None,
        }
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
        if cursor.is_none() {
            break;
        }
    }
    Ok(all)
}

pub async fn generate(
    client: &Client,
    route: &Route,
    secret: &str,
    model: &str,
    role: Role,
    prompt: &str,
    cap: &Profile,
) -> Result<Output> {
    if route.provider == Provider::Plan
        && !list(client, route, secret)
            .await?
            .iter()
            .any(|m| m.id == model)
    {
        return Err("The model is unavailable for this ChatGPT account. Refresh the model list.");
    }
    let (url, body) = route.request(model, role, prompt, cap)?;
    let req = route.authorize(client.post(url), secret)?.json(&body);
    let plan = route.provider == Provider::Plan;
    let raw = read(req, plan).await?;
    let mut output = decode(route.provider, &raw)?;
    if role == Role::Windows {
        output.script = windows_proposal(&output.script)?;
    } else if role != Role::Monitor {
        output.script = validate_script(&output.script)?;
    } else if !matches!(output.script.trim(), "allow" | "block") {
        return Err("Monitor did not return an allow or block decision.");
    }
    Ok(output)
}

/// Convert model output into a single, printable proposal. The native host
/// validates it again after the user has reviewed and optionally edited it.
pub fn windows_proposal(raw: &str) -> Result<String> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Proposal {
        action: String,
        value: String,
    }
    let p: Proposal = serde_json::from_str(raw).map_err(
        |_| "Expected a Windows action and value as JSON. Try a shorter task or another model.",
    )?;
    if !matches!(
        p.action.as_str(),
        "note" | "rename" | "appearance" | "search"
    ) {
        return Err("Unsupported Windows action. Choose a task from the list.");
    }
    let line = format!("{} {}", p.action, p.value);
    magichands_core::windows_task::Task::parse(&line)?;
    Ok(line)
}

// One cancellable operation per native window. Invalidation always precedes replacement.
#[derive(Default)]
pub struct Switch {
    sequence: u64,
    token: tokio_util::sync::CancellationToken,
}
impl Switch {
    pub fn begin(&mut self, seq: u64) -> Result<tokio_util::sync::CancellationToken> {
        if seq <= self.sequence {
            return Err("Superseded request.");
        }
        self.token.cancel();
        self.sequence = seq;
        self.token = tokio_util::sync::CancellationToken::new();
        Ok(self.token.clone())
    }
    pub fn stop(&mut self, seq: u64) {
        if seq >= self.sequence {
            self.sequence = seq;
            self.token.cancel()
        }
    }
}
