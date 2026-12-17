//! One-use selection, one foreground worker, no caller-supplied handles or actions.
use crate::{providers::trusted, vault};
use magichands_core::supervised::Mode;
use magichands_platform_win::supervised::{self as win, Options, Pick, Report};
use magichands_providers::{self as api, Provider, Result, Route};
use serde::Deserialize;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tauri::{AppHandle, State, WebviewWindow};

#[derive(Default)]
pub struct Selection {
    next: AtomicU64,
    active: Mutex<Option<(u64, Pick)>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    ticket: u64,
    mode: Mode,
    goal: String,
    exclusions: String,
    image: bool,
    limit: usize,
    model: String,
    route: Route,
}

#[tauri::command]
pub async fn pick_window(
    window: WebviewWindow,
    state: State<'_, Selection>,
    point: bool,
    exclusions: String,
) -> Result<serde_json::Value> {
    trusted(&window)?;
    if !window.is_focused().unwrap_or(false) || exclusions.len() > 2048 {
        return Err("Choose a window from MagicHands.");
    }
    let serial = win::epoch();
    let ticket = state.next.fetch_add(1, Ordering::SeqCst) + 1;
    state
        .active
        .lock()
        .map_err(|_| "Selection unavailable.")?
        .take();
    tokio::time::sleep(Duration::from_secs(5)).await;
    let pick = tauri::async_runtime::spawn_blocking(move || win::pick(point, exclusions, serial))
        .await
        .map_err(|_| "Cannot inspect this app.")??;
    let label = pick.description();
    let mut guard = state.active.lock().map_err(|_| "Selection unavailable.")?;
    if ticket != state.next.load(Ordering::SeqCst) || win::epoch() != serial {
        return Err("Selection expired.");
    }
    *guard = Some((ticket, pick));
    Ok(serde_json::json!({"ticket":ticket,"label":label}))
}
#[tauri::command]
pub fn discard_pick(window: WebviewWindow, state: State<'_, Selection>) -> Result<()> {
    trusted(&window)?;
    state.next.fetch_add(1, Ordering::SeqCst);
    state
        .active
        .lock()
        .map_err(|_| "Selection unavailable.")?
        .take();
    Ok(())
}

#[tauri::command]
pub async fn control_window(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, Selection>,
    request: Request,
) -> Result<Report> {
    trusted(&window)?;
    let serial = win::epoch();
    let owner = window.hwnd().map_err(|_| "Window unavailable.")?.0 as usize;
    let pick = state
        .active
        .lock()
        .map_err(|_| "Selection unavailable.")?
        .take()
        .filter(|(id, _)| *id == request.ticket)
        .ok_or("Pick a fresh target window.")?
        .1;
    let Request {
        mode,
        goal,
        exclusions,
        image,
        limit,
        model,
        route,
        ..
    } = request;
    if route.provider == Provider::Plan || !api::valid_model(&model) {
        return Err("Choose an API model or local model.");
    }
    let key = {
        let _guard = vault::lock(&app)?;
        vault::read(&app, &route.slot()?)?
    };
    if key.is_empty() && route.provider != Provider::Compatible {
        return Err("Save your provider key in Models first.");
    }
    let destination = format!("{} · {}", route.base()?, model);
    let client = api::client()?;
    let runtime = tauri::async_runtime::handle();
    tauri::async_runtime::spawn_blocking(move || {
        let config = Options {
            owner,
            mode,
            task: &goal,
            destination: &destination,
            share_image: image,
            exclusions: &exclusions,
            serial,
            limit,
        };
        win::run(pick, config, |turn, frame| {
            runtime.block_on(async {
                let call = api::supervised::step(&client, &route, &key, &model, turn, frame);
                tokio::pin!(call);
                let deadline = tokio::time::sleep(Duration::from_secs(45));
                tokio::pin!(deadline);
                loop {
                    tokio::select! {
                        result=&mut call=>return Ok(result?.script),
                        _=tokio::time::sleep(Duration::from_millis(30))=>win::live(serial)?,
                        _=&mut deadline=>return Err("Planner timed out. No automatic retry."),
                    }
                }
            })
        })
    })
    .await
    .map_err(|_| "Control worker stopped. Inspect the app.")?
}
