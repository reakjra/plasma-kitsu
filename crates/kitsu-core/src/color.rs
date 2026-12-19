use image::Rgb;
use serde::{Deserialize, Serialize};

pub type Color = Rgb<u8>;

pub const EXAMPLE_COLOR: Color = Rgb([61, 174, 233]);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsv,
    Cmyk,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorPicker {
    pub format: ColorFormat,
    pub template: String,
    pub lowercase: bool,
    pub zoom: i32,
    pub lens_size: i32,
    pub notify: bool,
}

impl Default for ColorPicker {
    fn default() -> Self {
        Self {
            format: ColorFormat::default(),
            template: String::new(),
            lowercase: false,
            zoom: 10,
            lens_size: 200,
            notify: false,
        }
    }
}

impl ColorPicker {
    pub fn text(&self, color: Color) -> String {
        let template = match self.template.trim() {
            "" => self.format.template(),
            custom => custom,
        };
        self.components(color)
            .iter()
            .enumerate()
            .fold(template.into(), |text, (index, component)| {
                text.replace(&format!("{{{index}}}"), component)
            })
    }

    fn components(&self, color: Color) -> Vec<String> {
        match self.format {
            ColorFormat::Hex if self.lowercase => color.0.map(|c| format!("{c:02x}")).into(),
            ColorFormat::Hex => color.0.map(|c| format!("{c:02X}")).into(),
            ColorFormat::Rgb => color.0.map(|c| c.to_string()).into(),
            ColorFormat::Hsl => rounded(hsl(color)),
            ColorFormat::Hsv => rounded(hsv(color)),
            ColorFormat::Cmyk => rounded(cmyk(color)),
        }
    }
}

impl ColorFormat {
    fn template(self) -> &'static str {
        match self {
            Self::Hex => "#{0}{1}{2}",
            Self::Rgb => "rgb({0}, {1}, {2})",
            Self::Hsl => "hsl({0}, {1}%, {2}%)",
            Self::Hsv => "hsv({0}, {1}%, {2}%)",
            Self::Cmyk => "cmyk({0}%, {1}%, {2}%, {3}%)",
        }
    }
}

pub fn hex(Rgb([red, green, blue]): Color) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn rounded<const N: usize>(components: [f64; N]) -> Vec<String> {
    components
        .map(|component| (component.round() as i32).to_string())
        .into()
}

fn ratio(part: f64, whole: f64) -> f64 {
    if whole == 0.0 { 0.0 } else { part / whole }
}

struct Channels {
    values: [f64; 3],
    max: f64,
    min: f64,
}

impl From<Color> for Channels {
    fn from(color: Color) -> Self {
        let values = color.0.map(|channel| f64::from(channel) / 255.0);
        Self {
            values,
            max: values.into_iter().fold(0.0, f64::max),
            min: values.into_iter().fold(1.0, f64::min),
        }
    }
}

impl Channels {
    fn chroma(&self) -> f64 {
        self.max - self.min
    }

    fn hue(&self) -> f64 {
        let [red, green, blue] = self.values;
        let chroma = self.chroma();
        let sextant = if self.max == red {
            ratio(green - blue, chroma).rem_euclid(6.0)
        } else if self.max == green {
            ratio(blue - red, chroma) + 2.0
        } else {
            ratio(red - green, chroma) + 4.0
        };
        (sextant * 60.0).round() % 360.0
    }
}

fn hsl(color: Color) -> [f64; 3] {
    let channels = Channels::from(color);
    let lightness = f64::midpoint(channels.max, channels.min);
    let saturation = ratio(channels.chroma(), 1.0 - (2.0 * lightness - 1.0).abs());
    [channels.hue(), saturation * 100.0, lightness * 100.0]
}

fn hsv(color: Color) -> [f64; 3] {
    let channels = Channels::from(color);
    let saturation = ratio(channels.chroma(), channels.max);
    [channels.hue(), saturation * 100.0, channels.max * 100.0]
}

fn cmyk(color: Color) -> [f64; 4] {
    let Channels { values, max, .. } = Channels::from(color);
    let [cyan, magenta, yellow] = values.map(|value| ratio(max - value, max) * 100.0);
    [cyan, magenta, yellow, (1.0 - max) * 100.0]
}
