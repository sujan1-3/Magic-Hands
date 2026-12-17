//! Only trusted bundled windows may access the native provider boundary.
use crate::vault;
use magichands_providers as providers;
use providers::{
    Profile, Provider, Result, Role, Route, Switch,
    oauth::{self, Account},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Mutex;
use tauri::{AppHandle, State, WebviewWindow};

const PLAN: &str = "plan-v1";
#[derive(Default)]
pub struct Router(Mutex<Switch>);
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Status,
    Save {
        key: String,
    },
    Forget,
    SignIn,
    SignOut,
    Discover,
    Generate {
        model: String,
        role: Role,
        prompt: String,
        profile: Profile,
    },
}
pub(crate) fn trusted(w: &WebviewWindow) -> Result<()> {
    let url = w.url().map_err(|_| "Cannot determine app origin.")?;
    if w.label() == "main"
        && matches!(
            (url.scheme(), url.host_str()),
            ("http" | "https", Some("tauri.localhost")) | ("tauri", Some("localhost"))
        )
        && url.port().is_none()
    {
        return Ok(());
    }
    Err("Use an installed build for providers. Development and browser previews stay offline.")
}
#[derive(Default, serde::Serialize, Deserialize)]
struct Accounts {
    host: String,
    // Append-only so the numbers shown to the user stay stable across restarts.
    profiles: Vec<Account>,
}
impl Accounts {
    fn read(app: &AppHandle) -> Result<Self> {
        let v = vault::read(app, PLAN)?;
        if v.is_empty() {
            Ok(Self::default())
        } else {
            serde_json::from_str(&v).map_err(|_| "Cannot load the saved accounts.")
        }
    }
    fn persist(&self, app: &AppHandle) -> Result<()> {
        vault::write(
            app,
            PLAN,
            &serde_json::to_string(self).map_err(|_| "Cannot save this account.")?,
        )
    }
    fn select(&self, index: usize) -> Result<Account> {
        if index == 0 {
            return Ok(Account {
                host: self.host.clone(),
                ..Account::default()
            });
        }
        self.profiles
            .get(index - 1)
            .cloned()
            .ok_or("Select a saved ChatGPT profile.")
    }
    fn replace(&mut self, index: usize, next: Account) -> Result<usize> {
        let invalid = "Profile mismatch. No saved account changed.";
        if next.host != self.host || next.client.is_empty() || next.subject.is_empty() {
            return Err(invalid);
        }
        if index == 0 {
            if self.profiles.iter().any(|p| p.client == next.client) {
                return Err("This account is registered. Select its saved profile.");
            }
            self.profiles.push(next);
            Ok(self.profiles.len())
        } else {
            let old = self.profiles.get_mut(index - 1).ok_or(invalid)?;
            if old.client != next.client || old.subject != next.subject {
                return Err(invalid);
            }
            *old = next;
            Ok(index)
        }
    }
    fn summary(&self, index: usize) -> Result<Value> {
        let a = self.select(index)?;
        Ok(
            json!({"saved":!a.access.is_empty(),"granted":a.granted(),"expires":a.expires,"account":index,"accounts":(1..=self.profiles.len()).collect::<Vec<_>>()}),
        )
    }
}

#[test]
fn registrations_stay_separate() {
    let mut db = Accounts {
        host: "this-host".into(),
        profiles: vec![],
    };
    let example = |name: &str| Account {
        host: "this-host".into(),
        client: name.into(),
        subject: "same-person".into(),
        access: format!("example-{name}"),
        ..Account::default()
    };
    assert_eq!(db.replace(0, example("one")), Ok(1));
    assert_eq!(db.replace(0, example("two")), Ok(2));
    assert!(db.replace(1, example("two")).is_err());
    assert!(db.replace(0, example("two")).is_err());
    assert!(db.select(3).is_err());
    assert!(db.select(0).unwrap().access.is_empty());
    let mut signed_out = db.select(1).unwrap();
    signed_out.sign_out();
    db.replace(1, signed_out).unwrap();
    assert_eq!(db.summary(1).unwrap()["saved"], false);
    assert_eq!(db.select(2).unwrap().access, "example-two");
    assert!(!db.summary(2).unwrap().to_string().contains("example-two"));
}
#[tauri::command]
pub fn cancel_provider(window: WebviewWindow, router: State<'_, Router>, seq: u64) -> Result<()> {
    trusted(&window)?;
    router
        .0
        .lock()
        .map_err(|_| "Router unavailable.")?
        .stop(seq);
    Ok(())
}

#[tauri::command]
pub async fn provider_request(
    window: WebviewWindow,
    app: AppHandle,
    router: State<'_, Router>,
    seq: u64,
    route: Route,
    selected: Option<usize>,
    request: Request,
) -> Result<Value> {
    trusted(&window)?;
    let cancel = router
        .0
        .lock()
        .map_err(|_| "Router unavailable.")?
        .begin(seq)?;
    let client = providers::client()?;
    let slot = route.slot()?;
    let plan = route.provider == Provider::Plan;
    let guard = vault::lock(&app)?;
    let index = if plan { selected.unwrap_or(0) } else { 0 };
    let mut db = if plan {
        Accounts::read(&app)?
    } else {
        Accounts::default()
    };
    let mut account = db.select(index)?;
    match request {
        Request::Status => {
            return if plan {
                db.summary(index)
            } else {
                Ok(json!({"saved":!vault::read(&app,&slot)?.is_empty()}))
            };
        }
        Request::Save { key } if !plan => {
            let key = key.trim();
            if key.is_empty() || key.len() > 8192 || !key.bytes().all(|c| c.is_ascii_graphic()) {
                return Err("Invalid API key format.");
            }
            vault::write(&app, &slot, key)?;
            return Ok(json!({"saved":true}));
        }
        Request::Forget if !plan => {
            vault::write(&app, &slot, "")?;
            return Ok(json!({"saved":false}));
        }
        Request::SignIn if plan => {
            account.prepare();
            db.host.clone_from(&account.host);
            db.persist(&app)?;
            let new = cancel
                .run_until_cancelled(oauth::login(&client, &account, |url| {
                    vault::browser(&app, url)
                }))
                .await
                .ok_or("Sign-in cancelled.")??;
            let active = db.replace(index, new)?;
            db.persist(&app)?;
            return db.summary(active);
        }
        Request::SignOut if plan && index != 0 => {
            let revoked = oauth::revoke(&client, &account).await;
            account.sign_out();
            db.replace(index, account)?;
            db.persist(&app)?;
            revoked.map_err(|_|"Signed out locally. Remote revocation could not be confirmed. Check ChatGPT settings.")?;
            return db.summary(index);
        }
        Request::Discover | Request::Generate { .. } => {}
        _ => return Err("Unsupported provider operation."),
    }
    // Never abandon an in-progress refresh halfway through token rotation.
    let key = if plan {
        if account.needs_refresh() {
            account = oauth::refresh(&client, &account).await?;
            db.replace(index, account.clone())?;
            db.persist(&app)?;
        }
        account.bearer()?.to_owned()
    } else {
        vault::read(&app, &slot)?
    };
    drop(db);
    drop(account);
    drop(guard);
    if cancel.is_cancelled() {
        return Err("Request cancelled.");
    }
    let operation = async {
        match request {
            Request::Discover => Ok(json!(providers::list(&client, &route, &key).await?)),
            Request::Generate {
                model,
                role,
                prompt,
                profile,
            } => {
                let output =
                    providers::generate(&client, &route, &key, &model, role, &prompt, &profile)
                        .await?;
                Ok(json!(output))
            }
            _ => Err("Unsupported provider operation."),
        }
    };
    cancel
        .run_until_cancelled(operation)
        .await
        .ok_or("Provider changed. Request cancelled.")?
}
