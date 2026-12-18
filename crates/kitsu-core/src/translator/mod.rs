mod capture;
mod colors;
mod engines;
mod http;
mod ocr;

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use crate::APP_NAME;
use crate::keyring::ApiKeys;

pub use capture::{Capture, Screen};
pub use colors::Colors;
pub use engines::Engine;
pub use ocr::{OcrBackend, Paragraph, Point};

pub const AUTO_LANGUAGE: &str = "auto";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Translator {
    pub ocr_backend: OcrBackend,
    pub engine: Engine,
    pub trans_engine: String,
    pub source_language: String,
    pub target_language: String,
    pub preprocess: bool,
    pub box_opacity: i32,
    pub keyring_application: String,
}

impl Default for Translator {
    fn default() -> Self {
        Self {
            ocr_backend: OcrBackend::default(),
            engine: Engine::default(),
            trans_engine: "google".into(),
            source_language: AUTO_LANGUAGE.into(),
            target_language: "en".into(),
            preprocess: true,
            box_opacity: 40,
            keyring_application: APP_NAME.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TranslatedBox {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation: f64,
    pub colors: Colors,
}

impl Translator {
    pub fn translate(&self, capture: &Capture) -> Result<Vec<TranslatedBox>> {
        let keys = if self.needs_keys() {
            ApiKeys::load(&self.keyring_application)?
        } else {
            ApiKeys::default()
        };

        let paragraphs = self.recognize(capture, &keys)?;
        ensure!(!paragraphs.is_empty(), "no text found on this screen");

        let originals: Vec<&str> = paragraphs.iter().map(|found| found.text.as_str()).collect();
        let translations = self.translate_texts(&originals, &keys)?;

        Ok(paragraphs
            .iter()
            .zip(translations)
            .filter(|(paragraph, translation)| paragraph.text != *translation)
            .map(|(paragraph, text)| TranslatedBox::new(paragraph, text, capture))
            .collect())
    }

    fn needs_keys(&self) -> bool {
        self.ocr_backend == OcrBackend::Google || self.engine == Engine::Deepl
    }

    fn source_hint(&self) -> Option<&str> {
        let language = self.source_language.trim();
        (!language.is_empty() && !language.eq_ignore_ascii_case(AUTO_LANGUAGE)).then_some(language)
    }
}

impl TranslatedBox {
    fn new(paragraph: &Paragraph, text: String, capture: &Capture) -> Self {
        let [origin, right, _, bottom] = paragraph.corners;
        Self {
            text,
            x: origin.x,
            y: origin.y,
            width: origin.distance(right),
            height: origin.distance(bottom),
            rotation: (right.y - origin.y).atan2(right.x - origin.x).to_degrees(),
            colors: Colors::detect(&capture.image, &paragraph.corners),
        }
    }
}
