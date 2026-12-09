// Prevents an extra console window on Windows in release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    chartlens_app_lib::bench::mark_start(std::env::args().any(|a| a == "--bench"));
    chartlens_app_lib::run()
}
