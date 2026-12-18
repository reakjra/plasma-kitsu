mod bridge;
mod instance;

use std::env;
use std::process::ExitCode;

use clap::Parser;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use cxx_qt_lib_extras::QApplication;
use tracing_subscriber::EnvFilter;

use crate::bridge::application::ffi::QGuiApplication as QtApplication;
use crate::bridge::heap::limit_arenas;
use crate::instance::{Instance, Surface};

const DESKTOP_FILE: &str = "io.github.reakjra.kitsu";
const STYLE_VARIABLE: &str = "QT_QUICK_CONTROLS_STYLE";

#[derive(Parser)]
#[command(name = "plasma-kitsu", version, about)]
struct Cli {
    /// What to open
    #[arg(value_enum, default_value = "settings")]
    surface: Surface,

    /// Start without opening anything
    #[arg(long)]
    background: bool,
}

fn main() -> ExitCode {
    limit_arenas();
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();

    let surface = (!cli.background).then_some(cli.surface);
    let _connection = match Instance::acquire(surface) {
        Ok(Instance::Primary(connection)) => connection,
        Ok(Instance::Forwarded) => return ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("session bus: {error}");
            return ExitCode::FAILURE;
        }
    };

    if env::var_os(STYLE_VARIABLE).is_none() {
        unsafe { env::set_var(STYLE_VARIABLE, "org.kde.desktop") };
    }

    let mut app = QApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(DESKTOP_FILE));
    QtApplication::set_quit_on_last_window_closed(false);

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/kitsu/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
    ExitCode::SUCCESS
}
