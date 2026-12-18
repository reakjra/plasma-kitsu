use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::atomic_file::{read, write};
use crate::paths::expand_tilde;

const DEFAULT_KEY: &str = "fps_limit";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LimitFile {
    pub path: String,
    pub key: String,
}

impl Default for LimitFile {
    fn default() -> Self {
        Self {
            path: String::new(),
            key: DEFAULT_KEY.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FpsLimiter {
    pub files: Vec<LimitFile>,
}

impl Default for FpsLimiter {
    fn default() -> Self {
        Self {
            files: vec![LimitFile {
                path: "~/.config/MangoHud/MangoHud.conf".into(),
                ..LimitFile::default()
            }],
        }
    }
}

impl FpsLimiter {
    pub fn apply(&self, limit: u32) -> Vec<String> {
        self.files
            .iter()
            .filter_map(|file| file.apply(limit).err())
            .map(|error| format!("{error:#}"))
            .collect()
    }

    pub fn current(&self) -> Vec<String> {
        let mut limits = Vec::new();
        for limit in self.files.iter().filter_map(|file| file.current().ok()?) {
            if !limits.contains(&limit) {
                limits.push(limit);
            }
        }
        limits
    }
}

impl LimitFile {
    pub fn current(&self) -> Result<Option<String>> {
        Ok(self
            .text()?
            .lines()
            .filter_map(|line| Setting::find(line, &self.key))
            .next_back()
            .map(|setting| setting.value.into()))
    }

    fn apply(&self, limit: u32) -> Result<()> {
        ensure!(!self.key.trim().is_empty(), "{} has no key", self.path);
        let text = self.text()?;
        let limited = with_limit(&text, self.key.trim(), limit);
        if limited == text {
            return Ok(());
        }
        write(&expand_tilde(&self.path), limited.as_bytes())
    }

    fn text(&self) -> Result<String> {
        let body = read(&expand_tilde(&self.path))?
            .with_context(|| format!("{} does not exist", self.path))?;
        String::from_utf8(body).with_context(|| format!("{} is not a text file", self.path))
    }
}

struct Setting<'a> {
    before: &'a str,
    value: &'a str,
    after: &'a str,
}

impl<'a> Setting<'a> {
    fn find(line: &'a str, key: &str) -> Option<Self> {
        let (name, rest) = line.split_once('=')?;
        if name.trim() != key.trim() {
            return None;
        }
        let rest = rest.trim_start_matches([' ', '\t']);
        let value = rest.split('#').next().unwrap_or_default().trim_end();
        Some(Self {
            before: &line[..line.len() - rest.len()],
            value,
            after: &rest[value.len()..],
        })
    }
}

fn with_limit(text: &str, key: &str, limit: u32) -> String {
    let mut found = false;
    let mut limited: String = text
        .split_inclusive('\n')
        .map(|line| match Setting::find(line, key) {
            Some(setting) => {
                found = true;
                format!("{}{limit}{}", setting.before, setting.after)
            }
            None => line.into(),
        })
        .collect();
    if !found {
        if !limited.is_empty() && !limited.ends_with('\n') {
            limited.push('\n');
        }
        limited.push_str(&format!("{key}={limit}\n"));
    }
    limited
}
