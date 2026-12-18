#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type CrosshairCode = super::CrosshairCodeRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn shapes(self: &CrosshairCode, code: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;
use kitsu_core::crosshair::Crosshair;

#[derive(Default)]
pub struct CrosshairCodeRust;

impl qobject::CrosshairCode {
    fn shapes(&self, code: &QString) -> QString {
        let shapes = Crosshair::parse(&code.to_string()).shapes();
        QString::from(&serde_json::json!(shapes).to_string())
    }
}
