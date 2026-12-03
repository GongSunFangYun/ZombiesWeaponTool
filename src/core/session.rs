use super::lang::Lang;
use crate::tfmt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct SessionState {
    #[serde(default)]
    pub last_config: Option<String>,
    #[serde(default)]
    pub last_router: Option<String>,
    #[serde(default)]
    pub router_index: usize,
    #[serde(default)]
    pub language: Option<Lang>,
}

pub fn state_path() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".zwt")
}

pub fn load_from(path: &Path) -> Option<SessionState> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_to(path: &Path, state: &SessionState) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| io::Error::other(tfmt!("zwt.session.error.serialize", e)))?;
    fs::write(path, json)
}
#[cfg(test)]
#[path = "../tests/test_session.rs"]
mod tests;
