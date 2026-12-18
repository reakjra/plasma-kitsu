use serde::Serialize;

const PRIMARY: &str = "P";
const OTHER_SECTIONS: [&str; 2] = ["A", "S"];
const PRESET_COLORS: [&str; 8] = [
    "#ffffff", "#00ff00", "#7fff00", "#dfff00", "#ffff00", "#00ffff", "#ff00ff", "#ff0000",
];
const CUSTOM_COLOR: usize = 8;
const LONGEST: i32 = 100;

#[derive(Debug, Clone, PartialEq)]
struct Lines {
    shown: bool,
    opacity: f64,
    length: i32,
    vertical_length: i32,
    separate_lengths: bool,
    thickness: i32,
    offset: i32,
}

impl Lines {
    fn set(&mut self, key: &str, value: &str) {
        match key {
            "b" => self.shown = value == "1",
            "a" => set_opacity(&mut self.opacity, value),
            "l" => set_size(&mut self.length, value),
            "v" => set_size(&mut self.vertical_length, value),
            "g" => self.separate_lengths = value == "1",
            "t" => set_size(&mut self.thickness, value),
            "o" => set_size(&mut self.offset, value),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Crosshair {
    preset: usize,
    custom_color: String,
    outline: bool,
    outline_opacity: f64,
    outline_thickness: i32,
    dot: bool,
    dot_opacity: f64,
    dot_size: i32,
    inner: Lines,
    outer: Lines,
}

impl Default for Crosshair {
    fn default() -> Self {
        Self {
            preset: 0,
            custom_color: PRESET_COLORS[0].into(),
            outline: true,
            outline_opacity: 0.5,
            outline_thickness: 1,
            dot: false,
            dot_opacity: 1.0,
            dot_size: 2,
            inner: Lines {
                shown: true,
                opacity: 0.8,
                length: 6,
                vertical_length: 6,
                separate_lengths: false,
                thickness: 2,
                offset: 3,
            },
            outer: Lines {
                shown: true,
                opacity: 0.35,
                length: 2,
                vertical_length: 2,
                separate_lengths: false,
                thickness: 2,
                offset: 10,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shape {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub color: String,
    pub opacity: f64,
    pub outline: i32,
    pub outline_opacity: f64,
}

impl Crosshair {
    pub fn parse(code: &str) -> Self {
        let tokens: Vec<_> = code.trim().split(';').map(str::trim).collect();
        let start = tokens
            .iter()
            .position(|token| *token == PRIMARY)
            .map_or(usize::from(tokens.first() == Some(&"0")), |found| found + 1);

        let mut crosshair = Self::default();
        for pair in tokens[start..].chunks(2) {
            let &[key, value] = pair else {
                break;
            };
            if OTHER_SECTIONS.contains(&key) {
                break;
            }
            crosshair.set(key, value);
        }
        crosshair
    }

    fn set(&mut self, key: &str, value: &str) {
        if let Some(key) = key.strip_prefix('0') {
            return self.inner.set(key, value);
        }
        if let Some(key) = key.strip_prefix('1') {
            return self.outer.set(key, value);
        }
        match key {
            "c" => self.preset = value.parse().unwrap_or(self.preset),
            "u" => {
                if let Some(color) = value
                    .get(..6)
                    .filter(|color| color.bytes().all(|byte| byte.is_ascii_hexdigit()))
                {
                    self.custom_color = format!("#{}", color.to_lowercase());
                }
            }
            "h" => self.outline = value == "1",
            "o" => set_opacity(&mut self.outline_opacity, value),
            "t" => set_size(&mut self.outline_thickness, value),
            "d" => self.dot = value == "1",
            "a" => set_opacity(&mut self.dot_opacity, value),
            "z" => set_size(&mut self.dot_size, value),
            _ => {}
        }
    }

    fn color(&self) -> &str {
        if self.preset == CUSTOM_COLOR {
            return &self.custom_color;
        }
        PRESET_COLORS.get(self.preset).unwrap_or(&PRESET_COLORS[0])
    }

    pub fn shapes(&self) -> Vec<Shape> {
        let mut shapes = Vec::new();
        for lines in [&self.inner, &self.outer] {
            if lines.shown {
                self.add_lines(&mut shapes, lines);
            }
        }
        if self.dot {
            let low = -(self.dot_size / 2);
            let size = self.dot_size;
            shapes.extend(self.shape([low, low, size, size], self.dot_opacity));
        }
        shapes
    }

    fn add_lines(&self, shapes: &mut Vec<Shape>, lines: &Lines) {
        let gap = self.dot_size / 2 + 1 + lines.offset;
        let thickness = lines.thickness;
        let side = -(thickness / 2);
        let odd = thickness % 2;
        let vertical = if lines.separate_lengths {
            lines.vertical_length
        } else {
            lines.length
        };
        let areas = [
            [gap, side, lines.length, thickness],
            [odd - gap - lines.length, side, lines.length, thickness],
            [side, gap, thickness, vertical],
            [side, odd - gap - vertical, thickness, vertical],
        ];
        shapes.extend(
            areas
                .into_iter()
                .filter_map(|area| self.shape(area, lines.opacity)),
        );
    }

    fn shape(&self, [x, y, width, height]: [i32; 4], opacity: f64) -> Option<Shape> {
        let outline = if self.outline {
            self.outline_thickness
        } else {
            0
        };
        (width > 0 && height > 0).then(|| Shape {
            x: x - outline,
            y: y - outline,
            width: width + 2 * outline,
            height: height + 2 * outline,
            color: self.color().into(),
            opacity,
            outline,
            outline_opacity: self.outline_opacity,
        })
    }
}

fn set_opacity(opacity: &mut f64, value: &str) {
    if let Ok(value) = value.parse::<f64>()
        && value.is_finite()
    {
        *opacity = value.clamp(0.0, 1.0);
    }
}

fn set_size(size: &mut i32, value: &str) {
    if let Ok(value) = value.parse::<f64>()
        && value.is_finite()
    {
        *size = (value.round() as i32).clamp(0, LONGEST);
    }
}
