mod google;
mod tesseract;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::Translator;
use crate::capture::Capture;
use crate::keyring::{ApiKey, ApiKeys};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OcrBackend {
    Google,
    #[default]
    Tesseract,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn distance(self, other: Self) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    pub text: String,
    pub corners: [Point; 4],
}

impl Paragraph {
    fn new(text: String, corners: [Point; 4]) -> Option<Self> {
        text.chars()
            .any(char::is_alphanumeric)
            .then_some(Self { text, corners })
    }
}

impl Translator {
    pub(super) fn recognize(&self, capture: &Capture, keys: &ApiKeys) -> Result<Vec<Paragraph>> {
        match self.ocr_backend {
            OcrBackend::Google => google::recognize(
                capture,
                keys.require(ApiKey::GoogleVision)?,
                self.source_hint(),
            ),
            OcrBackend::Tesseract => {
                tesseract::recognize(&capture.image, self.source_hint(), self.preprocess)
            }
        }
    }
}

fn join_words<T: AsRef<str>>(words: impl IntoIterator<Item = T>) -> String {
    words.into_iter().fold(String::new(), |mut text, word| {
        let word = word.as_ref();
        let unspaced = text.chars().next_back().is_some_and(is_unspaced)
            && word.chars().next().is_some_and(is_unspaced);
        if !text.is_empty() && !word.is_empty() && !unspaced {
            text.push(' ');
        }
        text.push_str(word);
        text
    })
}

fn is_unspaced(symbol: char) -> bool {
    matches!(
        symbol,
        '\u{3000}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}'
    )
}

fn base_language(language: &str) -> String {
    language
        .split('-')
        .next()
        .unwrap_or(language)
        .to_lowercase()
}
