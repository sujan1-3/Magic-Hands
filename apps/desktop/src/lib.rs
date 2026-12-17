//! Native credentials and network access are available only to the bundled UI.
mod providers;
mod vault;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .manage(providers::Router::default())
        .invoke_handler(tauri::generate_handler![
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
