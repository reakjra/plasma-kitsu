use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::mem;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use kitsu_sysinfo::memory;
use kitsu_sysinfo::process::{self, Raw, Signal};

const GRACE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortKey {
    #[default]
    Cpu,
    Memory,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    None,
    Sent(Instant),
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Running,
    Ending,
    Stubborn,
    Gone,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Ending => "ending",
            Self::Stubborn => "stubborn",
            Self::Gone => "gone",
        }
    }
}

pub struct Snapshot {
    processes: Vec<Raw>,
    cpu_ticks: u64,
}

impl Snapshot {
    pub fn take() -> Self {
        Self {
            cpu_ticks: process::total_cpu_ticks(),
            processes: process::scan(),
        }
    }
}

#[derive(Debug)]
pub struct Process {
    pub pid: i32,
    pub name: String,
    pub command: String,
    pub user: String,
    pub cpu_percent: f64,
    pub memory_percent: f64,
    memory_kb: f64,
    cpu_ticks: u64,
    started: u64,
    uid: u32,
    request: Request,
}

impl Process {
    fn new(raw: &Raw) -> Self {
        let command = process::command_line(raw.pid, &raw.comm);
        Self {
            pid: raw.pid,
            name: process::display_name(&command),
            command,
            user: process::user_name(raw.uid),
            cpu_percent: 0.0,
            memory_percent: 0.0,
            memory_kb: 0.0,
            cpu_ticks: raw.cpu_ticks,
            started: raw.started,
            uid: raw.uid,
            request: Request::None,
        }
    }

    fn update(&mut self, raw: &Raw, elapsed_ticks: u64, total_memory_kb: f64) {
        let used = raw.cpu_ticks.saturating_sub(self.cpu_ticks);
        self.cpu_percent = (percent(used as f64, elapsed_ticks as f64)).min(100.0);
        self.cpu_ticks = raw.cpu_ticks;
        self.memory_kb = raw.rss_kb;
        self.memory_percent = percent(raw.rss_kb, total_memory_kb);
        if self.uid != raw.uid {
            self.uid = raw.uid;
            self.user = process::user_name(raw.uid);
        }
    }

    pub fn memory(&self) -> String {
        process::format_memory(self.memory_kb)
    }

    pub fn status(&self) -> Status {
        match self.request {
            Request::None => Status::Running,
            Request::Sent(since) if since.elapsed() < GRACE => Status::Ending,
            Request::Sent(_) => Status::Stubborn,
            Request::Finished => Status::Gone,
        }
    }

    fn matches(&self, filter: &str) -> bool {
        filter.is_empty()
            || self.name.to_lowercase().contains(filter)
            || self.command.to_lowercase().contains(filter)
            || self.pid.to_string().contains(filter)
    }
}

#[derive(Default)]
pub struct ProcessTable {
    processes: HashMap<i32, Process>,
    cpu_ticks: Option<u64>,
    ready: bool,
    filter: String,
    sort_key: SortKey,
    descending: bool,
}

impl ProcessTable {
    pub fn apply(&mut self, snapshot: &Snapshot) {
        let elapsed = self
            .cpu_ticks
            .map(|ticks| snapshot.cpu_ticks.saturating_sub(ticks));
        self.ready |= elapsed.is_some();
        self.cpu_ticks = Some(snapshot.cpu_ticks);
        let total_memory = memory::sample().map_or(0.0, |sample| sample.total);

        let mut previous = mem::take(&mut self.processes);
        for raw in &snapshot.processes {
            let mut found = match previous.entry(raw.pid) {
                Entry::Occupied(known) if known.get().started == raw.started => known.remove(),
                _ => Process::new(raw),
            };
            found.update(raw, elapsed.unwrap_or_default(), total_memory);
            self.processes.insert(raw.pid, found);
        }
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn len(&self) -> usize {
        self.processes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
    }

    pub fn get(&self, pid: i32) -> Option<&Process> {
        self.processes.get(&pid)
    }

    pub fn set_filter(&mut self, filter: &str) {
        self.filter = filter.trim().to_lowercase();
    }

    pub fn set_sort(&mut self, key: SortKey, descending: bool) {
        self.sort_key = key;
        self.descending = descending;
    }

    pub fn visible(&self) -> Vec<i32> {
        if !self.ready {
            return Vec::new();
        }
        let mut found: Vec<_> = self
            .processes
            .values()
            .filter(|process| process.matches(&self.filter))
            .collect();
        found.sort_by(|a, b| {
            let order = self.compare(a, b);
            let order = if self.descending {
                order.reverse()
            } else {
                order
            };
            order.then(a.pid.cmp(&b.pid))
        });
        found.into_iter().map(|process| process.pid).collect()
    }

    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        match self.sort_key {
            SortKey::Cpu => a.cpu_percent.total_cmp(&b.cpu_percent),
            SortKey::Memory => a.memory_kb.total_cmp(&b.memory_kb),
            SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    }

    pub fn end(&mut self, pid: i32, signal: Signal) -> Result<()> {
        let process = self
            .processes
            .get_mut(&pid)
            .context("that process is already gone")?;
        process::send(process.pid, process.started, signal)
            .with_context(|| format!("cannot end {}", process.name))?;
        process.request = Request::Sent(Instant::now());
        Ok(())
    }

    pub fn ending(&self) -> bool {
        self.processes
            .values()
            .any(|process| matches!(process.request, Request::Sent(_)))
    }

    pub fn watch(&mut self) {
        for process in self.processes.values_mut() {
            if matches!(process.request, Request::Sent(_))
                && !process::is_running(process.pid, process.started)
            {
                process.request = Request::Finished;
            }
        }
    }
}

fn percent(part: f64, whole: f64) -> f64 {
    if whole > 0.0 {
        part / whole * 100.0
    } else {
        0.0
    }
}
