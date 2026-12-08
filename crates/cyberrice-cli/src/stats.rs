use std::path::Path;

use anyhow::Result;
use cyberrice_core::Palette;
use cyberrice_theme_gen::solar::SunDay;
use serde::Serialize;

use crate::mode::{ModeSetting, resolve_mode, sun_today, unix_now};
use crate::system::capture_output;

const GIBIBYTE: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Serialize)]
pub struct SystemStats {
    pub os: String,
    pub kernel: String,
    pub uptime_seconds: u64,
    pub uptime: String,
    pub memory: String,
    pub memory_percent: u32,
    pub disk: String,
    pub disk_percent: u32,
    pub battery_percent: Option<u32>,
    pub battery_status: Option<String>,
    pub sunrise_ms: Option<i64>,
    pub sunset_ms: Option<i64>,
    pub mode: String,
}

fn read_trimmed(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|contents| contents.trim().to_owned())
}

fn operating_system() -> String {
    let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let value_of = |key: &str| {
        release.lines().find_map(|line| {
            line.strip_prefix(key)
                .and_then(|rest| rest.strip_prefix('='))
                .map(|value| value.trim_matches('"').to_owned())
        })
    };
    value_of("NAME")
        .or_else(|| value_of("PRETTY_NAME"))
        .unwrap_or_else(|| "Linux".to_owned())
}

pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn percent(used: f64, total: f64) -> u32 {
    if total <= 0.0 {
        return 0;
    }
    ((used / total) * 100.0).round().clamp(0.0, 100.0) as u32
}

pub fn parse_meminfo(contents: &str) -> Option<(f64, f64)> {
    let kibibytes = |key: &str| {
        contents.lines().find_map(|line| {
            let rest = line.strip_prefix(key)?.strip_prefix(':')?;
            rest.split_whitespace().next()?.parse::<f64>().ok()
        })
    };
    let total = kibibytes("MemTotal")? * 1024.0;
    let available = kibibytes("MemAvailable")? * 1024.0;
    Some((total - available, total))
}

pub fn parse_df(output: &str) -> Option<(f64, f64)> {
    let mut fields = output.lines().nth(1)?.split_whitespace();
    let total: f64 = fields.next()?.parse().ok()?;
    let used: f64 = fields.next()?.parse().ok()?;
    Some((used, total))
}

fn battery() -> (Option<u32>, Option<String>) {
    let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") else {
        return (None, None);
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if read_trimmed(&path.join("type")).as_deref() != Some("Battery") {
            continue;
        }
        let capacity = read_trimmed(&path.join("capacity")).and_then(|value| value.parse().ok());
        return (capacity, read_trimmed(&path.join("status")));
    }
    (None, None)
}

pub fn collect(palette: &Palette, setting: ModeSetting) -> SystemStats {
    let uptime_seconds = read_trimmed(Path::new("/proc/uptime"))
        .and_then(|contents| contents.split_whitespace().next()?.parse::<f64>().ok())
        .map_or(0, |seconds| seconds as u64);
    let (memory_used, memory_total) = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|contents| parse_meminfo(&contents))
        .unwrap_or((0.0, 0.0));
    let (disk_used, disk_total) = capture_output("df", &["-B1", "--output=size,used", "/"])
        .and_then(|output| parse_df(&output))
        .unwrap_or((0.0, 0.0));
    let (battery_percent, battery_status) = battery();
    let now = unix_now();
    let (sunrise_ms, sunset_ms) = match sun_today(palette, now) {
        Some(SunDay::Normal { sunrise, sunset }) => (Some(sunrise * 1000), Some(sunset * 1000)),
        _ => (None, None),
    };
    SystemStats {
        os: operating_system(),
        kernel: read_trimmed(Path::new("/proc/sys/kernel/osrelease")).unwrap_or_default(),
        uptime_seconds,
        uptime: format_uptime(uptime_seconds),
        memory: format!(
            "{:.1} / {:.1} GiB",
            memory_used / GIBIBYTE,
            memory_total / GIBIBYTE
        ),
        memory_percent: percent(memory_used, memory_total),
        disk: format!(
            "{:.0} / {:.0} GiB",
            disk_used / GIBIBYTE,
            disk_total / GIBIBYTE
        ),
        disk_percent: percent(disk_used, disk_total),
        battery_percent,
        battery_status,
        sunrise_ms,
        sunset_ms,
        mode: resolve_mode(setting, palette, now).name().to_owned(),
    }
}

pub fn print(palette: &Palette, setting: ModeSetting) -> Result<()> {
    println!("{}", serde_json::to_string(&collect(palette, setting))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_uptime_like_the_console() {
        assert_eq!(
            format_uptime(5 * 86_400 + 3 * 3_600 + 13 * 60 + 9),
            "5d 3h 13m"
        );
        assert_eq!(format_uptime(3_660), "1h 1m");
        assert_eq!(format_uptime(59), "0m");
    }

    #[test]
    fn parses_proc_and_df_output() {
        let meminfo = "MemTotal:       16000000 kB\nMemFree:  1 kB\nMemAvailable:   10000000 kB\n";
        let (used, total) = parse_meminfo(meminfo).unwrap();
        assert_eq!(total, 16_000_000.0 * 1024.0);
        assert_eq!(used, 6_000_000.0 * 1024.0);
        assert!(parse_meminfo("MemTotal: 1 kB\n").is_none());
        let df = "     1B-blocks         Used\n500000000000 20000000000\n";
        assert_eq!(parse_df(df), Some((20_000_000_000.0, 500_000_000_000.0)));
        assert!(parse_df("header only\n").is_none());
    }
}
