use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::atomic_file::{read, write};
use crate::paths::expand_tilde;

const DEFAULT_ICON: &str = "article";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteTab {
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default)]
    pub content: String,
    #[serde(flatten)]
    other: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Document {
    tabs: Vec<NoteTab>,
    #[serde(flatten)]
    other: Map<String, Value>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            tabs: vec![NoteTab {
                title: "Notes".into(),
                icon: default_icon(),
                content: String::new(),
                other: Map::new(),
            }],
            other: Map::new(),
        }
    }
}

#[derive(Debug)]
pub struct Notes {
    path: PathBuf,
    on_disk: Option<Vec<u8>>,
    document: Document,
}

impl Notes {
    pub fn open(path: &str) -> Result<Self> {
        let path = expand_tilde(path);
        let path = fs::canonicalize(&path).unwrap_or(path);
        let on_disk = read(&path)?;
        let document = match &on_disk {
            Some(body) => serde_json::from_slice(body)
                .with_context(|| format!("{} is not a notes file", path.display()))?,
            None => Document::default(),
        };
        Ok(Self {
            path,
            on_disk,
            document,
        })
    }

    pub fn tabs(&self) -> &[NoteTab] {
        &self.document.tabs
    }

    pub fn save(&mut self, tabs: Vec<NoteTab>) -> Result<()> {
        ensure!(!tabs.is_empty(), "refusing to save notes without tabs");
        if tabs == self.document.tabs {
            return Ok(());
        }
        self.document.tabs = tabs;
        let body = serde_json::to_vec_pretty(&self.document)?;

        let current = read(&self.path)?;
        if current != self.on_disk
            && let Some(current) = current
        {
            write(&self.path.with_extension("conflict.json"), &current)?;
        }
        write(&self.path, &body)?;
        self.on_disk = Some(body);
        Ok(())
    }
}

fn default_icon() -> String {
    DEFAULT_ICON.into()
}
