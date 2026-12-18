#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type ActiveOutput = super::ActiveOutputRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn name(self: &ActiveOutput) -> QString;
    }
}

use cxx_qt_lib::QString;
use kitsu_core::kwin::active_output;

#[derive(Default)]
pub struct ActiveOutputRust;

impl qobject::ActiveOutput {
    fn name(&self) -> QString {
        active_output()
            .map(|name| QString::from(&name))
            .unwrap_or_default()
    }
}
