use kitsu_core::overlay::{OverlayLayout, Placements};
use kitsu_core::toml_file::TomlFile;

include!(concat!(env!("OUT_DIR"), "/overlay_layout_bridge.rs"));

impl qobject::OverlayLayoutBridge {
    fn persist(self: Pin<&mut Self>) {
        if let Err(error) = self.snapshot().save() {
            tracing::error!("cannot save the overlay layout: {error:#}");
        }
    }
}
