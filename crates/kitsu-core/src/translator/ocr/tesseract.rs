use std::collections::BTreeMap;
use std::process::{Command, Output};

use anyhow::{Context, Result, ensure};
use image::imageops::{self, FilterType};
use image::{DynamicImage, RgbImage};
use tempfile::Builder;

use super::{Paragraph, Point, base_language, join_words};

const MIN_DIMENSION: u32 = 1000;
const CONTRAST: f32 = 30.0;
const SHARPEN_SIGMA: f32 = 1.0;
const MAX_WORD_GAP: f64 = 2.0;
const ORIENTATION_DATA: &str = "osd";
const CJK: [&str; 4] = ["jpn", "chi_sim", "chi_tra", "kor"];

fn models(language: &str) -> &'static [&'static str] {
    match base_language(language).as_str() {
        "ja" => &["jpn"],
        "zh" => &["chi_sim", "chi_tra"],
        "ko" => &["kor"],
        "en" => &["eng"],
        "de" => &["deu"],
        "fr" => &["fra"],
        "es" => &["spa"],
        "it" => &["ita"],
        "pt" => &["por"],
        "ru" => &["rus"],
        "nl" => &["nld"],
        "pl" => &["pol"],
        "uk" => &["ukr"],
        "ar" => &["ara"],
        "hi" => &["hin"],
        "th" => &["tha"],
        "vi" => &["vie"],
        "tr" => &["tur"],
        "el" => &["ell"],
        "cs" => &["ces"],
        "da" => &["dan"],
        "fi" => &["fin"],
        "hu" => &["hun"],
        "id" => &["ind"],
        "nb" => &["nor"],
        "ro" => &["ron"],
        "sk" => &["slk"],
        "sv" => &["swe"],
        "bg" => &["bul"],
        "et" => &["est"],
        "lv" => &["lav"],
        "lt" => &["lit"],
        "sl" => &["slv"],
        _ => &[],
    }
}

fn run(command: &mut Command) -> Result<Output> {
    let output = command.output().context("cannot run tesseract")?;
    ensure!(
        output.status.success(),
        "tesseract failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output)
}

fn pick_models(language: Option<&str>) -> Result<Vec<String>> {
    let output = run(Command::new("tesseract").arg("--list-langs"))?;
    let mut installed: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .skip(1)
        .map(|model| model.trim().to_string())
        .filter(|model| model != ORIENTATION_DATA)
        .collect();
    ensure!(
        !installed.is_empty(),
        "tesseract has no languages installed"
    );

    let wanted = language.map(models).unwrap_or_default();
    if installed
        .iter()
        .any(|model| wanted.contains(&model.as_str()))
    {
        installed.retain(|model| wanted.contains(&model.as_str()));
    }
    Ok(installed)
}

fn preprocess(image: &RgbImage) -> DynamicImage {
    let shortest = image.width().min(image.height()).max(1);
    let image = DynamicImage::ImageRgb8(image.clone()).grayscale();
    let image = if shortest < MIN_DIMENSION {
        let scale = f64::from(MIN_DIMENSION) / f64::from(shortest);
        let scaled = |length: u32| (f64::from(length) * scale).round() as u32;
        image.resize_exact(
            scaled(image.width()),
            scaled(image.height()),
            FilterType::CatmullRom,
        )
    } else {
        image
    };
    DynamicImage::ImageRgba8(imageops::unsharpen(
        &image.adjust_contrast(CONTRAST),
        SHARPEN_SIGMA,
        0,
    ))
    .grayscale()
}

pub fn recognize(
    image: &RgbImage,
    language: Option<&str>,
    use_preprocessing: bool,
) -> Result<Vec<Paragraph>> {
    let models = pick_models(language)?;
    let has_cjk = models.iter().any(|model| CJK.contains(&model.as_str()));
    let page_mode = if has_cjk { "3" } else { "6" };

    let prepared = if use_preprocessing {
        preprocess(image)
    } else {
        DynamicImage::ImageRgb8(image.clone())
    };
    let file = Builder::new().suffix(".png").tempfile()?;
    prepared.save(file.path())?;

    let output = run(Command::new("tesseract").arg(file.path()).args([
        "stdout",
        "--psm",
        page_mode,
        "-l",
        &models.join("+"),
        "tsv",
    ]))?;
    let scale = f64::from(image.width()) / f64::from(prepared.width());
    Ok(parse_tsv(&String::from_utf8_lossy(&output.stdout), scale))
}

#[derive(Default)]
struct Line<'a> {
    words: Vec<&'a str>,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl<'a> Line<'a> {
    fn push(&mut self, word: &'a str, [left, top, width, height]: [f64; 4]) {
        if self.words.is_empty() {
            (self.left, self.top) = (left, top);
        }
        self.words.push(word);
        self.left = self.left.min(left);
        self.top = self.top.min(top);
        self.right = self.right.max(left + width);
        self.bottom = self.bottom.max(top + height);
    }

    fn reaches(&self, [left, _, _, height]: [f64; 4]) -> bool {
        left - self.right <= MAX_WORD_GAP * height.max(self.bottom - self.top)
    }

    fn into_paragraph(self, scale: f64) -> Option<Paragraph> {
        let corners = [
            (self.left, self.top),
            (self.right, self.top),
            (self.right, self.bottom),
            (self.left, self.bottom),
        ]
        .map(|(x, y)| Point {
            x: x * scale,
            y: y * scale,
        });
        Paragraph::new(join_words(self.words), corners)
    }
}

fn parse_tsv(tsv: &str, scale: f64) -> Vec<Paragraph> {
    let mut lines = BTreeMap::<[u32; 3], Vec<Line>>::new();
    for row in tsv.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let &[
            _,
            _,
            block,
            paragraph,
            line,
            _,
            left,
            top,
            width,
            height,
            confidence,
            word,
        ] = columns.as_slice()
        else {
            continue;
        };
        let word = word.trim();
        if word.is_empty() || confidence.parse::<f64>().is_ok_and(|value| value < 0.0) {
            continue;
        }
        let key = [block, paragraph, line].map(|number| number.parse().unwrap_or_default());
        let bounds = [left, top, width, height].map(|length| length.parse().unwrap_or_default());
        let segments = lines.entry(key).or_default();
        match segments.last_mut() {
            Some(segment) if segment.reaches(bounds) => segment.push(word, bounds),
            _ => {
                let mut segment = Line::default();
                segment.push(word, bounds);
                segments.push(segment);
            }
        }
    }
    lines
        .into_values()
        .flatten()
        .filter_map(|line| line.into_paragraph(scale))
        .collect()
}
