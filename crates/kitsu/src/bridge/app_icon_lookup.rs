#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type AppIconLookup = super::AppIconLookupRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn find(self: &AppIconLookup, names: &QStringList) -> QString;
    }
}

use cxx_qt_lib::{QList, QString, QStringList};
use kitsu_core::app_icons::AppIcons;

pub struct AppIconLookupRust {
    icons: AppIcons,
}

impl Default for AppIconLookupRust {
    fn default() -> Self {
        Self {
            icons: AppIcons::installed(),
        }
    }
}

impl qobject::AppIconLookup {
    fn find(&self, names: &QStringList) -> QString {
        let names: Vec<String> = QList::<QString>::from(names)
            .iter()
            .map(ToString::to_string)
            .collect();
        self.icons
            .find(names.iter().map(String::as_str))
            .map(QString::from)
            .unwrap_or_default()
    }
}
