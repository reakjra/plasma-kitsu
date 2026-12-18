use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use dirs::data_dir;

const DEFAULT_DATA_DIRS: &str = "/usr/local/share:/usr/share";

#[derive(Debug, Default)]
pub struct AppIcons {
    by_identity: HashMap<String, String>,
    by_command: HashMap<String, String>,
}

impl AppIcons {
    pub fn installed() -> Self {
        let system = env::var("XDG_DATA_DIRS")
            .ok()
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| DEFAULT_DATA_DIRS.into());
        Self::from_dirs(
            data_dir()
                .into_iter()
                .chain(env::split_paths(&system))
                .map(|dir| dir.join("applications")),
        )
    }

    fn from_dirs(dirs: impl IntoIterator<Item = PathBuf>) -> Self {
        let mut icons = Self::default();
        for entry in dirs.into_iter().filter_map(|dir| fs::read_dir(dir).ok()) {
            for path in entry.flatten().map(|file| file.path()) {
                if path
                    .extension()
                    .is_some_and(|extension| extension == "desktop")
                    && let Ok(body) = fs::read_to_string(&path)
                {
                    icons.add(&path, &body);
                }
            }
        }
        icons
    }

    fn add(&mut self, path: &Path, body: &str) {
        let fields: HashMap<_, _> = body
            .lines()
            .skip_while(|line| line.trim() != "[Desktop Entry]")
            .skip(1)
            .take_while(|line| !line.starts_with('['))
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim(), value.trim()))
            .collect();
        let Some(icon) = fields.get("Icon").filter(|icon| !icon.is_empty()) else {
            return;
        };

        let id = path.file_stem().and_then(|stem| stem.to_str());
        let identities = [
            fields.get("Name").copied(),
            fields.get("StartupWMClass").copied(),
            id,
            id.and_then(|id| id.rsplit('.').next()),
        ];
        for identity in identities.into_iter().flatten() {
            remember(&mut self.by_identity, identity, icon);
        }

        let command = fields
            .get("Exec")
            .and_then(|exec| exec.split_whitespace().next())
            .and_then(|program| program.trim_matches('"').rsplit('/').next());
        if let Some(command) = command {
            remember(&mut self.by_command, command, icon);
        }
    }

    pub fn find<'a>(&self, names: impl IntoIterator<Item = &'a str> + Clone) -> Option<&str> {
        [&self.by_identity, &self.by_command]
            .into_iter()
            .find_map(|icons| {
                names
                    .clone()
                    .into_iter()
                    .find_map(|name| icons.get(&name.to_lowercase()))
            })
            .map(String::as_str)
    }
}

fn remember(icons: &mut HashMap<String, String>, name: &str, icon: &str) {
    icons
        .entry(name.to_lowercase())
        .or_insert_with(|| icon.into());
}
