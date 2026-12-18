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
        #[qproperty(QString, boxes)]
        #[qproperty(QString, error)]
        #[qproperty(bool, loading)]
        type ScreenTranslator = super::ScreenTranslatorRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn toggle(self: Pin<&mut ScreenTranslator>, screens_json: &QString, wanted: &QString);

        #[qinvokable]
        fn dismiss(self: Pin<&mut ScreenTranslator>);
    }

    impl cxx_qt::Threading for ScreenTranslator {}
}

use std::pin::Pin;
use std::sync::Arc;
use std::thread;

use anyhow::{Error, Result};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;
use kitsu_core::translator::{Capture, Screen, TranslatedBox};

const NO_BOXES: &str = "[]";

pub struct ScreenTranslatorRust {
    screen: QString,
    image: QString,
    boxes: QString,
    error: QString,
    loading: bool,
    run: u64,
    capture: Option<Arc<Capture>>,
}

impl Default for ScreenTranslatorRust {
    fn default() -> Self {
        Self {
            screen: QString::default(),
            image: QString::default(),
            boxes: QString::from(NO_BOXES),
            error: QString::default(),
            loading: false,
            run: 0,
            capture: None,
        }
    }
}

impl qobject::ScreenTranslator {
    fn toggle(mut self: Pin<&mut Self>, screens_json: &QString, wanted: &QString) {
        if self.loading || self.capture.is_some() {
            self.dismiss();
            return;
        }
        let screens = match serde_json::from_str::<Vec<Screen>>(&screens_json.to_string()) {
            Ok(screens) => screens,
            Err(error) => {
                tracing::error!("bad screen list: {error}");
                return;
            }
        };

        self.as_mut().set_loading(true);
        let run = self.run;
        let wanted = wanted.to_string();
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let capture = match Capture::take(&screens, &wanted) {
                Ok(capture) => Arc::new(capture),
                Err(error) => {
                    tracing::error!("cannot capture the screen: {error:#}");
                    let _ = qt_thread.queue(move |translator| {
                        if translator.run == run {
                            translator.dismiss();
                        }
                    });
                    return;
                }
            };
            let shown = Arc::clone(&capture);
            let _ = qt_thread.queue(move |translator| {
                if translator.run == run {
                    translator.show(shown);
                }
            });
            let result = Settings::load().translator.translate(&capture);
            let _ = qt_thread.queue(move |translator| {
                if translator.run == run {
                    translator.finish(result);
                }
            });
        });
    }

    fn show(mut self: Pin<&mut Self>, capture: Arc<Capture>) {
        self.as_mut().set_image(QString::from(&format!(
            "file://{}",
            capture.path().display()
        )));
        let screen = QString::from(&capture.screen);
        self.as_mut().rust_mut().get_mut().capture = Some(capture);
        self.set_screen(screen);
    }

    fn finish(mut self: Pin<&mut Self>, result: Result<Vec<TranslatedBox>>) {
        match result.and_then(|boxes| serde_json::to_string(&boxes).map_err(Error::from)) {
            Ok(boxes) => self.as_mut().set_boxes(QString::from(&boxes)),
            Err(error) => self
                .as_mut()
                .set_error(QString::from(&format!("{error:#}"))),
        }
        self.set_loading(false);
    }

    fn dismiss(mut self: Pin<&mut Self>) {
        self.as_mut().set_screen(QString::default());
        self.as_mut().set_image(QString::default());
        self.as_mut().set_boxes(QString::from(NO_BOXES));
        self.as_mut().set_error(QString::default());
        self.as_mut().set_loading(false);
        let mut rust = self.rust_mut();
        rust.run += 1;
        rust.capture = None;
    }
}
