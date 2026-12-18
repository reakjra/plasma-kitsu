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
        #[qproperty(QString, error)]
        type NotesFile = super::NotesFileRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn load(self: Pin<&mut NotesFile>, path: &QString) -> QString;

        #[qinvokable]
        fn save(self: Pin<&mut NotesFile>, tabs_json: &QString);

        #[qinvokable]
        #[cxx_name = "importText"]
        fn import_text(self: Pin<&mut NotesFile>, file: &QUrl) -> QString;

        #[qinvokable]
        #[cxx_name = "exportText"]
        fn export_text(self: Pin<&mut NotesFile>, file: &QUrl, text: &QString);
    }
}

use std::fs;
use std::pin::Pin;

use anyhow::{Context, Result};
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};
use kitsu_core::notes::Notes;

#[derive(Default)]
pub struct NotesFileRust {
    error: QString,
    notes: Option<Notes>,
}

impl qobject::NotesFile {
    fn load(mut self: Pin<&mut Self>, path: &QString) -> QString {
        let result = Notes::open(&path.to_string()).and_then(|notes| {
            let tabs = serde_json::to_string(notes.tabs())?;
            Ok((notes, tabs))
        });
        self.as_mut().rust_mut().notes = None;
        self.as_mut()
            .report(result)
            .map(|(notes, tabs)| {
                self.rust_mut().notes = Some(notes);
                QString::from(&tabs)
            })
            .unwrap_or_default()
    }

    fn save(mut self: Pin<&mut Self>, tabs_json: &QString) {
        let tabs = serde_json::from_str(&tabs_json.to_string());
        let mut rust = self.as_mut().rust_mut();
        let Some(notes) = rust.notes.as_mut() else {
            return;
        };
        let result = tabs.map_err(Into::into).and_then(|tabs| notes.save(tabs));
        self.report(result);
    }

    fn import_text(self: Pin<&mut Self>, file: &QUrl) -> QString {
        let result = local_path(file).and_then(|path| {
            fs::read_to_string(&path).with_context(|| format!("cannot read {path}"))
        });
        self.report(result)
            .map(|text| QString::from(&text))
            .unwrap_or_default()
    }

    fn export_text(self: Pin<&mut Self>, file: &QUrl, text: &QString) {
        let result = local_path(file).and_then(|path| {
            fs::write(&path, text.to_string()).with_context(|| format!("cannot write {path}"))
        });
        self.report(result);
    }

    fn report<T>(self: Pin<&mut Self>, result: Result<T>) -> Option<T> {
        match result {
            Ok(value) => {
                self.set_error(QString::default());
                Some(value)
            }
            Err(error) => {
                self.set_error(QString::from(&format!("{error:#}")));
                None
            }
        }
    }
}

fn local_path(file: &QUrl) -> Result<String> {
    file.to_local_file()
        .map(|path| path.to_string())
        .context("only local files are supported")
}
