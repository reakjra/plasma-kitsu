use crate::sysfs;
use std::ffi::CStr;
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::MetadataExt;
use std::ptr;

const INTERPRETERS: &[&str] = &[
    "python", "python2", "python3", "node", "bash", "sh", "perl", "ruby", "java", "exe", "php",
    "lua", "luajit", "dotnet", "mono", "swift", "nim", "wine",
];

pub struct Raw {
    pub pid: i32,
    pub comm: String,
    pub cpu_ticks: u64,
    pub rss_kb: f64,
    pub uid: u32,
    pub started: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Terminate,
    Kill,
}

struct Stat {
    comm: String,
    state: char,
    cpu_ticks: u64,
    started: u64,
    rss_pages: f64,
}

fn page_size_kb() -> f64 {
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if size > 0 { size as f64 / 1024.0 } else { 4.0 }
}

fn parse_stat(text: &str) -> Option<Stat> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    let comm = text.get(open + 1..close)?.to_owned();

    let fields: Vec<&str> = text.get(close + 1..)?.split_whitespace().collect();
    if fields.len() < 22 {
        return None;
    }

    Some(Stat {
        comm,
        state: fields[0].chars().next()?,
        cpu_ticks: fields[11].parse::<u64>().ok()? + fields[12].parse::<u64>().ok()?,
        started: fields[19].parse().ok()?,
        rss_pages: fields[21].parse().ok()?,
    })
}

pub fn total_cpu_ticks() -> u64 {
    sysfs::read_text("/proc/stat")
        .and_then(|stat| {
            Some(
                stat.lines()
                    .next()?
                    .split_whitespace()
                    .skip(1)
                    .filter_map(|field| field.parse::<u64>().ok())
                    .sum(),
            )
        })
        .unwrap_or_default()
}

pub fn scan() -> Vec<Raw> {
    let page_kb = page_size_kb();

    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let pid = name.to_str()?.parse().ok()?;
            let stat = parse_stat(&sysfs::read_text(entry.path().join("stat"))?)?;

            Some(Raw {
                pid,
                comm: stat.comm,
                cpu_ticks: stat.cpu_ticks,
                rss_kb: stat.rss_pages * page_kb,
                uid: entry.metadata().ok()?.uid(),
                started: stat.started,
            })
        })
        .collect()
}

pub fn command_line(pid: i32, comm: &str) -> String {
    fs::read(format!("/proc/{pid}/cmdline"))
        .ok()
        .map(|raw| String::from_utf8_lossy(&raw).replace('\0', " "))
        .map(|command| command.trim().to_owned())
        .filter(|command| !command.is_empty())
        .unwrap_or_else(|| format!("[{comm}]"))
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn display_name(command: &str) -> String {
    if command.starts_with('[') && command.ends_with(']') {
        return command.to_owned();
    }

    let mut parts = command.split_whitespace();
    let Some(base) = parts.next().map(basename) else {
        return command.to_owned();
    };
    if !INTERPRETERS.contains(&base) {
        return base.to_owned();
    }

    parts.find(|part| !part.starts_with('-')).map_or_else(
        || base.to_owned(),
        |argument| format!("{base}: {}", basename(argument)),
    )
}

pub fn user_name(uid: u32) -> String {
    let passwd = unsafe { libc::getpwuid(uid) };
    if passwd.is_null() {
        return uid.to_string();
    }

    unsafe { CStr::from_ptr((*passwd).pw_name) }
        .to_string_lossy()
        .into_owned()
}

pub fn format_memory(kb: f64) -> String {
    if kb < 1024.0 {
        return format!("{kb:.0}KB");
    }

    let mb = kb / 1024.0;
    if mb < 1024.0 {
        let digits = usize::from(mb < 100.0);
        return format!("{mb:.digits$}MB");
    }

    let gb = mb / 1024.0;
    let digits = if gb >= 10.0 { 1 } else { 2 };
    format!("{gb:.digits$}GB")
}

pub fn is_running(pid: i32, started: u64) -> bool {
    sysfs::read_text(format!("/proc/{pid}/stat"))
        .and_then(|stat| parse_stat(&stat))
        .is_some_and(|stat| stat.started == started && !matches!(stat.state, 'Z' | 'X'))
}

pub fn send(pid: i32, started: u64, signal: Signal) -> io::Result<()> {
    let handle = checked(unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) })?;
    let handle = unsafe { OwnedFd::from_raw_fd(handle as RawFd) };
    if !is_running(pid, started) {
        return Err(io::Error::from_raw_os_error(libc::ESRCH));
    }
    let signal = match signal {
        Signal::Terminate => libc::SIGTERM,
        Signal::Kill => libc::SIGKILL,
    };
    checked(unsafe {
        libc::syscall(
            libc::SYS_pidfd_send_signal,
            handle.as_raw_fd(),
            signal,
            ptr::null::<libc::siginfo_t>(),
            0,
        )
    })?;
    Ok(())
}

fn checked(result: libc::c_long) -> io::Result<libc::c_long> {
    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result)
    }
}
