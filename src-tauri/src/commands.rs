//! Commands the UI calls. Keys never leave Rust; the UI only learns whether a key is saved.
use crate::capture;
use crate::state::{log, AppState};
use chartlens_core::ai::{build, AiProvider};
use chartlens_core::pipeline::{analyze as run_analysis, AnalyzeRequest, ChainError, ChainPolicy, PipelineError, Stage};
use chartlens_core::report::{Mode, Report};
use chartlens_core::secrets::SecretStore;
use chartlens_core::settings::{presets, save_settings, Settings};
use chartlens_core::store::HistoryItem;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Serialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CmdError {
    Message { message: String },
    NeedsConsent { message: String, label: String, est_usd: f64 },
}
impl From<String> for CmdError { fn from(message: String) -> Self { CmdError::Message { message } } }
impl From<&str> for CmdError { fn from(m: &str) -> Self { CmdError::Message { message: m.into() } } }
type Res<T> = Result<T, CmdError>;

#[derive(Serialize)]
pub struct AnalyzeResult { pub report: Report, pub image: String }

fn decode_b64(s: &str) -> Res<Vec<u8>> {
    use base64::Engine;
    let raw = s.split_once(',').map(|(_, b)| b).unwrap_or(s);
    base64::engine::general_purpose::STANDARD.decode(raw.trim()).map_err(|_| "The image data could not be read.".into())
}

fn providers(st: &AppState, s: &Settings) -> Vec<Box<dyn AiProvider>> {
    s.providers.iter().map(|p| build(p, st.secrets.get(&p.secret_name()))).collect()
}

#[tauri::command]
pub async fn start_capture(app: AppHandle) -> Res<()> { capture::start(app).await.map_err(Into::into) }

#[tauri::command]
pub fn overlay_image(app: AppHandle, i: usize) -> Res<String> { capture::overlay_image(&app, i).map_err(Into::into) }

#[tauri::command]
pub fn finish_capture(app: AppHandle, i: usize, x: f64, y: f64, w: f64, h: f64) -> Res<()> { capture::finish(&app, i, x, y, w, h).map_err(Into::into) }

#[tauri::command]
pub fn cancel_capture(app: AppHandle) { capture::cancel(&app) }

#[tauri::command]
pub async fn analyze(app: AppHandle, st: State<'_, AppState>, image_b64: String, mode: Mode, ticker: Option<String>, allow_usd: Option<f64>) -> Res<AnalyzeResult> {
    let bytes = decode_b64(&image_b64)?;
    let settings = st.settings.lock().unwrap().clone();
    let provs = providers(&st, &settings);
    let policy = ChainPolicy { local_only: settings.local_only, daily_cap_usd: settings.daily_cap_usd, extra_allowance_usd: allow_usd.unwrap_or(0.0).max(0.0) };
    let req = AnalyzeRequest { image: bytes, mode, manual_ticker: ticker };
    let emit = |s: Stage| { let _ = app.emit_to("main", "analyze-progress", s); };
    match run_analysis(req, &provs, &policy, &st.store, emit).await {
        Ok((report, png)) => {
            if settings.keep_history { if let Err(e) = st.store.save_report(&report, &png) { log(&st.dir, &format!("history save failed: {e}")); } }
            Ok(AnalyzeResult { image: capture::data_url(&png), report })
        }
        Err(PipelineError::Ai(ChainError::NeedsPaidConsent { label, est_usd, attempts })) => {
            log(&st.dir, &format!("needs consent for {label}: {attempts:?}"));
            Err(CmdError::NeedsConsent { message: format!("Your local AI and Gemini were unavailable. {label} would cost about ${est_usd:.2} for this chart."), label, est_usd })
        }
        Err(e) => { log(&st.dir, &format!("analysis failed: {e}")); Err(e.to_string().into()) }
    }
}

#[tauri::command]
pub fn get_settings(st: State<'_, AppState>) -> Settings { st.settings.lock().unwrap().clone() }

#[tauri::command]
pub fn save_settings_cmd(app: AppHandle, st: State<'_, AppState>, settings: Settings) -> Res<()> {
    // Register a changed hotkey first; if it is refused, keep the old one working and save nothing.
    let old_hotkey = st.settings.lock().unwrap().hotkey.clone();
    if old_hotkey != settings.hotkey {
        if let Err(e) = crate::register_hotkey(&app, &settings.hotkey) {
            let _ = crate::register_hotkey(&app, &old_hotkey);
            return Err(e.into());
        }
    }
    save_settings(&st.dir, &settings).map_err(|e| e.to_string())?;
    *st.settings.lock().unwrap() = settings;
    Ok(())
}

#[tauri::command]
pub fn get_presets() -> Vec<(String, chartlens_core::ai::ProviderConfig)> { presets().into_iter().map(|(n, p)| (n.to_string(), p)).collect() }

#[tauri::command]
pub fn set_secret(st: State<'_, AppState>, name: String, value: String) -> Res<()> {
    let v = value.trim();
    if v.is_empty() { return st.secrets.delete(&name).map_err(Into::into); }
    st.secrets.set(&name, v).map_err(Into::into)
}

#[tauri::command]
pub fn has_secret(st: State<'_, AppState>, name: String) -> bool { st.secrets.get(&name).is_some() }

#[tauri::command]
pub fn delete_secret(st: State<'_, AppState>, name: String) -> Res<()> { st.secrets.delete(&name).map_err(Into::into) }

#[tauri::command]
pub async fn test_provider(st: State<'_, AppState>, id: String) -> Res<String> {
    let cfg = st.settings.lock().unwrap().providers.iter().find(|p| p.id == id).cloned().ok_or("Unknown provider")?;
    if cfg.paid { return Ok(format!("{} is configured. It is not test-called because it is a paid provider.", cfg.label)); }
    let p = build(&cfg, st.secrets.get(&cfg.secret_name()));
    let t = std::time::Instant::now();
    match p.text("Reply with the JSON object {\"ok\": true} and nothing else.", "ping").await {
        Ok(_) => Ok(format!("{} answered in {:.1} s using {}.", cfg.label, t.elapsed().as_secs_f64(), cfg.model)),
        Err(e) => Err(format!("{}: {e}", cfg.label).into()),
    }
}

#[tauri::command]
pub fn spent_today(st: State<'_, AppState>) -> f64 { use chartlens_core::ai::chain::SpendLedger; st.store.spent_today() }

#[tauri::command]
pub fn history_list(st: State<'_, AppState>) -> Res<Vec<HistoryItem>> { st.store.list(200).map_err(Into::into) }

#[tauri::command]
pub fn history_load(st: State<'_, AppState>, id: String) -> Res<AnalyzeResult> {
    let (report, png) = st.store.load(&id)?.ok_or("That analysis is no longer in history.")?;
    Ok(AnalyzeResult { report, image: capture::data_url(&png) })
}

#[tauri::command]
pub fn history_delete(st: State<'_, AppState>, id: String) -> Res<()> { st.store.delete(&id).map_err(Into::into) }

#[tauri::command]
pub fn history_delete_all(st: State<'_, AppState>) -> Res<()> { st.store.delete_all().map_err(Into::into) }

#[tauri::command]
pub fn read_clipboard_image(app: AppHandle) -> Res<Option<String>> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    match app.clipboard().read_image() {
        Ok(img) => {
            let rgba = image::RgbaImage::from_raw(img.width(), img.height(), img.rgba().to_vec()).ok_or("Clipboard image was malformed.")?;
            Ok(Some(capture::data_url(&capture::png_fast(&rgba))))
        }
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub fn set_compact(app: AppHandle, st: State<'_, AppState>, on: bool) -> Res<()> {
    let w = app.get_webview_window("main").ok_or("No main window")?;
    let on_top = on && st.settings.lock().unwrap().compact_on_top;
    let size = if on { tauri::LogicalSize::new(380.0, 300.0) } else { tauri::LogicalSize::new(1280.0, 820.0) };
    w.set_min_size(Some(if on { tauri::LogicalSize::new(320.0, 240.0) } else { tauri::LogicalSize::new(760.0, 520.0) })).map_err(|e| e.to_string())?;
    w.set_size(size).map_err(|e| e.to_string())?;
    w.set_always_on_top(on_top).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn disclaimer() -> (String, String) { (chartlens_core::disclaimer::DISCLAIMER.into(), chartlens_core::disclaimer::SCORE_CAPTION.into()) }
