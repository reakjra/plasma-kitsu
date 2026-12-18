use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use kitsu_sysinfo::{cpu, gpu, memory};
use serde::{Deserialize, Serialize};

const KB_PER_GB: f64 = 1024.0 * 1024.0;
const BYTES_PER_GB: f64 = KB_PER_GB * 1024.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    Load,
    FastestCore,
    AverageCore,
    Used,
    Free,
    Total,
    Vram,
    Temperature,
    JunctionTemperature,
    MemoryTemperature,
    Fan,
    Power,
}

impl Row {
    pub fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::FastestCore => "Fastest core",
            Self::AverageCore => "Average core",
            Self::Used => "Used",
            Self::Free => "Free",
            Self::Total => "Total",
            Self::Vram => "VRAM",
            Self::Temperature => "Temperature",
            Self::JunctionTemperature => "Junction",
            Self::MemoryTemperature => "Memory",
            Self::Fan => "Fan",
            Self::Power => "Power",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rows {
    pub cpu: Vec<Row>,
    pub memory: Vec<Row>,
    pub gpu: Vec<Row>,
}

impl Default for Rows {
    fn default() -> Self {
        Self {
            cpu: vec![
                Row::Load,
                Row::FastestCore,
                Row::AverageCore,
                Row::Temperature,
            ],
            memory: vec![Row::Used, Row::Free, Row::Total],
            gpu: vec![
                Row::Load,
                Row::Vram,
                Row::Temperature,
                Row::JunctionTemperature,
                Row::MemoryTemperature,
                Row::Fan,
                Row::Power,
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Resources {
    pub cpu: bool,
    pub memory: bool,
    pub swap: bool,
    pub gpu: bool,
    pub integrated_gpu: bool,
    pub interval_ms: i32,
    pub history_length: i32,
    pub rows: Rows,
}

impl Default for Resources {
    fn default() -> Self {
        Self {
            cpu: true,
            memory: true,
            swap: false,
            gpu: true,
            integrated_gpu: false,
            interval_ms: 2000,
            history_length: 60,
            rows: Rows::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Detail {
    row: Row,
    label: &'static str,
    value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resource {
    name: String,
    capacity: String,
    history: VecDeque<f64>,
    details: Vec<Detail>,
}

pub struct ResourceMonitor {
    options: Resources,
    cpu: cpu::Statics,
    cpu_sensor: Option<PathBuf>,
    cpu_ticks: (i64, i64),
    gpus: Vec<(String, gpu::Device)>,
    histories: HashMap<String, VecDeque<f64>>,
}

impl ResourceMonitor {
    pub fn new(options: Resources) -> Self {
        let cpu_ticks = cpu::sample(0, 0)
            .map(|sample| (sample.total, sample.idle))
            .unwrap_or_default();
        Self {
            cpu: cpu::statics(),
            cpu_sensor: cpu::hwmon(),
            cpu_ticks,
            gpus: named_gpus(&options),
            histories: HashMap::new(),
            options,
        }
    }

    pub fn sample(&mut self) -> Vec<Resource> {
        let mut resources = Vec::new();
        if self.options.cpu {
            resources.extend(self.sample_cpu());
        }
        if (self.options.memory || self.options.swap)
            && let Some(sample) = memory::sample()
        {
            if self.options.memory {
                let sizes = [sample.used, sample.free, sample.total];
                resources.push(self.sized("RAM", sample.usage, sizes));
            }
            if self.options.swap {
                let sizes = [sample.swap_used, sample.swap_free, sample.swap_total];
                resources.push(self.sized("Swap", sample.swap_usage, sizes));
            }
        }
        let samples: Vec<_> = self
            .gpus
            .iter_mut()
            .map(|(name, device)| (name.clone(), device.name().to_string(), device.sample()))
            .collect();
        for (name, model, sample) in samples {
            let details = arranged(gpu_details(&sample), &self.options.rows.gpu);
            resources.push(self.resource(name, model, sample.usage, details));
        }
        resources
    }

    fn sample_cpu(&mut self) -> Option<Resource> {
        let sample = cpu::sample(self.cpu_ticks.0, self.cpu_ticks.1)?;
        self.cpu_ticks = (sample.total, sample.idle);
        let usage = sample.usage.unwrap_or_default();

        let mut details = vec![load(usage)];
        if let Some(frequency) = cpu::frequency() {
            details.push(detail(
                Row::FastestCore,
                format!("{:.2} GHz", frequency.highest),
            ));
            details.push(detail(
                Row::AverageCore,
                format!("{:.2} GHz", frequency.average),
            ));
        }
        details.extend(temperature(
            Row::Temperature,
            self.cpu_sensor.as_deref().and_then(cpu::temperature),
        ));
        let capacity = if self.cpu.max_frequency > 0.0 {
            format!("{:.1} GHz", self.cpu.max_frequency)
        } else {
            self.cpu.model.clone()
        };
        let details = arranged(details, &self.options.rows.cpu);
        Some(self.resource("CPU".into(), capacity, usage, details))
    }

    fn sized(&mut self, name: &str, usage: f64, sizes: [f64; 3]) -> Resource {
        let [used, free, total] = sizes.map(|kilobytes| gigabytes(kilobytes / KB_PER_GB));
        let details = vec![
            detail(Row::Used, used),
            detail(Row::Free, free),
            detail(Row::Total, total.clone()),
        ];
        let details = arranged(details, &self.options.rows.memory);
        self.resource(name.into(), total, usage, details)
    }

    fn resource(
        &mut self,
        name: String,
        capacity: String,
        usage: f64,
        details: Vec<Detail>,
    ) -> Resource {
        let history = self.histories.entry(name.clone()).or_default();
        remember(history, usage, self.options.history_length.max(2) as usize);
        Resource {
            history: history.clone(),
            name,
            capacity,
            details,
        }
    }
}

fn named_gpus(options: &Resources) -> Vec<(String, gpu::Device)> {
    if !options.gpu {
        return Vec::new();
    }
    let devices: Vec<_> = gpu::discover()
        .into_iter()
        .filter(|device| options.integrated_gpu || !device.integrated())
        .collect();
    let kinds: Vec<_> = devices.iter().map(gpu::Device::integrated).collect();
    devices
        .into_iter()
        .enumerate()
        .map(|(position, device)| (gpu_name(&kinds, position), device))
        .collect()
}

fn gpu_name(kinds: &[bool], position: usize) -> String {
    let integrated = kinds[position];
    let name = if integrated { "iGPU" } else { "GPU" };
    let same = |kinds: &[bool]| kinds.iter().filter(|kind| **kind == integrated).count();
    if same(kinds) > 1 {
        format!("{name} {}", same(&kinds[..=position]))
    } else {
        name.into()
    }
}

fn gpu_details(sample: &gpu::Sample) -> Vec<Detail> {
    let mut details = vec![load(sample.usage)];
    if sample.vram_total > 0.0 {
        details.push(detail(
            Row::Vram,
            format!(
                "{:.1} / {}",
                sample.vram_used / BYTES_PER_GB,
                gigabytes(sample.vram_total / BYTES_PER_GB)
            ),
        ));
    }
    details.extend(temperature(Row::Temperature, sample.temperature));
    details.extend(temperature(
        Row::JunctionTemperature,
        sample.temperature_junction,
    ));
    details.extend(temperature(
        Row::MemoryTemperature,
        sample.temperature_memory,
    ));
    if let Some(rpm) = sample.fan_rpm {
        details.push(detail(Row::Fan, format!("{rpm:.0} RPM")));
    } else if let Some(percent) = sample.fan_percent {
        details.push(detail(Row::Fan, format!("{percent:.0}%")));
    }
    if let Some(power) = sample.power {
        let limit = sample
            .power_limit
            .map(|limit| format!(" / {limit:.0} W"))
            .unwrap_or_default();
        details.push(detail(Row::Power, format!("{power:.0} W{limit}")));
    }
    details
}

fn detail(row: Row, value: String) -> Detail {
    Detail {
        row,
        label: row.label(),
        value,
    }
}

fn arranged(mut details: Vec<Detail>, rows: &[Row]) -> Vec<Detail> {
    rows.iter()
        .filter_map(|row| {
            let position = details.iter().position(|detail| detail.row == *row)?;
            Some(details.swap_remove(position))
        })
        .collect()
}

fn load(usage: f64) -> Detail {
    let level = match usage {
        usage if usage > 0.8 => "High",
        usage if usage > 0.4 => "Medium",
        _ => "Low",
    };
    detail(Row::Load, format!("{level} ({:.0}%)", usage * 100.0))
}

fn temperature(row: Row, celsius: Option<f64>) -> Option<Detail> {
    celsius.map(|celsius| detail(row, format!("{celsius:.0} °C")))
}

fn gigabytes(amount: f64) -> String {
    format!("{amount:.1} GB")
}

fn remember(history: &mut VecDeque<f64>, usage: f64, length: usize) {
    history.push_back(usage);
    while history.len() > length {
        history.pop_front();
    }
}
