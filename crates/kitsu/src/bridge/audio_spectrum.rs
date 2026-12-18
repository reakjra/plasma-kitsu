#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, levels)]
        type AudioSpectrum = super::AudioSpectrumRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "setRunning"]
        fn set_running(self: Pin<&mut AudioSpectrum>, running: bool);
    }

    impl cxx_qt::Threading for AudioSpectrum {}
}

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use kitsu_core::spectrum::Spectrum;

const SILENCE: &str = "[]";

pub struct AudioSpectrumRust {
    levels: QString,
    spectrum: Option<Spectrum>,
}

impl Default for AudioSpectrumRust {
    fn default() -> Self {
        Self {
            levels: QString::from(SILENCE),
            spectrum: None,
        }
    }
}

impl qobject::AudioSpectrum {
    fn set_running(mut self: Pin<&mut Self>, running: bool) {
        if running == self.spectrum.is_some() {
            return;
        }
        if !running {
            self.as_mut().rust_mut().spectrum = None;
            self.set_levels(QString::from(SILENCE));
            return;
        }
        let qt_thread = self.qt_thread();
        let spectrum = Spectrum::start(move |levels| {
            let levels = QString::from(&serde_json::json!(levels).to_string());
            qt_thread
                .queue(move |audio| {
                    if audio.spectrum.is_some() {
                        audio.set_levels(levels);
                    }
                })
                .is_ok()
        });
        match spectrum {
            Ok(spectrum) => self.as_mut().rust_mut().spectrum = Some(spectrum),
            Err(error) => tracing::warn!("no visualizer: {error:#}"),
        }
    }
}
