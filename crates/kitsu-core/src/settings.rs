use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::color::ColorPicker;
use crate::fps_limiter::FpsLimiter;
use crate::glyphs::GlyphSource;
use crate::overlay::Overlay;
use crate::paths::settings_file;
use crate::resources::Resources;
use crate::toml_file::TomlFile;
use crate::translator::Translator;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub glyph_picker: GlyphPicker,
    pub translator: Translator,
    pub color_picker: ColorPicker,
    pub overlay: Overlay,
    pub resources: Resources,
    pub fps_limiter: FpsLimiter,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GlyphPicker {
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    pub follow_cursor: bool,
    pub close_after_pick: bool,
    pub sources: Vec<GlyphSource>,
}

impl Default for GlyphPicker {
    fn default() -> Self {
        Self {
            width: 400,
            height: 340,
            scale: 100,
            follow_cursor: true,
            close_after_pick: true,
            sources: GlyphSource::defaults(),
        }
    }
}

impl TomlFile for Settings {
    fn path() -> Option<PathBuf> {
        settings_file()
    }
}
