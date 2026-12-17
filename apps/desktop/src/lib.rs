//! Native credentials and network access are available only to the bundled UI.
#[cfg(windows)]
mod control;
mod providers;
mod vault;
#[cfg(windows)]
mod voice;

#[cfg(windows)]
#[tauri::command]
async fn windows_task(
    window: tauri::WebviewWindow,
    proposal: String,
    exclusions: String,
    capture: bool,
) -> Result<String, &'static str> {
    use tauri::Manager;
    providers::trusted(&window)?;
    let owner = window.hwnd().map_err(|_| "Window unavailable.")?.0 as usize;
    let folder = window
        .path()
        .app_local_data_dir()
        .map_err(|_| "Local application data is unavailable.")?;
    tauri::async_runtime::spawn_blocking(move || {
        magichands_platform_win::run(owner, &folder, &proposal, &exclusions, capture)
    })
    .await
    .map_err(|_| "Windows task stopped.")?
}
#[cfg(windows)]
#[tauri::command]
fn stop_windows() {
    magichands_platform_win::stop()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().manage(providers::Router::default());
    #[cfg(windows)]
    let builder = builder
        .manage(voice::Voice::default())
        .manage(control::Selection::default())
        .invoke_handler(tauri::generate_handler![
            control::pick_window,
            control::discard_pick,
            control::control_window,
            voice::speech_local,
            voice::speech_stream,
            voice::speech_cancel,
            providers::provider_request,
            providers::cancel_provider,
            windows_task,
            stop_windows
        ]);
    #[cfg(not(windows))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        providers::provider_request,
        providers::cancel_provider
    ]);
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry, serde_json::Value>::new("mh-vault")
            .setup(|app, api| {
                use tauri::Manager;
                let bridge =
                    api.register_android_plugin("dev.magichands.preview", "VaultPlugin")?;
                app.manage(vault::Store(bridge));
                Ok(())
            })
            .build(),
    );
    builder
        .run(tauri::generate_context!())
        .expect("MagicHands could not start the application shell");
}

#[cfg(test)]
mod tests {
    #[test]
    fn preview_has_one_visible_window_and_a_distinct_id() {
        let context: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let config = context.config();
        assert!(config.identifier.ends_with(".preview"));
        assert_eq!(config.app.windows.len(), 1);
        let window = &config.app.windows[0];
        assert!(window.visible);
        assert_eq!(window.title, "MagicHands");
    }
}
