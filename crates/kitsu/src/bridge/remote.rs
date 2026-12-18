#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Remote = super::RemoteRust;
    }

    unsafe extern "RustQt" {
        #[qsignal]
        fn requested(self: Pin<&mut Remote>, surface: &QString);

        #[qinvokable]
        fn listen(self: Pin<&mut Remote>);
    }

    impl cxx_qt::Threading for Remote {}
}

use std::pin::Pin;
use std::thread;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use crate::instance::take_requests;

#[derive(Default)]
pub struct RemoteRust;

impl qobject::Remote {
    fn listen(self: Pin<&mut Self>) {
        let Some(requests) = take_requests() else {
            return;
        };
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            for surface in requests {
                let delivered = qt_thread
                    .queue(move |remote| remote.requested(&QString::from(surface.as_str())));
                if delivered.is_err() {
                    break;
                }
            }
        });
    }
}
