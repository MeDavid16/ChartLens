//! User settings (no secrets — keys live in the OS keyring).
use crate::ai::{ProviderConfig, ProviderKind};
use crate::report::Mode;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Ollama tags verified 2026-12-09 (Qwen3-VL needs Ollama 0.12.7+). "-instruct"
/// avoids the slower "thinking" variants.
pub const MODEL_LARGE: &str = "qwen3-vl:32b-instruct";
pub const MODEL_SMALL: &str = "qwen3-vl:8b-instruct";
/// Gemini model with a free tier, verified 2026-12-09.
pub const MODEL_GEMINI: &str = "gemini-3.8-flash";
pub const MODEL_CLAUDE: &str = "claude-sonnet-5-5";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub theme: String,
    pub mode: Mode,
    pub local_only: bool,
    pub daily_cap_usd: f64,
    pub providers: Vec<ProviderConfig>,
    pub first_launch_done: bool,
    pub keep_history: bool,
    pub compact_on_top: bool,
}

fn local(id: &str, label: &str, endpoint: &str, model: &str) -> ProviderConfig {
    ProviderConfig { id: id.into(), kind: ProviderKind::Local, label: label.into(), endpoint: endpoint.into(), model: model.into(),
        enabled: true, paid: false, usd_per_mtok_in: 0.0, usd_per_mtok_out: 0.0 }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: "CommandOrControl+Shift+C".into(),
            theme: "dark".into(),
            mode: Mode::Professional,
            local_only: false,
            daily_cap_usd: 0.0,
            providers: vec![
                local("local", "Ollama (this computer)", "http://localhost:11434/v1", MODEL_SMALL),
                ProviderConfig { id: "gemini".into(), kind: ProviderKind::Gemini, label: "Gemini (free tier)".into(),
                    endpoint: "https://generativelanguage.googleapis.com/v1beta".into(), model: MODEL_GEMINI.into(),
                    enabled: true, paid: false, usd_per_mtok_in: 0.0, usd_per_mtok_out: 0.0 },
                ProviderConfig { id: "claude".into(), kind: ProviderKind::Anthropic, label: "Claude (paid)".into(),
                    endpoint: "https://api.anthropic.com/v1".into(), model: MODEL_CLAUDE.into(),
                    enabled: false, paid: true, usd_per_mtok_in: 3.0, usd_per_mtok_out: 15.0 },
            ],
            first_launch_done: false,
            keep_history: true,
            compact_on_top: true,
        }
    }
}

/// Ready-made local-model settings for David's machines. `<host>` is replaced by the user.
pub fn presets() -> Vec<(&'static str, ProviderConfig)> {
    vec![
        ("RTX 5090 desktop (32 GB) — largest model", local("local", "Ollama (this computer)", "http://localhost:11434/v1", MODEL_LARGE)),
        ("12–16 GB GPU or Mac mini M4", local("local", "Ollama (this computer)", "http://localhost:11434/v1", MODEL_SMALL)),
        ("Use my desktop over the home network", local("local", "Ollama (desktop over network)", "http://<host>:11434/v1", MODEL_LARGE)),
        ("LM Studio on this computer", local("local", "LM Studio (this computer)", "http://localhost:1234/v1", MODEL_SMALL)),
    ]
}

pub fn load_settings(dir: &Path) -> Settings {
    std::fs::read_to_string(dir.join("settings.json")).ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_settings(dir: &Path, s: &Settings) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("settings.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(s)?)?;
    std::fs::rename(tmp, dir.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_default_cap_zero_and_local_first() {
        let s = Settings::default();
        assert_eq!(s.daily_cap_usd, 0.0);
        assert_eq!(s.hotkey, "CommandOrControl+Shift+C");
        let kinds: Vec<ProviderKind> = s.providers.iter().map(|p| p.kind).collect();
        assert_eq!(kinds, vec![ProviderKind::Local, ProviderKind::Gemini, ProviderKind::Anthropic]);
        assert!(s.providers[2].paid && !s.providers[2].enabled);
        assert!(!s.providers[0].paid && !s.providers[1].paid);
    }

    #[test]
    fn save_load_roundtrip_without_secrets() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings::default();
        s.local_only = true;
        save_settings(dir.path(), &s).unwrap();
        assert_eq!(load_settings(dir.path()), s);
        let raw = std::fs::read_to_string(dir.path().join("settings.json")).unwrap();
        assert!(!raw.to_lowercase().contains("api_key") && !raw.contains("secret"));
    }

    #[test]
    fn corrupt_or_missing_settings_fall_back_to_default() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load_settings(dir.path()), Settings::default());
        std::fs::write(dir.path().join("settings.json"), "{not json").unwrap();
        assert_eq!(load_settings(dir.path()), Settings::default());
    }

    #[test]
    fn presets_cover_each_machine() {
        let names: Vec<&str> = presets().iter().map(|(n, _)| *n).collect();
        assert!(names.iter().any(|n| n.contains("5090")));
        assert!(names.iter().any(|n| n.contains("M4")));
        assert!(names.iter().any(|n| n.contains("network")));
    }
}
