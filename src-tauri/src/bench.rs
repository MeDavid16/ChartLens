//! `ChartLensAI --bench`: start normally, then after the window is ready and the app
//! has idled for 10 s, record startup time, idle memory and screen-capture time to
//! bench.json (next to the executable, or in the app data folder) and quit.
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tauri::Manager;

static START: OnceLock<Instant> = OnceLock::new();
static ENABLED: OnceLock<bool> = OnceLock::new();

pub fn mark_start(enabled: bool) { START.get_or_init(Instant::now); ENABLED.get_or_init(|| enabled); }
pub fn enabled() -> bool { *ENABLED.get().unwrap_or(&false) }

pub fn on_ready(app: &tauri::AppHandle) {
    if !enabled() { return; }
    let startup_ms = START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        let mut sys = sysinfo::System::new();
        let pid = sysinfo::get_current_pid().ok();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        // The WebView runs in child processes; count them too.
        let (mut own, mut total) = (0u64, 0u64);
        for (p, proc_) in sys.processes() {
            let is_self = Some(*p) == pid;
            let is_child = proc_.parent() == pid;
            if is_self { own = proc_.memory(); }
            if is_self || is_child { total += proc_.memory(); }
        }
        let t = Instant::now();
        let capture = xcap::Monitor::all().ok().and_then(|m| m.into_iter().next()).and_then(|m| m.capture_image().ok());
        let capture_ms = capture.map(|_| t.elapsed().as_millis() as i64).unwrap_or(-1);
        let out = serde_json::json!({
            "startup_to_window_ready_ms": startup_ms,
            "idle_memory_app_process_mb": (own as f64 / 1_048_576.0 * 10.0).round() / 10.0,
            "idle_memory_including_webview_children_mb": (total as f64 / 1_048_576.0 * 10.0).round() / 10.0,
            "screen_capture_one_monitor_ms": capture_ms,
            "os": std::env::consts::OS, "arch": std::env::consts::ARCH,
            "measured_at": chrono::Local::now().to_rfc3339(),
            "note": "On Windows the WebView2 runtime processes are shared and are not children of the app; total may undercount them.",
        });
        let text = serde_json::to_string_pretty(&out).unwrap();
        println!("{text}");
        let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let wrote = exe_dir.map(|d| std::fs::write(d.join("bench.json"), &text).is_ok()).unwrap_or(false);
        if !wrote { if let Ok(d) = app.path().app_data_dir() { let _ = std::fs::write(d.join("bench.json"), &text); } }
        app.exit(0);
    });
}
