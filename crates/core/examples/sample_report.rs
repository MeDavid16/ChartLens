//! Dev tool: turn an extraction JSON (as a model would return) into a report JSON.
//! `cargo run -p chartlens-core --example sample_report -- extraction.json`
fn main() {
    let path = std::env::args().nth(1).expect("usage: sample_report <extraction.json>");
    let text = std::fs::read_to_string(path).expect("read file");
    let (ex, notes) = chartlens_core::parse::parse_extraction(&text).expect("parse");
    let q = chartlens_core::imaging::ImageQuality { sharpness: 0.8, contrast: 0.7, score: 0.76 };
    let r = chartlens_core::report::assemble(ex, notes, &q, chartlens_core::report::Mode::Professional, "Ollama (this computer)");
    println!("{}", serde_json::to_string_pretty(&r).unwrap());
}
