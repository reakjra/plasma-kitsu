use kitsu_core::color::ColorPicker;
use kitsu_core::fps_limiter::FpsLimiter;
use kitsu_core::glyphs::GlyphSource;
use kitsu_core::overlay::Overlay;
use kitsu_core::resources::Resources;
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;
use kitsu_core::translator::Translator;

include!(concat!(env!("OUT_DIR"), "/settings_bridge.rs"));

impl qobject::SettingsBridge {
    fn persist(self: Pin<&mut Self>) {
        if let Err(error) = self.snapshot().save() {
            tracing::error!("cannot save settings: {error:#}");
        }
    }
}
