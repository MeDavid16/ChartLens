//! Shared app state and a tiny redacting file logger.
use chartlens_core::imaging::MonitorGeom;
use chartlens_core::settings::Settings;
use chartlens_core::store::Store;
use image::RgbaImage;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

pub struct AppState {
    pub dir: PathBuf,
    pub settings: Mutex<Settings>,
    pub store: Store,
    pub secrets: crate::keyring_store::KeyringSecrets,
    /// Monitors frozen at the moment the capture hotkey was pressed.
    pub frozen: Mutex<Vec<(MonitorGeom, RgbaImage)>>,
    /// True from the hotkey press until the capture is finished or cancelled.
    pub capturing: AtomicBool,
}

pub fn log(dir: &std::path::Path, msg: &str) {
    let path = dir.join("logs");
    let _ = std::fs::create_dir_all(&path);
    let file = path.join("chartlens.log");
    if std::fs::metadata(&file).map(|m| m.len() > 2_000_000).unwrap_or(false) { let _ = std::fs::rename(&file, path.join("chartlens.old.log")); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(f, "{} {}", chrono::Local::now().to_rfc3339(), chartlens_core::redact::redact(msg));
    }
}
