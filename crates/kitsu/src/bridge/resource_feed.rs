#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, resources)]
        type ResourceFeed = super::ResourceFeedRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        fn start(self: Pin<&mut ResourceFeed>);

        #[qinvokable]
        fn stop(self: Pin<&mut ResourceFeed>);

        #[qinvokable]
        #[cxx_name = "rowLabels"]
        fn row_labels(self: &ResourceFeed) -> QString;
    }

    impl cxx_qt::Threading for ResourceFeed {}
}

use std::pin::Pin;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use kitsu_core::resources::{ResourceMonitor, Resources, Row, Rows};
use kitsu_core::settings::Settings;
use kitsu_core::toml_file::TomlFile;

const NO_RESOURCES: &str = "[]";
const SHORTEST_INTERVAL_MS: i32 = 250;

struct Worker {
    options: Resources,
    _stop: Sender<()>,
}

pub struct ResourceFeedRust {
    resources: QString,
    worker: Option<Worker>,
}

impl Default for ResourceFeedRust {
    fn default() -> Self {
        Self {
            resources: QString::from(NO_RESOURCES),
            worker: None,
        }
    }
}

impl qobject::ResourceFeed {
    fn start(mut self: Pin<&mut Self>) {
        let options = Settings::load().resources;
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.options == options)
        {
            return;
        }

        let (stop, stopped) = channel();
        self.as_mut().rust_mut().worker = Some(Worker {
            options: options.clone(),
            _stop: stop,
        });
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let interval = options.interval_ms.max(SHORTEST_INTERVAL_MS) as u64;
            let mut monitor = ResourceMonitor::new(options);
            while stopped.recv_timeout(Duration::from_millis(interval))
                == Err(RecvTimeoutError::Timeout)
            {
                let resources = match serde_json::to_string(&monitor.sample()) {
                    Ok(resources) => QString::from(&resources),
                    Err(error) => {
                        tracing::error!("cannot describe resources: {error}");
                        return;
                    }
                };
                if qt_thread
                    .queue(move |feed| feed.set_resources(resources))
                    .is_err()
                {
                    return;
                }
            }
        });
    }

    fn row_labels(&self) -> QString {
        let labelled = |rows: Vec<Row>| -> Vec<_> {
            rows.into_iter()
                .map(|row| serde_json::json!({ "row": row, "label": row.label() }))
                .collect()
        };
        let Rows { cpu, memory, gpu } = Rows::default();
        let labels = serde_json::json!({
            "cpu": labelled(cpu),
            "memory": labelled(memory),
            "gpu": labelled(gpu),
        });
        QString::from(&labels.to_string())
    }

    fn stop(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().worker = None;
        self.set_resources(QString::from(NO_RESOURCES));
    }
}
