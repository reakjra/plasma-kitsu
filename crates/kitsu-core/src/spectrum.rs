use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::thread;

use anyhow::{Context, Result};
use tempfile::NamedTempFile;

const LOUDEST: f64 = 1000.0;
const SMOOTHING: usize = 2;
const FOLLOW_GRAPH_LATENCY: (&str, &str) = ("PIPEWIRE_PROPS", "{ node.latency = null }");
const CONFIG: &str = "\
[general]
mode = waves
framerate = 60
autosens = 1
bars = 50

[output]
method = raw
raw_target = /dev/stdout
data_format = ascii
ascii_max_range = 1000
channels = mono
mono_option = average

[smoothing]
noise_reduction = 20
";

pub struct Spectrum {
    cava: Child,
    _config: NamedTempFile,
}

impl Spectrum {
    pub fn start(mut on_levels: impl FnMut(Vec<f64>) -> bool + Send + 'static) -> Result<Self> {
        let mut config = NamedTempFile::new()?;
        config.write_all(CONFIG.as_bytes())?;
        let mut cava = Command::new("cava")
            .arg("-p")
            .arg(config.path())
            .env(FOLLOW_GRAPH_LATENCY.0, FOLLOW_GRAPH_LATENCY.1)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("cannot run cava")?;
        let output = cava.stdout.take().context("cava has no output")?;
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if !on_levels(smoothed(&parse(&line))) {
                    break;
                }
            }
        });
        Ok(Self {
            cava,
            _config: config,
        })
    }
}

impl Drop for Spectrum {
    fn drop(&mut self) {
        let _ = self.cava.kill();
        let _ = self.cava.wait();
    }
}

fn parse(line: &str) -> Vec<f64> {
    line.split(';')
        .filter_map(|level| level.trim().parse::<f64>().ok())
        .map(|level| (level / LOUDEST).clamp(0.0, 1.0))
        .collect()
}

fn smoothed(levels: &[f64]) -> Vec<f64> {
    (0..levels.len())
        .map(|position| {
            let near = &levels
                [position.saturating_sub(SMOOTHING)..(position + SMOOTHING + 1).min(levels.len())];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect()
}
