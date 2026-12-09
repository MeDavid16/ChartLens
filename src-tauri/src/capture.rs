//! Snipping-tool style capture: freeze every monitor, show one overlay window per
//! monitor, crop the boxed region, hand it to the main window.
use crate::state::{log, AppState};
use std::sync::atomic::Ordering;
use chartlens_core::imaging::{crop, selection_to_image, MonitorGeom};
use image::{codecs::png::{CompressionType, FilterType, PngEncoder}, ImageEncoder, RgbaImage};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

pub fn png_fast(img: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    let enc = PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Sub);
    let _ = enc.write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgba8);
    out
}

pub fn data_url(png: &[u8]) -> String {
    use base64::Engine;
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

fn grab_all() -> Result<Vec<(MonitorGeom, RgbaImage)>, String> {
    let monitors = xcap::Monitor::all().map_err(|e| format!("Could not list monitors: {e}"))?;
    let mut out = Vec::new();
    for m in monitors {
        let geom = MonitorGeom {
            x: m.x().map_err(|e| e.to_string())?, y: m.y().map_err(|e| e.to_string())?,
            width: m.width().map_err(|e| e.to_string())?, height: m.height().map_err(|e| e.to_string())?,
            scale: m.scale_factor().map_err(|e| e.to_string())? as f64,
        };
        let img = m.capture_image().map_err(|e| format!("Screen capture failed: {e}. On macOS, allow ChartLens AI under System Settings → Privacy & Security → Screen Recording."))?;
        out.push((geom, img));
    }
    if out.is_empty() { return Err("No monitors found.".into()); }
    Ok(out)
}

/// xcap reports physical pixels on Windows but points (logical) on macOS.
fn place(w: &tauri::WebviewWindow, g: &MonitorGeom) {
    if cfg!(target_os = "macos") {
        let _ = w.set_position(tauri::LogicalPosition::new(g.x as f64, g.y as f64));
        let _ = w.set_size(tauri::LogicalSize::new(g.width as f64, g.height as f64));
    } else {
        let _ = w.set_position(PhysicalPosition::new(g.x, g.y));
        let _ = w.set_size(PhysicalSize::new(g.width, g.height));
    }
}

pub async fn start(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    // Claim the capture before any await so a double press cannot start two.
    if state.capturing.swap(true, Ordering::SeqCst) { return Ok(()); }
    let res = open_overlays(&app).await;
    if let Err(e) = &res {
        log(&state.dir, e);
        close_overlays(&app);
        show_main(&app);
    }
    res
}

async fn open_overlays(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    if let Some(main) = app.get_webview_window("main") { let _ = main.hide(); }
    tokio::time::sleep(std::time::Duration::from_millis(180)).await; // let the window disappear
    let grabbed = tokio::task::spawn_blocking(grab_all).await.map_err(|e| e.to_string())??;
    let geoms: Vec<MonitorGeom> = grabbed.iter().map(|(g, _)| *g).collect();
    *state.frozen.lock().unwrap() = grabbed;
    for (i, g) in geoms.iter().enumerate() {
        let w = WebviewWindowBuilder::new(app, format!("overlay-{i}"), WebviewUrl::App(format!("index.html#/overlay?i={i}").into()))
            .title("ChartLens capture").decorations(false).always_on_top(true).skip_taskbar(true)
            .resizable(false).shadow(false).visible(false).focused(true)
            .build().map_err(|e| e.to_string())?;
        place(&w, g);
        let _ = w.show();
        if i == 0 { let _ = w.set_focus(); }
    }
    Ok(())
}

pub fn overlay_image(app: &AppHandle, i: usize) -> Result<String, String> {
    let state = app.state::<AppState>();
    let frozen = state.frozen.lock().unwrap();
    let (_, img) = frozen.get(i).ok_or("Capture is no longer open.")?;
    Ok(data_url(&png_fast(img)))
}

fn close_overlays(app: &AppHandle) {
    for (label, w) in app.webview_windows() { if label.starts_with("overlay-") { let _ = w.close(); } }
    let state = app.state::<AppState>();
    state.frozen.lock().unwrap().clear();
    state.capturing.store(false, Ordering::SeqCst);
}

pub fn show_main(app: &AppHandle) {
    if let Some(m) = app.get_webview_window("main") { let _ = m.show(); let _ = m.unminimize(); let _ = m.set_focus(); }
}

pub fn finish(app: &AppHandle, i: usize, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    let png = {
        let state = app.state::<AppState>();
        let frozen = state.frozen.lock().unwrap();
        let (geom, img) = frozen.get(i).ok_or("Capture is no longer open.")?;
        // The overlay's CSS pixels map to physical pixels by the window's scale factor.
        let scale = app.get_webview_window(&format!("overlay-{i}")).and_then(|w| w.scale_factor().ok()).unwrap_or(geom.scale);
        let rect = selection_to_image(&MonitorGeom { scale, ..*geom }, (img.width(), img.height()), x, y, w, h);
        png_fast(&crop(img, rect))
    };
    close_overlays(app);
    show_main(app);
    app.emit_to("main", "image-ready", data_url(&png)).map_err(|e| e.to_string())
}

pub fn cancel(app: &AppHandle) { close_overlays(app); show_main(app); }
