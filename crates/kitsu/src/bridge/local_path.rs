#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type LocalPath = super::LocalPathRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "of"]
        fn of_url(self: &LocalPath, url: &QUrl) -> QString;
    }
}

use cxx_qt_lib::{QString, QUrl};

#[derive(Default)]
pub struct LocalPathRust;

impl qobject::LocalPath {
    fn of_url(&self, url: &QUrl) -> QString {
        url.to_local_file().unwrap_or_else(|| url.to_qstring())
    }
}
