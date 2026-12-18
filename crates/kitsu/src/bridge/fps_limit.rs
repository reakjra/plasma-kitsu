#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type FpsLimit = super::FpsLimitRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn apply(self: &FpsLimit, limit: i32) -> QString;

        #[qinvokable]
        fn current(self: &FpsLimit) -> QString;

        #[qinvokable]
        fn describe(self: &FpsLimit, path: &QString, key: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;
use kitsu_core::fps_limiter::LimitFile;
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;

#[derive(Default)]
pub struct FpsLimitRust;

impl qobject::FpsLimit {
    fn apply(&self, limit: i32) -> QString {
        let errors = Settings::load()
            .fps_limiter
            .apply(u32::try_from(limit).unwrap_or_default());
        QString::from(&errors.join("\n"))
    }

    fn current(&self) -> QString {
        QString::from(&Settings::load().fps_limiter.current().join(" / "))
    }

    fn describe(&self, path: &QString, key: &QString) -> QString {
        let file = LimitFile {
            path: path.to_string(),
            key: key.to_string(),
        };
        let description = match file.current() {
            Ok(Some(limit)) => format!("Currently {limit}"),
            Ok(None) => format!("{} is not set yet", file.key),
            Err(error) => format!("{error:#}"),
        };
        QString::from(&description)
    }
}
