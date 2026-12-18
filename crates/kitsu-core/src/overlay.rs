use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Deserializer, Serialize};

use crate::paths::layout_file;
use crate::toml_file::TomlFile;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Overlay {
    pub darken_screen: bool,
    pub clickthrough_opacity: i32,
    pub show_offscreen_button: bool,
    pub notes_path: String,
    pub notes_tabs: bool,
    pub crosshair_code: String,
    pub media_visualizer: bool,
    pub image_path: String,
    pub image_scale: i32,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            darken_screen: true,
            clickthrough_opacity: 80,
            show_offscreen_button: true,
            notes_path: "~/.local/share/plasma-kitsu/notes.json".into(),
            notes_tabs: true,
            crosshair_code: "0;P;h;0;f;0;0l;4;0o;0;0a;1;0f;0;1b;0".into(),
            media_visualizer: true,
            image_path: String::new(),
            image_scale: 100,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub centered: bool,
    pub pinned: bool,
    pub clickthrough: bool,
    pub tab: i32,
}

pub type Placements = BTreeMap<String, Placement>;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlayLayout {
    pub screen: String,
    pub open_widgets: Vec<String>,
    #[serde(deserialize_with = "with_default_placements")]
    pub placements: Placements,
}

impl Default for OverlayLayout {
    fn default() -> Self {
        Self {
            screen: String::new(),
            open_widgets: vec!["notes".into()],
            placements: default_placements(),
        }
    }
}

impl TomlFile for OverlayLayout {
    fn path() -> Option<PathBuf> {
        layout_file()
    }
}

fn default_placements() -> Placements {
    BTreeMap::from([
        (
            "crosshair".into(),
            Placement {
                centered: true,
                clickthrough: true,
                ..Placement::default()
            },
        ),
        (
            "notes".into(),
            Placement {
                x: 1400,
                y: 42,
                width: 460,
                height: 330,
                clickthrough: true,
                ..Placement::default()
            },
        ),
        (
            "volumeMixer".into(),
            Placement {
                x: 80,
                y: 280,
                width: 350,
                height: 600,
                ..Placement::default()
            },
        ),
        (
            "floatingImage".into(),
            Placement {
                x: 1650,
                y: 390,
                clickthrough: true,
                ..Placement::default()
            },
        ),
        (
            "media".into(),
            Placement {
                x: 80,
                y: 80,
                width: 440,
                height: 200,
                ..Placement::default()
            },
        ),
        (
            "fpsLimiter".into(),
            Placement {
                x: 1570,
                y: 615,
                width: 300,
                ..Placement::default()
            },
        ),
        (
            "processMonitor".into(),
            Placement {
                x: 530,
                y: 600,
                width: 530,
                height: 600,
                ..Placement::default()
            },
        ),
        (
            "resources".into(),
            Placement {
                x: 1500,
                y: 770,
                width: 350,
                height: 360,
                clickthrough: true,
                ..Placement::default()
            },
        ),
    ])
}

fn with_default_placements<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Placements, D::Error> {
    let mut placements = default_placements();
    placements.extend(Placements::deserialize(deserializer)?);
    Ok(placements)
}
