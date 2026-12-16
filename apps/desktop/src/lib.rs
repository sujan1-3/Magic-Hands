//! Shared entry point. No device or provider commands are registered in M0.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
