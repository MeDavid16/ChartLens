//! ChartLens AI desktop shell.
pub mod bench;
mod capture;
mod commands;
mod keyring_store;
mod state;

use chartlens_core::settings::load_settings;
use chartlens_core::store::Store;
use state::AppState;
use std::sync::Mutex;
use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub(crate) fn register_hotkey(app: &tauri::AppHandle, hotkey: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    gs.on_shortcut(hotkey, |app, _sc, ev| {
        if ev.state == ShortcutState::Pressed {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { let _ = capture::start(app).await; });
        }
    }).map_err(|e| format!("Could not register the hotkey {hotkey}: {e}. It may be in use by another app."))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let settings = load_settings(&dir);
            let store = Store::open(&dir.join("chartlens.db")).map_err(std::io::Error::other)?;
            let hotkey = settings.hotkey.clone();
            app.manage(AppState { dir: dir.clone(), settings: Mutex::new(settings), store, secrets: keyring_store::KeyringSecrets, frozen: Mutex::new(Vec::new()), capturing: Default::default() });
            if let Err(e) = register_hotkey(app.handle(), &hotkey) { state::log(&dir, &e); }
            state::log(&dir, "started");
            Ok(())
        })
        .on_page_load(|w, payload| {
            if w.label() == "main" && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) { bench::on_ready(w.app_handle()); }
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_capture, commands::overlay_image, commands::finish_capture, commands::cancel_capture,
            commands::analyze, commands::get_settings, commands::save_settings_cmd, commands::get_presets,
            commands::set_secret, commands::has_secret, commands::delete_secret, commands::test_provider, commands::spent_today,
            commands::history_list, commands::history_load, commands::history_delete, commands::history_delete_all,
            commands::read_clipboard_image, commands::set_compact, commands::disclaimer,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ChartLens AI");
}
