#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, google_vision, cxx_name = "googleVision")]
        #[qproperty(QString, deepl)]
        #[qproperty(QString, error)]
        type ApiKeyring = super::ApiKeyringRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn load(self: Pin<&mut ApiKeyring>);

        #[qinvokable]
        #[cxx_name = "storeGoogleVision"]
        fn store_google_vision(self: Pin<&mut ApiKeyring>, value: &QString);

        #[qinvokable]
        #[cxx_name = "storeDeepl"]
        fn store_deepl(self: Pin<&mut ApiKeyring>, value: &QString);
    }

    impl cxx_qt::Threading for ApiKeyring {}
}

use std::pin::Pin;
use std::thread;

use anyhow::Result;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use kitsu_core::keyring::{ApiKey, ApiKeys};
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;

#[derive(Default)]
pub struct ApiKeyringRust {
    google_vision: QString,
    deepl: QString,
    error: QString,
}

impl qobject::ApiKeyring {
    fn load(self: Pin<&mut Self>) {
        self.access(ApiKeys::load);
    }

    fn store_google_vision(self: Pin<&mut Self>, value: &QString) {
        if *value != self.google_vision {
            self.store(ApiKey::GoogleVision, value);
        }
    }

    fn store_deepl(self: Pin<&mut Self>, value: &QString) {
        if *value != self.deepl {
            self.store(ApiKey::Deepl, value);
        }
    }

    fn store(self: Pin<&mut Self>, key: ApiKey, value: &QString) {
        let value = value.to_string();
        self.access(move |application| {
            ApiKeys::store(application, key, value.trim())?;
            ApiKeys::load(application)
        });
    }

    fn access(self: Pin<&mut Self>, action: impl FnOnce(&str) -> Result<ApiKeys> + Send + 'static) {
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let result = action(&Settings::load().translator.keyring_application);
            let _ = qt_thread.queue(move |keyring| keyring.update(result));
        });
    }

    fn update(mut self: Pin<&mut Self>, result: Result<ApiKeys>) {
        match result {
            Ok(keys) => {
                let value = |key| QString::from(keys.get(key).unwrap_or_default());
                self.as_mut().set_google_vision(value(ApiKey::GoogleVision));
                self.as_mut().set_deepl(value(ApiKey::Deepl));
                self.set_error(QString::default());
            }
            Err(error) => self.set_error(QString::from(&format!("{error:#}"))),
        }
    }
}
