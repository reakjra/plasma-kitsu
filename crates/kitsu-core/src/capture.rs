use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use dirs::runtime_dir;
use image::{DynamicImage, RgbImage};
use serde::Deserialize;
use tempfile::{Builder, TempDir};

use crate::APP_NAME;
use crate::color::Color;

#[derive(Deserialize)]
struct Screen {
    name: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub struct Capture {
    pub screen: String,
    pub image: RgbImage,
    path: PathBuf,
    _dir: TempDir,
}

impl Capture {
    pub fn take(screens_json: &str, wanted: &str) -> Result<Self> {
        let screens: Vec<Screen> = serde_json::from_str(screens_json).context("bad screen list")?;
        let screen = screens
            .iter()
            .find(|screen| screen.name == wanted)
            .or(screens.first())
            .context("no screens")?;

        let dir = Builder::new()
            .prefix(APP_NAME)
            .tempdir_in(runtime_dir().context("XDG_RUNTIME_DIR is not set")?)?;
        let desktop = dir.path().join("desktop.png");
        let output = Command::new("spectacle")
            .args(["--background", "--nonotify", "--fullscreen", "--output"])
            .arg(&desktop)
            .output()
            .context("cannot run spectacle")?;
        ensure!(
            output.status.success() && desktop.exists(),
            "spectacle could not capture the screen: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );

        Self::from_desktop(image::open(&desktop)?, screen, &screens, dir)
    }

    fn from_desktop(
        desktop: DynamicImage,
        screen: &Screen,
        screens: &[Screen],
        dir: TempDir,
    ) -> Result<Self> {
        let left = screens.iter().map(|s| s.x).fold(f64::INFINITY, f64::min);
        let top = screens.iter().map(|s| s.y).fold(f64::INFINITY, f64::min);
        let right = screens
            .iter()
            .map(|s| s.x + s.width)
            .fold(f64::NEG_INFINITY, f64::max);
        let pixel_ratio = f64::from(desktop.width()) / (right - left);
        let pixels = |length: f64| (length * pixel_ratio).round() as u32;

        let image = desktop
            .crop_imm(
                pixels(screen.x - left),
                pixels(screen.y - top),
                pixels(screen.width),
                pixels(screen.height),
            )
            .into_rgb8();
        let path = dir.path().join("screen.png");
        image.save(&path)?;

        Ok(Self {
            screen: screen.name.clone(),
            image,
            path,
            _dir: dir,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn url(&self) -> String {
        format!("file://{}", self.path.display())
    }

    pub fn pixel(&self, x: i32, y: i32) -> Option<Color> {
        self.image
            .get_pixel_checked(x.try_into().ok()?, y.try_into().ok()?)
            .copied()
    }
}
