#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qregion.h");
        type QRegion = cxx_qt_lib::QRegion;

        include!(<QtGui/QWindow>);
        type QWindow;

        #[cxx_name = "setMask"]
        fn set_mask(self: Pin<&mut QWindow>, region: &QRegion);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type InputRegion = super::InputRegionRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "acceptEverywhere"]
        unsafe fn accept_everywhere(self: &InputRegion, window: *mut QWindow);

        #[qinvokable]
        #[cxx_name = "acceptOnly"]
        unsafe fn accept_only(self: &InputRegion, window: *mut QWindow, rects_json: &QString);
    }
}

use std::pin::Pin;

use cxx_qt_lib::{QRect, QRegion, QString};
use serde::Deserialize;

#[derive(Default)]
pub struct InputRegionRust;

#[derive(Deserialize)]
struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl From<Area> for QRegion {
    fn from(area: Area) -> Self {
        let [x, y, width, height] =
            [area.x, area.y, area.width, area.height].map(|length| length.round() as i32);
        QRect::new(x, y, width, height).into()
    }
}

impl qobject::InputRegion {
    unsafe fn accept_everywhere(&self, window: *mut qobject::QWindow) {
        unsafe { apply(window, &QRegion::default()) };
    }

    unsafe fn accept_only(&self, window: *mut qobject::QWindow, rects_json: &QString) {
        let areas =
            serde_json::from_str::<Vec<Area>>(&rects_json.to_string()).unwrap_or_else(|error| {
                tracing::error!("bad input region: {error}");
                Vec::new()
            });
        let offscreen = QRegion::from(QRect::new(-1, -1, 1, 1));
        let region = areas
            .into_iter()
            .map(QRegion::from)
            .fold(offscreen, |region, area| region.united(&area));
        unsafe { apply(window, &region) };
    }
}

unsafe fn apply(window: *mut qobject::QWindow, region: &QRegion) {
    if let Some(window) = unsafe { window.as_mut() } {
        unsafe { Pin::new_unchecked(window) }.set_mask(region);
    }
}
