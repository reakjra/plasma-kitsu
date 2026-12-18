#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(bool, list_layout, cxx_name = "listLayout")]
        #[qproperty(QString, error)]
        type GlyphModel = super::GlyphModelRust;
    }

    unsafe extern "RustQt" {
        #[cxx_name = "rowCount"]
        #[cxx_override]
        fn row_count(self: &GlyphModel, parent: &QModelIndex) -> i32;

        #[cxx_override]
        fn data(self: &GlyphModel, index: &QModelIndex, role: i32) -> QVariant;

        #[cxx_name = "roleNames"]
        #[cxx_override]
        fn role_names(self: &GlyphModel) -> QHash_i32_QByteArray;

        #[cxx_name = "beginResetModel"]
        #[inherit]
        fn begin_reset_model(self: Pin<&mut GlyphModel>);

        #[cxx_name = "endResetModel"]
        #[inherit]
        fn end_reset_model(self: Pin<&mut GlyphModel>);

        #[qinvokable]
        fn load(self: Pin<&mut GlyphModel>, sources_json: &QString);

        #[qinvokable]
        fn search(self: Pin<&mut GlyphModel>, query: &QString);

        #[qinvokable]
        #[cxx_name = "textAt"]
        fn text_at(self: &GlyphModel, row: i32) -> QString;

        #[qinvokable]
        fn describe(self: &GlyphModel, path: &QString) -> QString;
    }
}

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant};
use kitsu_core::glyphs::{Glyph, GlyphSource, Layout, search};

const ROLE_GLYPH: i32 = 0x0100;
const ROLE_LABEL: i32 = 0x0101;

struct LoadedSource {
    source: GlyphSource,
    glyphs: Result<Vec<Glyph>, String>,
}

impl From<GlyphSource> for LoadedSource {
    fn from(source: GlyphSource) -> Self {
        let glyphs = source
            .read()
            .map_err(|error| format!("{}: {error}", source.path));
        Self { source, glyphs }
    }
}

#[derive(Default)]
pub struct GlyphModelRust {
    list_layout: bool,
    error: QString,
    sources: Vec<LoadedSource>,
    matches: Vec<Glyph>,
}

impl GlyphModelRust {
    fn resolve<'a>(&self, query: &'a str) -> Option<(&LoadedSource, &'a str)> {
        self.sources
            .iter()
            .filter(|loaded| !loaded.source.prefix.is_empty())
            .find_map(|loaded| Some((loaded, query.strip_prefix(&loaded.source.prefix)?)))
            .or_else(|| self.sources.first().map(|loaded| (loaded, query)))
    }
}

impl qobject::GlyphModel {
    fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.matches.len() as i32
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(glyph) = self.matches.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role {
            ROLE_GLYPH => QVariant::from(&QString::from(&glyph.text)),
            ROLE_LABEL => QVariant::from(&QString::from(&glyph.label)),
            _ => QVariant::default(),
        }
    }

    fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        roles.insert_clone(&ROLE_GLYPH, &QByteArray::from("glyph"));
        roles.insert_clone(&ROLE_LABEL, &QByteArray::from("label"));
        roles
    }

    fn load(mut self: Pin<&mut Self>, sources_json: &QString) {
        let sources = serde_json::from_str::<Vec<GlyphSource>>(&sources_json.to_string())
            .unwrap_or_else(|error| {
                tracing::error!("bad glyph sources: {error}");
                Vec::new()
            });
        self.as_mut().rust_mut().get_mut().sources =
            sources.into_iter().map(LoadedSource::from).collect();
    }

    fn search(mut self: Pin<&mut Self>, query: &QString) {
        let query = query.to_string();
        let (matches, error, list_layout) = match self.resolve(&query) {
            Some((loaded, term)) => {
                let list_layout = loaded.source.layout == Layout::List;
                match &loaded.glyphs {
                    Ok(glyphs) => (search(glyphs, term), String::new(), list_layout),
                    Err(error) => (Vec::new(), error.clone(), list_layout),
                }
            }
            None => (Vec::new(), String::new(), false),
        };

        self.as_mut().set_error(QString::from(&error));
        self.as_mut().set_list_layout(list_layout);
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().get_mut().matches = matches;
        self.as_mut().end_reset_model();
    }

    fn text_at(&self, row: i32) -> QString {
        self.matches
            .get(row as usize)
            .map(|glyph| QString::from(&glyph.text))
            .unwrap_or_default()
    }

    fn describe(&self, path: &QString) -> QString {
        let source = GlyphSource {
            name: String::new(),
            path: path.to_string(),
            prefix: String::new(),
            layout: Layout::default(),
        };
        let description = match source.read() {
            Ok(glyphs) => format!("{} glyphs", glyphs.len()),
            Err(error) => error.to_string(),
        };
        QString::from(&description)
    }
}
