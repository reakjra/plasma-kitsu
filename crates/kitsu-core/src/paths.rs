use std::path::PathBuf;

use dirs::{config_dir, home_dir, state_dir};

use crate::APP_NAME;

pub fn settings_file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join(APP_NAME).join("config.toml"))
}

pub fn layout_file() -> Option<PathBuf> {
    state_dir().map(|dir| dir.join(APP_NAME).join("overlay.toml"))
}

pub fn expand_tilde(raw: &str) -> PathBuf {
    raw.strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
        .and_then(|rest| home_dir().map(|home| home.join(rest.trim_start_matches('/'))))
        .unwrap_or_else(|| PathBuf::from(raw))
}
