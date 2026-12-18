use std::fs;
use std::io::Cursor;

use anyhow::{Result, bail};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use image::codecs::jpeg::JpegEncoder;
use serde::Deserialize;
use serde_json::json;

use super::{Paragraph, Point, base_language, join_words};
use crate::translator::Capture;
use crate::translator::http::post_json;

const ENDPOINT: &str = "https://vision.googleapis.com/v1/images:annotate";
const MIN_CONFIDENCE: f64 = 0.5;
const PNG_LIMIT: usize = 7 * 1024 * 1024;
const JPEG_QUALITY: u8 = 92;

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    responses: Vec<Annotation>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Annotation {
    full_text_annotation: FullText,
    error: Option<Failure>,
}

#[derive(Deserialize)]
struct Failure {
    message: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct FullText {
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Page {
    #[serde(default)]
    blocks: Vec<Block>,
}

#[derive(Deserialize)]
struct Block {
    confidence: Option<f64>,
    #[serde(default)]
    paragraphs: Vec<FoundParagraph>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FoundParagraph {
    #[serde(default)]
    bounding_box: BoundingBox,
    #[serde(default)]
    words: Vec<Word>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct BoundingBox {
    vertices: Vec<Point>,
}

#[derive(Deserialize)]
struct Word {
    #[serde(default)]
    symbols: Vec<Symbol>,
}

#[derive(Deserialize)]
struct Symbol {
    #[serde(default)]
    text: String,
}

impl Word {
    fn text(&self) -> String {
        self.symbols
            .iter()
            .map(|symbol| symbol.text.as_str())
            .collect()
    }
}

impl FoundParagraph {
    fn into_paragraph(self) -> Option<Paragraph> {
        let text = join_words(self.words.iter().map(Word::text));
        let corners = self.bounding_box.vertices.try_into().ok()?;
        Paragraph::new(text, corners)
    }
}

impl Reply {
    fn into_paragraphs(self) -> Result<Vec<Paragraph>> {
        let annotation = self.responses.into_iter().next().unwrap_or_default();
        if let Some(failure) = annotation.error {
            bail!("Google Vision: {}", failure.message);
        }
        Ok(annotation
            .full_text_annotation
            .pages
            .into_iter()
            .flat_map(|page| page.blocks)
            .filter(|block| block.confidence.unwrap_or(1.0) >= MIN_CONFIDENCE)
            .flat_map(|block| block.paragraphs)
            .filter_map(FoundParagraph::into_paragraph)
            .collect())
    }
}

fn encoded(capture: &Capture) -> Result<String> {
    let mut bytes = fs::read(capture.path())?;
    if bytes.len() > PNG_LIMIT {
        bytes.clear();
        capture
            .image
            .write_with_encoder(JpegEncoder::new_with_quality(
                Cursor::new(&mut bytes),
                JPEG_QUALITY,
            ))?;
    }
    Ok(BASE64_STANDARD.encode(bytes))
}

pub fn recognize(capture: &Capture, key: &str, language: Option<&str>) -> Result<Vec<Paragraph>> {
    let mut request = json!({
        "image": { "content": encoded(capture)? },
        "features": [{ "type": "DOCUMENT_TEXT_DETECTION" }],
    });
    if let Some(language) = language {
        request["imageContext"] = json!({ "languageHints": [base_language(language)] });
    }
    post_json::<Reply>(
        "Google Vision",
        ENDPOINT,
        ("X-Goog-Api-Key", key),
        &json!({ "requests": [request] }),
    )?
    .into_paragraphs()
}
