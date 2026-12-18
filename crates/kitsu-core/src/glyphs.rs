use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher};
use serde::{Deserialize, Serialize};

use crate::paths::expand_tilde;

const DATA_MARKER: &str = "### DATA ###";
const BUNDLED_SCHEME: &str = "bundled:";

const BUNDLED: [(&str, &str); 3] = [
    ("emoji", include_str!("../glyphs/emoji.txt")),
    ("symbols", include_str!("../glyphs/symbols.txt")),
    ("kaomoji", include_str!("../glyphs/kaomoji.txt")),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlyphSource {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub layout: Layout,
}

impl GlyphSource {
    pub fn defaults() -> Vec<Self> {
        [
            ("Emoji", "emoji", ":", Layout::Grid),
            ("Symbols", "symbols", "<", Layout::Grid),
            ("Kaomoji", "kaomoji", "~", Layout::List),
        ]
        .map(|(name, bundled, prefix, layout)| Self {
            name: name.into(),
            path: format!("{BUNDLED_SCHEME}{bundled}"),
            prefix: prefix.into(),
            layout,
        })
        .to_vec()
    }

    pub fn read(&self) -> io::Result<Vec<Glyph>> {
        if let Some(name) = self.path.strip_prefix(BUNDLED_SCHEME) {
            return BUNDLED
                .iter()
                .find(|(bundled, _)| *bundled == name)
                .map(|(_, body)| parse(body))
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("no bundled glyphs called {name}"),
                    )
                });
        }

        let mut glyphs = Vec::new();
        for file in files_at(&expand_tilde(&self.path))? {
            glyphs.extend(parse(&String::from_utf8_lossy(&fs::read(file)?)));
        }
        Ok(glyphs)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glyph {
    pub text: String,
    pub label: String,
}

impl Glyph {
    fn from_line(line: &str) -> Option<Self> {
        let line = line.trim();
        let (text, label) = line
            .split_once('\t')
            .or_else(|| line.split_once(char::is_whitespace))
            .unwrap_or((line, ""));
        let text = text.trim();
        (!text.is_empty()).then(|| Self {
            text: text.into(),
            label: label.trim().into(),
        })
    }
}

impl AsRef<str> for Glyph {
    fn as_ref(&self) -> &str {
        if self.label.is_empty() {
            &self.text
        } else {
            &self.label
        }
    }
}

fn files_at(path: &Path) -> io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut files = fs::read_dir(path)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    files.retain(|file| file.is_file());
    files.sort();
    Ok(files)
}

fn parse(body: &str) -> Vec<Glyph> {
    let is_script = body.starts_with("#!");
    let mut lines = body.lines();
    if is_script {
        lines.by_ref().find(|line| line.trim() == DATA_MARKER);
    }
    lines.filter_map(Glyph::from_line).collect()
}

pub fn search(glyphs: &[Glyph], term: &str) -> Vec<Glyph> {
    let term = term.trim();
    if term.is_empty() {
        return glyphs.to_vec();
    }
    if let Some(exact) = glyphs.iter().find(|glyph| glyph.text == term) {
        return vec![exact.clone()];
    }
    Pattern::parse(term, CaseMatching::Ignore, Normalization::Smart)
        .match_list(glyphs, &mut Matcher::new(Config::DEFAULT))
        .into_iter()
        .map(|(glyph, _)| glyph.clone())
        .collect()
}
