#[cxx::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QtGui/QGuiApplication>);
        type QGuiApplication;

        #[Self = "QGuiApplication"]
        #[cxx_name = "setQuitOnLastWindowClosed"]
        fn set_quit_on_last_window_closed(quit: bool);
    }
}
