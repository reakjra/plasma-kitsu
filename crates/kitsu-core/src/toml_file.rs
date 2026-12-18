use std::fs;
use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::warn;

use crate::atomic_file::write;

pub trait TomlFile: Serialize + DeserializeOwned + Default {
    fn path() -> Option<PathBuf>;

    fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(body) => toml::from_str(&body).unwrap_or_else(|error| {
                warn!("ignoring {}: {error}", path.display());
                let _ = fs::copy(&path, path.with_extension("toml.broken"));
                Self::default()
            }),
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    warn!("cannot read {}: {error}", path.display());
                }
                Self::default()
            }
        }
    }

    fn save(&self) -> Result<()> {
        let path = Self::path().context("no home folder")?;
        write(&path, toml::to_string_pretty(self)?.as_bytes())
    }
}
