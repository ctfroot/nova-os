//! Sistem bilgileri yalnızca /proc ve standart dosyalardan okunur.

use std::fmt;
use std::fs;
use std::path::Path;

use crate::osrelease;

pub struct SystemInfo {
    pub os: String,
    pub base: String,
    pub kernel: String,
    pub arch: &'static str,
    pub host: String,
    pub uptime: String,
    pub memory: String,
    pub packages: String,
}

fn read(root: &Path, path: &str) -> Option<String> {
    fs::read_to_string(root.join(path)).ok()
}

fn pretty_name(root: &Path, path: &str) -> Option<String> {
    osrelease::value(&read(root, path)?, "PRETTY_NAME")
}

fn format_uptime(proc_uptime: &str) -> Option<String> {
    let secs = proc_uptime.split_whitespace().next()?.parse::<f64>().ok()? as u64;
    let (days, hours, mins) = (secs / 86400, secs % 86400 / 3600, secs % 3600 / 60);
    Some(format!("{days} gün {hours} sa {mins} dk"))
}

fn format_memory(meminfo: &str) -> Option<String> {
    let kib = |key: &str| {
        meminfo.lines().find_map(|line| {
            let rest = line.strip_prefix(key)?.strip_prefix(':')?;
            rest.split_whitespace().next()?.parse::<u64>().ok()
        })
    };
    let total = kib("MemTotal")?;
    let used = total.saturating_sub(kib("MemAvailable")?);
    Some(format!("{} / {} MiB", used / 1024, total / 1024))
}

fn count_packages(root: &Path) -> Option<String> {
    let entries = fs::read_dir(root.join("var/lib/pacman/local")).ok()?;
    let count = entries.flatten().filter(|e| e.path().is_dir()).count();
    Some(count.to_string())
}

impl SystemInfo {
    pub fn read(root: &Path) -> Self {
        let unknown = || "bilinmiyor".to_string();
        let trimmed = |path| read(root, path).map(|s| s.trim().to_string());
        Self {
            os: pretty_name(root, "etc/os-release").unwrap_or_else(unknown),
            base: pretty_name(root, "usr/lib/os-release").unwrap_or_else(unknown),
            kernel: trimmed("proc/sys/kernel/osrelease").unwrap_or_else(unknown),
            arch: std::env::consts::ARCH,
            host: trimmed("proc/sys/kernel/hostname").unwrap_or_else(unknown),
            uptime: read(root, "proc/uptime")
                .and_then(|s| format_uptime(&s))
                .unwrap_or_else(unknown),
            memory: read(root, "proc/meminfo")
                .and_then(|s| format_memory(&s))
                .unwrap_or_else(unknown),
            packages: count_packages(root).unwrap_or_else(unknown),
        }
    }
}

impl fmt::Display for SystemInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Sistem   : {}", self.os)?;
        writeln!(f, "Temel    : {}", self.base)?;
        writeln!(f, "Kernel   : {} ({})", self.kernel, self.arch)?;
        writeln!(f, "Makine   : {}", self.host)?;
        writeln!(f, "Çalışma  : {}", self.uptime)?;
        writeln!(f, "Bellek   : {}", self.memory)?;
        writeln!(f, "Paketler : {}", self.packages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_values() {
        assert_eq!(
            format_uptime("90061.5 1.0").as_deref(),
            Some("1 gün 1 sa 1 dk")
        );
        let mem = "MemTotal: 2048 kB\nMemAvailable: 1024 kB\n";
        assert_eq!(format_memory(mem).as_deref(), Some("1 / 2 MiB"));
        assert_eq!(format_memory(""), None);
    }
}
