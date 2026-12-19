use std::env;
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};

use cxx_qt_build::{CxxQtBuilder, QmlModule};
use kushi::{Kind, ObjectBridge, stage_files};

const BRIDGE_ATTRIBUTES: [&str; 2] = ["#[cxx::bridge", "#[cxx_qt::bridge"];

fn source_files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut files = files_with_extension(dir, extension);
    files.sort();
    files
}

fn declares_bridge(path: &Path) -> bool {
    let body = read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    BRIDGE_ATTRIBUTES
        .iter()
        .any(|attribute| body.contains(attribute))
}

fn files_with_extension(dir: &Path, extension: &str) -> Vec<PathBuf> {
    read_dir(dir)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()))
        .map(|entry| entry.expect("cannot read a folder entry").path())
        .flat_map(|path| {
            if path.is_dir() {
                files_with_extension(&path, extension)
            } else if path.extension().is_some_and(|found| found == extension) {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn settings_bridge(out_dir: &Path) -> PathBuf {
    ObjectBridge::new("SettingsBridge")
        .external_data("Settings", "Settings::load()")
        .prop_at("picker_width", Kind::I32, "glyph_picker.width")
        .prop_at("picker_height", Kind::I32, "glyph_picker.height")
        .prop_at("picker_scale", Kind::I32, "glyph_picker.scale")
        .prop_at("follow_cursor", Kind::Bool, "glyph_picker.follow_cursor")
        .prop_at(
            "close_after_pick",
            Kind::Bool,
            "glyph_picker.close_after_pick",
        )
        .json_accessor(
            "glyph_sources",
            "Vec<GlyphSource>",
            "glyph_picker.sources",
            "glyph_sources_changed",
        )
        .json_accessor(
            "translator",
            "Translator",
            "translator",
            "translator_changed",
        )
        .json_accessor(
            "color_picker",
            "ColorPicker",
            "color_picker",
            "color_picker_changed",
        )
        .json_accessor("overlay", "Overlay", "overlay", "overlay_changed")
        .json_accessor("resources", "Resources", "resources", "resources_changed")
        .json_accessor(
            "fps_limiter",
            "FpsLimiter",
            "fps_limiter",
            "fps_limiter_changed",
        )
        .write_into(out_dir)
}

fn overlay_layout_bridge(out_dir: &Path) -> PathBuf {
    ObjectBridge::new("OverlayLayoutBridge")
        .external_data("OverlayLayout", "OverlayLayout::load()")
        .prop_at("screen", Kind::QString, "screen")
        .json_accessor(
            "open_widgets",
            "Vec<String>",
            "open_widgets",
            "open_widgets_changed",
        )
        .json_accessor(
            "placements",
            "Placements",
            "placements",
            "placements_changed",
        )
        .write_into(out_dir)
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set"));
    let bridges = source_files(Path::new("src/bridge"), "rs")
        .into_iter()
        .filter(|path| declares_bridge(path));
    let qml_files = source_files(Path::new("qml"), "qml");

    CxxQtBuilder::new_qml_module(QmlModule::new("kitsu").qml_files(qml_files))
        .files(stage_files(bridges, &out_dir))
        .files([settings_bridge(&out_dir), overlay_layout_bridge(&out_dir)])
        .build();
}
