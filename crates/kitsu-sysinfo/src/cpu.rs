use crate::sysfs;
use std::path::{Path, PathBuf};

const CPU_ROOT: &str = "/sys/devices/system/cpu";
const HWMON_NAMES: &[&str] = &["coretemp", "k10temp", "zenpower"];
const TEMP_LABELS: &[&str] = &["Package id 0", "Tctl", "Tdie"];

pub struct Statics {
    pub model: String,
    pub max_frequency: f64,
}

pub struct Sample {
    pub usage: Option<f64>,
    pub total: i64,
    pub idle: i64,
}

fn labelled_value<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    let (key, value) = line.split_once(':')?;
    (key.trim() == label).then(|| value.trim())
}

pub fn statics() -> Statics {
    let cpuinfo = sysfs::read_text("/proc/cpuinfo").unwrap_or_default();
    Statics {
        model: cpuinfo
            .lines()
            .find_map(|line| labelled_value(line, "model name"))
            .unwrap_or_default()
            .to_owned(),
        max_frequency: ["cpuinfo_max_freq", "scaling_max_freq"]
            .into_iter()
            .find_map(|file| sysfs::read_f64(format!("{CPU_ROOT}/cpu0/cpufreq/{file}")))
            .map(|khz| khz / 1_000_000.0)
            .unwrap_or_default(),
    }
}

pub fn hwmon() -> Option<PathBuf> {
    sysfs::hwmon_with_name("/sys/class/hwmon", HWMON_NAMES)
}

pub fn temperature(hwmon: &Path) -> Option<f64> {
    sysfs::labelled_temp(hwmon, TEMP_LABELS).or_else(|| sysfs::first_temp(hwmon))
}

pub fn sample(last_total: i64, last_idle: i64) -> Option<Sample> {
    let stat = sysfs::read_text("/proc/stat")?;
    let fields: Vec<i64> = stat
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .filter_map(|field| field.parse().ok())
        .collect();
    if fields.len() < 4 {
        return None;
    }

    let total: i64 = fields.iter().sum();
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);

    let total_delta = total - last_total;
    let idle_delta = idle - last_idle;
    let usage =
        (total_delta > 0).then(|| (1.0 - idle_delta as f64 / total_delta as f64).clamp(0.0, 1.0));

    Some(Sample { usage, total, idle })
}

#[derive(Debug, PartialEq)]
pub struct Frequency {
    pub highest: f64,
    pub average: f64,
}

impl Frequency {
    fn of(cores: &[f64]) -> Option<Self> {
        let highest = cores.iter().copied().reduce(f64::max)?;
        Some(Self {
            highest,
            average: cores.iter().sum::<f64>() / cores.len() as f64,
        })
    }
}

pub fn frequency() -> Option<Frequency> {
    let scaling: Vec<f64> = sysfs::numbered_entries(CPU_ROOT, "cpu")
        .iter()
        .filter_map(|cpu| sysfs::read_f64(cpu.join("cpufreq/scaling_cur_freq")))
        .map(|khz| khz / 1_000_000.0)
        .collect();
    Frequency::of(&scaling).or_else(|| {
        let reported: Vec<f64> = sysfs::read_text("/proc/cpuinfo")?
            .lines()
            .filter_map(|line| labelled_value(line, "cpu MHz")?.parse().ok())
            .map(|mhz: f64| mhz / 1000.0)
            .collect();
        Frequency::of(&reported)
    })
}
