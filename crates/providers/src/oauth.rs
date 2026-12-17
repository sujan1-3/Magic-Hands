//! Public, direct-access client. Tokens, verifier and callback never cross the webview.
use crate::{INVALID, NETWORK, Result, read};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use reqwest::Client;
use ring::{
    digest,
    rand::{SecureRandom, SystemRandom},
    signature,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    time::timeout,
};
use url::Url;

const NEW: &str = "dynamic_agent_client";
const RESOURCE: &str = "https://api.openai.com/v1";
const TOKEN: &str = "https://auth.openai.com/api/accounts/oauth/token";
const AUTH: &str = "https://auth.openai.com/api/accounts/authorize";
const ISS: &str = "https://auth.openai.com";
const OPENID: &str = "https://auth.openai.com/.well-known/openid-configuration";
const PERMISSIONS: &str =
    "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
const DENIED: &str = "Sign-in cancelled or denied.";
const BAD: &str = "The sign-in response could not be verified. Start a new sign-in.";
const SIGN_IN: &str = "Continue with ChatGPT to authorize plan access.";
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn random() -> Result<String> {
    let mut b = [0; 32];
    SystemRandom::new().fill(&mut b).map_err(|_| BAD)?;
    Ok(B64.encode(b))
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub host: String,
    pub client: String,
    pub subject: String,
    pub scope: String,
    pub access: String,
    pub refresh: String,
    pub expires: u64,
    pub earliest: u64,
    pub id_token: String,
}
impl Account {
    pub fn prepare(&mut self) {
        if self.host.is_empty() {
            self.host = uuid::Uuid::new_v4().urn().to_string()
        }
    }
    pub fn granted(&self) -> bool {
        !self.access.is_empty()
            && ["resource.invoke", "chatgpt.tokens.use.direct"]
                .iter()
                .all(|s| self.scope.split_whitespace().any(|t| t == *s))
    }
    pub fn needs_refresh(&self) -> bool {
        self.expires <= now() + 90 && self.earliest <= now()
    }
    pub fn bearer(&self) -> Result<&str> {
        if !self.granted() {
            return Err(SIGN_IN);
        }
        if self.expires <= now() {
            return Err("Authorization expired. Please sign in again.");
        }
        Ok(&self.access)
    }
    pub fn sign_out(&mut self) {
        self.access.clear();
        self.refresh.clear();
        self.scope.clear();
        self.expires = 0;
        self.earliest = 0;
        self.id_token.clear()
    }
}
struct Attempt {
    state: String,
    nonce: String,
    verifier: String,
    redirect: String,
}
impl Attempt {
    fn new(port: u16) -> Result<Self> {
        Ok(Self {
            state: random()?,
            nonce: random()?,
            verifier: random()?,
            redirect: format!("http://127.0.0.1:{port}/auth/callback"),
        })
    }
    fn url(&self, old: &Account) -> Result<Url> {
        let new = old.client.is_empty();
        let mut url = Url::parse(AUTH).map_err(|_| BAD)?;
        let digest = B64.encode(digest::digest(&digest::SHA256, self.verifier.as_bytes()));
        url.query_pairs_mut().extend_pairs([
            ("client_id", if new { NEW } else { &old.client }),
            ("ext_agent_host_id", &old.host),
            ("response_type", "code"),
            ("redirect_uri", &self.redirect),
            ("resource", RESOURCE),
            ("scope", PERMISSIONS),
            ("state", &self.state),
            ("nonce", &self.nonce),
            ("code_challenge_method", "S256"),
            ("code_challenge", &digest),
        ]);
        if new {
            url.query_pairs_mut()
                .append_pair("agent_name_hint", "MagicHands");
        } else if !old.id_token.is_empty() {
            url.query_pairs_mut()
                .append_pair("id_token_hint", &old.id_token);
        }
        Ok(url)
    }
    fn callback(&self, path: &str, old: &Account) -> Result<(String, String)> {
        if !path.starts_with("/auth/callback?") {
            return Err(BAD);
        }
        let url = Url::parse(&format!("http://127.0.0.1{path}")).map_err(|_| BAD)?;
        let mut args = std::collections::HashMap::new();
        for (key, val) in url.query_pairs() {
            if args.insert(key.to_string(), val.to_string()).is_some() {
                return Err(BAD);
            }
        }
        if args.get("state") != Some(&self.state) {
            return Err(BAD);
        }
        if args.contains_key("error") {
            return Err(DENIED);
        }
        let id = args
            .remove("client_id")
            .unwrap_or_else(|| old.client.clone());
        if id.is_empty()
            || id == NEW
            || id.len() > 256
            || (!old.client.is_empty() && id != old.client)
        {
            return Err(BAD);
        }
        let code = args.remove("code").filter(|s| !s.is_empty()).ok_or(BAD)?;
        Ok((id, code))
    }
    async fn receive(&self, listener: TcpListener, old: &Account) -> Result<(String, String)> {
        loop {
            let (mut tcp, _) = listener.accept().await.map_err(|_| BAD)?;
            let mut line = String::new();
            let read = BufReader::new((&mut tcp).take(16384));
            let mut read = read;
            let Ok(Ok(_)) = timeout(Duration::from_secs(3), read.read_line(&mut line)).await else {
                continue;
            };
            let mut pieces = line.split_whitespace();
            if pieces.next() != Some("GET") {
                continue;
            }
            let reply = self.callback(pieces.next().unwrap_or(""), old);
            let msg = if reply.is_ok() {
                "MagicHands received the callback. Return to the app to finish."
            } else {
                "Sign-in was not completed."
            };
            let _=tcp.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{msg}").as_bytes()).await;
            if !matches!(reply, Err(BAD)) {
                return reply;
            }
        }
    }
}
async fn metadata(client: &Client, key: &str) -> Result<Url> {
    let data = read(client.get(OPENID), false).await?;
    let v: Value = serde_json::from_slice(&data).map_err(|_| BAD)?;
    if v["issuer"] != ISS {
        return Err(BAD);
    }
    let url = Url::parse(v[key].as_str().ok_or(BAD)?).map_err(|_| BAD)?;
    if url.origin().ascii_serialization() != ISS {
        return Err(BAD);
    }
    Ok(url)
}
fn decode(s: &str) -> Result<Vec<u8>> {
    B64.decode(s).map_err(|_| BAD)
}
fn claims(v: &Value, id: &str, nonce: Option<&str>, subject: &str) -> Result<String> {
    let aud = &v["aud"];
    let multi = aud
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x == id) && (a.len() == 1 || v["azp"] == id));
    let sub = v["sub"].as_str().filter(|s| !s.is_empty()).ok_or(BAD)?;
    if v["iss"] != ISS
        || (aud != id && !multi)
        || v["exp"].as_u64().unwrap_or(0) <= now()
        || v["nbf"].as_u64().is_some_and(|ts| ts > now() + 60)
        || nonce.is_some_and(|n| v["nonce"] != n)
        || (!subject.is_empty() && sub != subject)
    {
        return Err(BAD);
    }
    Ok(sub.into())
}
fn verify(
    token: &str,
    keys: &Value,
    id: &str,
    nonce: Option<&str>,
    subject: &str,
) -> Result<String> {
    let (signed, sig) = token.rsplit_once('.').ok_or(BAD)?;
    let (header, body) = signed.split_once('.').ok_or(BAD)?;
    let h: Value = serde_json::from_slice(&decode(header)?).map_err(|_| BAD)?;
    let kid = h["kid"].as_str().ok_or(BAD)?;
    if h["alg"] != "RS256" || h.get("crit").is_some() {
        return Err(BAD);
    }
    let k = keys["keys"]
        .as_array()
        .ok_or(BAD)?
        .iter()
        .find(|k| {
            k["kid"] == kid
                && k["kty"] == "RSA"
                && k["use"].as_str().is_none_or(|u| u == "sig")
                && k["alg"].as_str().is_none_or(|a| a == "RS256")
        })
        .ok_or(BAD)?;
    let key = signature::RsaPublicKeyComponents {
        n: decode(k["n"].as_str().ok_or(BAD)?)?,
        e: decode(k["e"].as_str().ok_or(BAD)?)?,
    };
    key.verify(
        &signature::RSA_PKCS1_2048_8192_SHA256,
        signed.as_bytes(),
        &decode(sig)?,
    )
    .map_err(|_| BAD)?;
    let payload = serde_json::from_slice(&decode(body)?).map_err(|_| BAD)?;
    claims(&payload, id, nonce, subject)
}
fn rotated(
    v: &Value,
    old: &Account,
    id: &str,
    subject: String,
    refreshing: bool,
) -> Result<Account> {
    let field = |k: &str| v[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    if !field("token_type").is_some_and(|s| s.eq_ignore_ascii_case("bearer")) {
        return Err(INVALID);
    }
    let scope = match (field("scope"), refreshing) {
        (Some(s), _) => s,
        (None, true) => old.scope.clone(),
        _ => return Err(BAD),
    };
    let refresh = field("refresh_token").unwrap_or_default();
    if refreshing && (refresh.is_empty() || refresh == old.refresh) {
        return Err("The provider did not rotate the refresh token. Sign in again.");
    }
    let ttl = v["expires_in"]
        .as_u64()
        .filter(|s| *s > 0 && *s <= 86400)
        .ok_or(BAD)?;
    Ok(Account {
        client: id.into(),
        host: old.host.clone(),
        subject,
        scope,
        access: field("access_token").ok_or(BAD)?,
        refresh,
        expires: now() + ttl,
        earliest: v["earliest_refresh_at"].as_u64().unwrap_or_default(),
        id_token: field("id_token").unwrap_or_else(|| old.id_token.clone()),
    })
}
async fn exchange(
    client: &Client,
    old: &Account,
    id: &str,
    form: &[(&str, &str)],
    nonce: Option<&str>,
) -> Result<Account> {
    let bytes = read(client.post(TOKEN).form(form), false).await?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
    let subject = if let Some(token) = v["id_token"].as_str() {
        let url = metadata(client, "jwks_uri").await?;
        let keys: Value =
            serde_json::from_slice(&read(client.get(url), false).await?).map_err(|_| BAD)?;
        verify(token, &keys, id, nonce, &old.subject)?
    } else if nonce.is_none() && !old.subject.is_empty() {
        old.subject.clone()
    } else {
        return Err(BAD);
    };
    rotated(&v, old, id, subject, nonce.is_none())
}
pub async fn login(
    client: &Client,
    old: &Account,
    open: impl FnOnce(&str) -> Result<()>,
) -> Result<Account> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|_| "Loopback sign-in listener unavailable.")?;
    let attempt = Attempt::new(listener.local_addr().map_err(|_| NETWORK)?.port())?;
    open(attempt.url(old)?.as_str())?;
    let (id, code) = timeout(Duration::from_secs(180), attempt.receive(listener, old))
        .await
        .map_err(|_| "Sign-in timed out.")??;
    exchange(
        client,
        old,
        &id,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("client_id", &id),
            ("code_verifier", &attempt.verifier),
            ("redirect_uri", &attempt.redirect),
            ("resource", RESOURCE),
        ],
        Some(&attempt.nonce),
    )
    .await
}
pub async fn refresh(client: &Client, old: &Account) -> Result<Account> {
    if old.refresh.is_empty() || !old.granted() {
        return Err(SIGN_IN);
    }
    exchange(
        client,
        old,
        &old.client,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &old.client),
            ("refresh_token", &old.refresh),
            ("resource", RESOURCE),
        ],
        None,
    )
    .await
}
pub async fn revoke(client: &Client, old: &Account) -> Result<()> {
    if old.refresh.is_empty() {
        return Ok(());
    }
    let url = metadata(client, "revocation_endpoint").await?;
    read(
        client.post(url).form(&[
            ("token", old.refresh.as_str()),
            ("token_type_hint", "refresh_token"),
            ("client_id", &old.client),
        ]),
        false,
    )
    .await?;
    Ok(())
}

#[cfg(test)]
#[path = "oauth_tests.rs"]
mod tests;
