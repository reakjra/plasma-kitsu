use image::{Rgb, RgbImage};
use serde::Serialize;

use super::Point;

const TEXT_PERCENTILE: usize = 95;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Colors {
    pub background: String,
    pub text: String,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            background: "#000000".into(),
            text: "#ffffff".into(),
        }
    }
}

impl Colors {
    pub fn detect(image: &RgbImage, corners: &[Point; 4]) -> Self {
        let span = |axis: fn(&Point) -> f64, limit: u32| {
            let low = corners.iter().map(axis).fold(f64::INFINITY, f64::min);
            let high = corners.iter().map(axis).fold(f64::NEG_INFINITY, f64::max);
            (low.max(0.0) as u32, (high.max(0.0) as u32).min(limit))
        };
        let (left, right) = span(|point| point.x, image.width());
        let (top, bottom) = span(|point| point.y, image.height());
        if right < left + 2 || bottom < top + 2 {
            return Self::default();
        }

        let background = median(&mut [
            *image.get_pixel(left, top),
            *image.get_pixel(right - 1, top),
            *image.get_pixel(left, bottom - 1),
            *image.get_pixel(right - 1, bottom - 1),
        ]);

        let mut pixels: Vec<_> = (top..bottom)
            .flat_map(|y| (left..right).map(move |x| *image.get_pixel(x, y)))
            .collect();
        let threshold = (pixels.len() - 1) * TEXT_PERCENTILE / 100;
        pixels.select_nth_unstable_by_key(threshold, |pixel| distance(pixel, &background));

        Self {
            background: hex(background),
            text: hex(median(&mut pixels[threshold..])),
        }
    }
}

fn distance(a: &Rgb<u8>, b: &Rgb<u8>) -> u32 {
    a.0.iter()
        .zip(b.0)
        .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
        .sum()
}

fn median(pixels: &mut [Rgb<u8>]) -> Rgb<u8> {
    let middle = pixels.len() / 2;
    Rgb([0, 1, 2].map(|channel| {
        pixels
            .select_nth_unstable_by_key(middle, |pixel| pixel[channel])
            .1[channel]
    }))
}

fn hex(Rgb([red, green, blue]): Rgb<u8>) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}
