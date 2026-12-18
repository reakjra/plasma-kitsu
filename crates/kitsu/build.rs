use std::env;
use std::path::{Path, PathBuf};

use cxx_qt_build::{CxxQtBuilder, QmlModule};
use kushi::{Kind, ObjectBridge, stage_files};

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
    let staged = stage_files(
        [
            "src/bridge/active_output.rs",
            "src/bridge/api_keyring.rs",
            "src/bridge/app_icon_lookup.rs",
            "src/bridge/application.rs",
            "src/bridge/audio_spectrum.rs",
            "src/bridge/crosshair_code.rs",
            "src/bridge/fps_limit.rs",
            "src/bridge/glyph_model.rs",
            "src/bridge/heap.rs",
            "src/bridge/input_region.rs",
            "src/bridge/local_path.rs",
            "src/bridge/notes_file.rs",
            "src/bridge/process_model.rs",
            "src/bridge/remote.rs",
            "src/bridge/resource_feed.rs",
            "src/bridge/screen_translator.rs",
        ],
        &out_dir,
    );

    CxxQtBuilder::new_qml_module(QmlModule::new("kitsu").qml_files([
        "qml/Main.qml",
        "qml/Crosshair.qml",
        "qml/CrosshairWidget.qml",
        "qml/CursorFinder.qml",
        "qml/FadeAnimation.qml",
        "qml/FlatTab.qml",
        "qml/FloatingImageWidget.qml",
        "qml/FloatingPanel.qml",
        "qml/FpsLimitFiles.qml",
        "qml/FpsLimiterWidget.qml",
        "qml/GlyphGrid.qml",
        "qml/GlyphPicker.qml",
        "qml/GlyphPickerPage.qml",
        "qml/GlyphPickerWindow.qml",
        "qml/GlyphSourceCard.qml",
        "qml/Graph.qml",
        "qml/MaskedBlur.qml",
        "qml/MediaWidget.qml",
        "qml/MemoryCleaner.qml",
        "qml/NotesWidget.qml",
        "qml/Overlay.qml",
        "qml/OverlayPage.qml",
        "qml/OverlaySurface.qml",
        "qml/OverlayWidget.qml",
        "qml/OverlayWindow.qml",
        "qml/PathDialog.qml",
        "qml/PlayerPicker.qml",
        "qml/ProcessMonitorWidget.qml",
        "qml/ProcessRow.qml",
        "qml/ResourcesWidget.qml",
        "qml/ScreenTranslatorPage.qml",
        "qml/ScreenTranslatorWindow.qml",
        "qml/RowOrderCard.qml",
        "qml/SqueezedText.qml",
        "qml/ThinScrollBar.qml",
        "qml/TitleButton.qml",
        "qml/VolumeMixerWidget.qml",
        "qml/VolumeStream.qml",
        "qml/WidgetCard.qml",
    ]))
    .files(staged)
    .files([settings_bridge(&out_dir), overlay_layout_bridge(&out_dir)])
    .build();
}
