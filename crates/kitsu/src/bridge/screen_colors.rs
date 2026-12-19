#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, screen)]
        #[qproperty(QString, image)]
        type ScreenColors = super::ScreenColorsRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn toggle(self: Pin<&mut ScreenColors>, screens_json: &QString, wanted: &QString);

        #[qinvokable]
        fn dismiss(self: Pin<&mut ScreenColors>);

        #[qinvokable]
        #[cxx_name = "hexAt"]
        fn hex_at(self: &ScreenColors, x: i32, y: i32) -> QString;

        #[qinvokable]
        #[cxx_name = "textAt"]
        fn text_at(self: &ScreenColors, x: i32, y: i32) -> QString;

        #[qinvokable]
        fn example(self: &ScreenColors, picker_json: &QString) -> QString;

        #[qinvokable]
        fn announce(self: &ScreenColors, summary: &QString, text: &QString);
    }

    impl cxx_qt::Threading for ScreenColors {}
}

use std::pin::Pin;
use std::thread;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use kitsu_core::capture::Capture;
use kitsu_core::color::{Color, ColorPicker, EXAMPLE_COLOR, hex};
use kitsu_core::notification;
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;

#[derive(Default)]
pub struct ScreenColorsRust {
    screen: QString,
    image: QString,
    loading: bool,
    run: u64,
    capture: Option<Capture>,
    picker: ColorPicker,
}

impl qobject::ScreenColors {
    fn toggle(mut self: Pin<&mut Self>, screens_json: &QString, wanted: &QString) {
        if self.loading || self.capture.is_some() {
            self.dismiss();
            return;
        }

        self.as_mut().rust_mut().get_mut().loading = true;
        let run = self.run;
        let screens_json = screens_json.to_string();
        let wanted = wanted.to_string();
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let capture = Capture::take(&screens_json, &wanted)
                .inspect_err(|error| tracing::error!("cannot capture the screen: {error:#}"));
            let picker = Settings::load().color_picker;
            let _ = qt_thread.queue(move |colors| {
                if colors.run != run {
                    return;
                }
                match capture {
                    Ok(capture) => colors.show(capture, picker),
                    Err(_) => colors.dismiss(),
                }
            });
        });
    }

    fn show(mut self: Pin<&mut Self>, capture: Capture, picker: ColorPicker) {
        let image = QString::from(&capture.url());
        let screen = QString::from(&capture.screen);
        let rust = self.as_mut().rust_mut().get_mut();
        rust.loading = false;
        rust.capture = Some(capture);
        rust.picker = picker;
        self.as_mut().set_image(image);
        self.set_screen(screen);
    }

    fn dismiss(mut self: Pin<&mut Self>) {
        self.as_mut().set_screen(QString::default());
        self.as_mut().set_image(QString::default());
        let mut rust = self.rust_mut();
        rust.loading = false;
        rust.run += 1;
        rust.capture = None;
    }

    fn hex_at(&self, x: i32, y: i32) -> QString {
        self.describe(x, y, hex)
    }

    fn text_at(&self, x: i32, y: i32) -> QString {
        self.describe(x, y, |color| self.picker.text(color))
    }

    fn describe(&self, x: i32, y: i32, text: impl Fn(Color) -> String) -> QString {
        self.capture
            .as_ref()
            .and_then(|capture| capture.pixel(x, y))
            .map(|color| QString::from(&text(color)))
            .unwrap_or_default()
    }

    fn example(&self, picker_json: &QString) -> QString {
        match serde_json::from_str::<ColorPicker>(&picker_json.to_string()) {
            Ok(picker) => QString::from(&picker.text(EXAMPLE_COLOR)),
            Err(error) => {
                tracing::error!("bad color picker settings: {error}");
                QString::default()
            }
        }
    }

    fn announce(&self, summary: &QString, text: &QString) {
        let summary = summary.to_string();
        let text = text.to_string();
        thread::spawn(move || {
            if let Err(error) = notification::send(&summary, &text) {
                tracing::error!("cannot send a notification: {error:#}");
            }
        });
    }
}
