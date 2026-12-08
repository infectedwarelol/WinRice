use std::fmt;

use crate::environment::{
    UserPaths, capture_stdout, has_executable, is_directory_writable, is_running_as_root,
};
use crate::packages::find_missing_packages;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Pass,
    Warning,
    Fatal,
}

impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Severity::Pass => "ok  ",
            Severity::Warning => "warn",
            Severity::Fatal => "FAIL",
        })
    }
}

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub severity: Severity,
    pub label: String,
}

impl CheckResult {
    fn new(severity: Severity, label: impl Into<String>) -> Self {
        CheckResult {
            severity,
            label: label.into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DoctorReport {
    pub checks: Vec<CheckResult>,
}

impl DoctorReport {
    pub fn has_fatal(&self) -> bool {
        self.checks
            .iter()
            .any(|check| check.severity == Severity::Fatal)
    }

    pub fn print(&self) {
        for check in &self.checks {
            println!("[{}] {}", check.severity, check.label);
        }
    }
}

fn parse_plasma_major_version(version_output: &str) -> Option<u32> {
    version_output
        .split_whitespace()
        .find_map(|word| word.split('.').next()?.parse::<u32>().ok())
}

fn check_plasma_version() -> CheckResult {
    let Some(output) = capture_stdout("plasmashell", ["--version"]) else {
        return CheckResult::new(
            Severity::Fatal,
            "plasmashell not found, KDE Plasma 6 is not installed",
        );
    };
    match parse_plasma_major_version(&output) {
        Some(6) => CheckResult::new(
            Severity::Pass,
            format!("KDE Plasma 6 detected ({})", output.trim()),
        ),
        Some(major) => CheckResult::new(
            Severity::Fatal,
            format!("KDE Plasma {major} detected, Plasma 6 required"),
        ),
        None => CheckResult::new(Severity::Fatal, "cannot read plasmashell version"),
    }
}

fn check_wayland_session() -> CheckResult {
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    if session_type != "wayland" {
        let shown = if session_type.is_empty() {
            "unknown"
        } else {
            session_type.as_str()
        };
        return CheckResult::new(
            Severity::Fatal,
            format!("session type is {shown}, Wayland required"),
        );
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.split(':').any(|name| name == "KDE") {
        return CheckResult::new(Severity::Pass, "Plasma Wayland session active");
    }
    let shown = if desktop.is_empty() {
        "unknown"
    } else {
        desktop.as_str()
    };
    CheckResult::new(
        Severity::Fatal,
        format!(
            "Wayland session is {shown}, log in to Plasma (Wayland) first so files land in the Plasma config"
        ),
    )
}

fn check_tool(name: &str, severity_when_missing: Severity) -> CheckResult {
    if has_executable(name) {
        return CheckResult::new(Severity::Pass, format!("{name} found"));
    }
    CheckResult::new(severity_when_missing, format!("{name} missing"))
}

pub fn run_doctor(paths: &UserPaths) -> DoctorReport {
    let mut checks = Vec::new();
    if is_running_as_root() {
        checks.push(CheckResult::new(Severity::Fatal, "running as root"));
    }
    checks.push(check_plasma_version());
    checks.push(check_wayland_session());
    checks.push(check_tool("kwriteconfig6", Severity::Fatal));
    checks.push(check_tool("plasma-apply-colorscheme", Severity::Fatal));
    checks.push(check_tool("plasma-apply-wallpaperimage", Severity::Warning));
    checks.push(check_tool("plasma-apply-lookandfeel", Severity::Warning));
    checks.push(check_tool("qdbus6", Severity::Warning));
    checks.push(check_tool("pacman", Severity::Fatal));
    checks.push(check_tool("yay", Severity::Warning));

    let missing = find_missing_packages();
    if missing.is_empty() {
        checks.push(CheckResult::new(
            Severity::Pass,
            "all required packages installed",
        ));
    } else {
        let names: Vec<&str> = missing.all().map(String::as_str).collect();
        checks.push(CheckResult::new(
            Severity::Warning,
            format!("missing packages (install fixes this): {}", names.join(" ")),
        ));
    }

    for directory in [&paths.config, &paths.data, &paths.state.state_root] {
        if is_directory_writable(directory) {
            checks.push(CheckResult::new(
                Severity::Pass,
                format!("{} writable", directory.display()),
            ));
        } else {
            checks.push(CheckResult::new(
                Severity::Fatal,
                format!("{} not writable", directory.display()),
            ));
        }
    }
    DoctorReport { checks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plasmashell_version() {
        assert_eq!(parse_plasma_major_version("plasmashell 6.2.4\n"), Some(6));
        assert_eq!(parse_plasma_major_version("plasmashell 5.27.11"), Some(5));
        assert_eq!(parse_plasma_major_version("garbage"), None);
    }
}
