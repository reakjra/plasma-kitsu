use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use clap::ValueEnum;
use zbus::blocking::Connection;
use zbus::fdo::{self, RequestNameFlags};
use zbus::{Error, interface};

const BUS_NAME: &str = "io.github.reakjra.kitsu";
const OBJECT_PATH: &str = "/io/github/reakjra/kitsu";
const INTERFACE: &str = "io.github.reakjra.kitsu";

static REQUESTS: Mutex<Option<Receiver<Surface>>> = Mutex::new(None);

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Surface {
    Glyphs,
    Translate,
    Color,
    Overlay,
    Settings,
}

impl Surface {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Glyphs => "glyphs",
            Self::Translate => "translate",
            Self::Color => "color",
            Self::Overlay => "overlay",
            Self::Settings => "settings",
        }
    }
}

struct Opener {
    requests: Sender<Surface>,
}

#[interface(name = "io.github.reakjra.kitsu")]
impl Opener {
    fn open(&self, surface: &str) -> fdo::Result<()> {
        let surface = Surface::from_str(surface, false).map_err(fdo::Error::InvalidArgs)?;
        self.requests
            .send(surface)
            .map_err(|error| fdo::Error::Failed(error.to_string()))
    }
}

pub enum Instance {
    Primary(Connection),
    Forwarded,
}

impl Instance {
    pub fn acquire(surface: Option<Surface>) -> zbus::Result<Self> {
        let (sender, receiver) = channel();
        let connection = Connection::session()?;
        connection.object_server().at(
            OBJECT_PATH,
            Opener {
                requests: sender.clone(),
            },
        )?;

        match connection.request_name_with_flags(BUS_NAME, RequestNameFlags::DoNotQueue.into()) {
            Ok(_) => {}
            Err(Error::NameTaken) => {
                if let Some(surface) = surface {
                    connection.call_method(
                        Some(BUS_NAME),
                        OBJECT_PATH,
                        Some(INTERFACE),
                        "Open",
                        &surface.as_str(),
                    )?;
                }
                return Ok(Self::Forwarded);
            }
            Err(error) => return Err(error),
        }

        if let Some(surface) = surface {
            let _ = sender.send(surface);
        }
        *REQUESTS.lock().unwrap() = Some(receiver);
        Ok(Self::Primary(connection))
    }
}

pub fn take_requests() -> Option<Receiver<Surface>> {
    REQUESTS.lock().unwrap().take()
}
