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
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(i32, count)]
        #[qproperty(i32, total_count, cxx_name = "totalCount")]
        #[qproperty(bool, ready)]
        #[qproperty(bool, held)]
        #[qproperty(bool, ending)]
        #[qproperty(QString, error)]
        type ProcessModel = super::ProcessModelRust;
    }

    unsafe extern "RustQt" {
        #[cxx_name = "rowCount"]
        #[cxx_override]
        fn row_count(self: &ProcessModel, parent: &QModelIndex) -> i32;

        #[cxx_override]
        fn data(self: &ProcessModel, index: &QModelIndex, role: i32) -> QVariant;

        #[cxx_name = "roleNames"]
        #[cxx_override]
        fn role_names(self: &ProcessModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        fn refresh(self: Pin<&mut ProcessModel>);

        #[qinvokable]
        fn filter(self: Pin<&mut ProcessModel>, text: &QString);

        #[qinvokable]
        #[cxx_name = "sortBy"]
        fn sort_by(self: Pin<&mut ProcessModel>, key: &QString, descending: bool);

        #[qinvokable]
        fn terminate(self: Pin<&mut ProcessModel>, pid: i32);

        #[qinvokable]
        fn kill(self: Pin<&mut ProcessModel>, pid: i32);

        #[qinvokable]
        fn watch(self: Pin<&mut ProcessModel>);

        #[cxx_name = "beginInsertRows"]
        #[inherit]
        fn begin_insert_rows(
            self: Pin<&mut ProcessModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[cxx_name = "endInsertRows"]
        #[inherit]
        fn end_insert_rows(self: Pin<&mut ProcessModel>);

        #[cxx_name = "beginRemoveRows"]
        #[inherit]
        fn begin_remove_rows(
            self: Pin<&mut ProcessModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[cxx_name = "endRemoveRows"]
        #[inherit]
        fn end_remove_rows(self: Pin<&mut ProcessModel>);

        #[cxx_name = "index"]
        #[inherit]
        fn model_index(
            self: &ProcessModel,
            row: i32,
            column: i32,
            parent: &QModelIndex,
        ) -> QModelIndex;

        #[cxx_name = "dataChanged"]
        #[inherit]
        fn data_changed(
            self: Pin<&mut ProcessModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    impl cxx_qt::Threading for ProcessModel {}
}

use std::collections::HashSet;
use std::pin::Pin;
use std::thread;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{
    QByteArray, QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QString, QVariant,
};
use kitsu_core::processes::{ProcessTable, Snapshot, SortKey};
use kitsu_sysinfo::process::Signal;

const ROLE_PID: i32 = 0x0100;
const ROLE_NAME: i32 = 0x0101;
const ROLE_COMMAND: i32 = 0x0102;
const ROLE_USER: i32 = 0x0103;
const ROLE_CPU_PERCENT: i32 = 0x0104;
const ROLE_MEMORY_PERCENT: i32 = 0x0105;
const ROLE_MEMORY: i32 = 0x0106;
const ROLE_STATUS: i32 = 0x0107;

const ROLES: [(i32, &str); 8] = [
    (ROLE_PID, "pid"),
    (ROLE_NAME, "name"),
    (ROLE_COMMAND, "command"),
    (ROLE_USER, "user"),
    (ROLE_CPU_PERCENT, "cpuPercent"),
    (ROLE_MEMORY_PERCENT, "memoryPercent"),
    (ROLE_MEMORY, "memory"),
    (ROLE_STATUS, "status"),
];

#[derive(Default)]
pub struct ProcessModelRust {
    count: i32,
    total_count: i32,
    ready: bool,
    held: bool,
    ending: bool,
    error: QString,
    scanning: bool,
    table: ProcessTable,
    rows: Vec<i32>,
}

impl qobject::ProcessModel {
    fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rows.len() as i32
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(process) = self
            .rows
            .get(index.row() as usize)
            .and_then(|pid| self.table.get(*pid))
        else {
            return QVariant::default();
        };
        match role {
            ROLE_PID => QVariant::from(&process.pid),
            ROLE_NAME => QVariant::from(&QString::from(&process.name)),
            ROLE_COMMAND => QVariant::from(&QString::from(&process.command)),
            ROLE_USER => QVariant::from(&QString::from(&process.user)),
            ROLE_CPU_PERCENT => QVariant::from(&process.cpu_percent),
            ROLE_MEMORY_PERCENT => QVariant::from(&process.memory_percent),
            ROLE_MEMORY => QVariant::from(&QString::from(&process.memory())),
            ROLE_STATUS => QVariant::from(&QString::from(process.status().as_str())),
            _ => QVariant::default(),
        }
    }

    fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        for (role, name) in ROLES {
            roles.insert(role, QByteArray::from(name));
        }
        roles
    }

    fn refresh(mut self: Pin<&mut Self>) {
        if self.scanning {
            return;
        }
        self.as_mut().rust_mut().scanning = true;
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let snapshot = Snapshot::take();
            let _ = qt_thread.queue(move |model| model.apply(&snapshot));
        });
    }

    fn apply(mut self: Pin<&mut Self>, snapshot: &Snapshot) {
        self.as_mut().rust_mut().scanning = false;
        if self.held {
            return;
        }
        self.as_mut().rust_mut().table.apply(snapshot);
        self.show();
    }

    fn filter(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().rust_mut().table.set_filter(&text.to_string());
        self.show();
    }

    fn sort_by(mut self: Pin<&mut Self>, key: &QString, descending: bool) {
        let key = match key.to_string().as_str() {
            "memory" => SortKey::Memory,
            "name" => SortKey::Name,
            _ => SortKey::Cpu,
        };
        self.as_mut().rust_mut().table.set_sort(key, descending);
        self.show();
    }

    fn terminate(self: Pin<&mut Self>, pid: i32) {
        self.end(pid, Signal::Terminate);
    }

    fn kill(self: Pin<&mut Self>, pid: i32) {
        self.end(pid, Signal::Kill);
    }

    fn end(mut self: Pin<&mut Self>, pid: i32, signal: Signal) {
        let error = match self.as_mut().rust_mut().table.end(pid, signal) {
            Ok(()) => String::new(),
            Err(error) => format!("{error:#}"),
        };
        self.as_mut().set_error(QString::from(&error));
        self.watch();
    }

    fn watch(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().table.watch();
        let ending = self.table.ending();
        self.as_mut().set_ending(ending);
        self.announce_rows();
    }

    fn show(mut self: Pin<&mut Self>) {
        let next = self.table.visible();
        self.as_mut()
            .remove_missing(&next.iter().copied().collect());
        self.as_mut().append_new(&next);
        self.as_mut().rust_mut().rows = next;
        self.as_mut().announce_rows();

        let (count, total, ready, ending) = (
            self.rows.len() as i32,
            self.table.len() as i32,
            self.table.ready(),
            self.table.ending(),
        );
        self.as_mut().set_count(count);
        self.as_mut().set_total_count(total);
        self.as_mut().set_ready(ready);
        self.set_ending(ending);
    }

    fn remove_missing(mut self: Pin<&mut Self>, keep: &HashSet<i32>) {
        let mut end = self.rows.len();
        while end > 0 {
            let last = end - 1;
            if keep.contains(&self.rows[last]) {
                end = last;
                continue;
            }
            let first = self.rows[..last]
                .iter()
                .rposition(|pid| keep.contains(pid))
                .map_or(0, |kept| kept + 1);
            self.as_mut()
                .begin_remove_rows(&QModelIndex::default(), first as i32, last as i32);
            self.as_mut().rust_mut().rows.drain(first..=last);
            self.as_mut().end_remove_rows();
            end = first;
        }
    }

    fn append_new(mut self: Pin<&mut Self>, next: &[i32]) {
        let shown: HashSet<_> = self.rows.iter().copied().collect();
        let added: Vec<_> = next
            .iter()
            .copied()
            .filter(|pid| !shown.contains(pid))
            .collect();
        if added.is_empty() {
            return;
        }
        let first = self.rows.len() as i32;
        let last = first + added.len() as i32 - 1;
        self.as_mut()
            .begin_insert_rows(&QModelIndex::default(), first, last);
        self.as_mut().rust_mut().rows.extend(added);
        self.end_insert_rows();
    }

    fn announce_rows(self: Pin<&mut Self>) {
        if self.rows.is_empty() {
            return;
        }
        let last = self.rows.len() as i32 - 1;
        let top = self.model_index(0, 0, &QModelIndex::default());
        let bottom = self.model_index(last, 0, &QModelIndex::default());
        self.data_changed(&top, &bottom, &QList::default());
    }
}
