use anyhow::{Result, bail};
use cyberrice_core::Palette;

use crate::mode;
use crate::packages::{missing_fonts, missing_packages};
use crate::paths::UserPaths;
use crate::system::{capture_output, has_executable, is_running_as_root};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Severity {
    Pass,
    Warning,
    Fatal,
}

struct Check {
    severity: Severity,
    message: String,
}

fn check(is_ok: bool, failure: Severity, ok_message: &str, failure_message: String) -> Check {
    if is_ok {
        return Check {
            severity: Severity::Pass,
            message: ok_message.to_owned(),
        };
    }
    Check {
        severity: failure,
        message: failure_message,
    }
}

pub fn plasma_major_version() -> Option<u32> {
    let output = capture_output("plasmashell", &["--version"])?;
    output
        .split_whitespace()
        .last()?
        .split('.')
        .next()?
        .parse()
        .ok()
}

pub fn run(paths: &UserPaths) -> Result<()> {
    let mut checks = Vec::new();
    checks.push(check(
        !is_running_as_root(),
        Severity::Fatal,
        "running as a regular user",
        "running as root; run cyberrice as your own user".to_owned(),
    ));
    let plasma_version = plasma_major_version();
    checks.push(check(
        plasma_version == Some(6),
        Severity::Fatal,
        "Plasma 6 detected",
        format!("Plasma 6 required, found {plasma_version:?}"),
    ));
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    checks.push(check(
        session == "wayland",
        Severity::Fatal,
        "Wayland session",
        format!("Wayland session required, found '{session}'"),
    ));
    for tool in ["kwriteconfig6", "plasma-apply-colorscheme"] {
        checks.push(check(
            has_executable(tool),
            Severity::Fatal,
            &format!("{tool} found"),
            format!("{tool} not found"),
        ));
    }
    for tool in [
        "plasma-apply-wallpaperimage",
        "plasma-apply-cursortheme",
        "plasma-apply-lookandfeel",
        "systemctl",
        "fastfetch",
        "pacman",
    ] {
        checks.push(check(
            has_executable(tool),
            Severity::Warning,
            &format!("{tool} found"),
            format!("{tool} not found"),
        ));
    }
    checks.push(check(
        paths.assets().is_dir(),
        Severity::Fatal,
        "assets directory found",
        format!(
            "assets missing at {}; set CYBERRICE_ROOT",
            paths.assets().display()
        ),
    ));
    let palette_path = paths.palette();
    match Palette::load(&palette_path) {
        Ok(palette) => {
            checks.push(check(
                true,
                Severity::Pass,
                &format!("palette valid ({})", palette_path.display()),
                String::new(),
            ));
            checks.push(check(
                mode::coordinates(&palette).is_some(),
                Severity::Warning,
                "location resolved for sunrise and sunset",
                "no location: set [location] in palette.toml; auto mode stays dark".to_owned(),
            ));
        }
        Err(error) => checks.push(check(
            false,
            Severity::Fatal,
            "",
            format!("palette invalid: {error}"),
        )),
    }
    let packages = missing_packages();
    checks.push(check(
        packages.is_empty(),
        Severity::Warning,
        "required packages installed",
        format!(
            "missing packages (install fixes this): {}",
            packages.join(" ")
        ),
    ));
    let fonts = missing_fonts();
    checks.push(check(
        fonts.is_empty(),
        Severity::Warning,
        "fonts present",
        format!("missing fonts: {}", fonts.join(", ")),
    ));

    let mut fatal_count = 0;
    for item in &checks {
        let label = match item.severity {
            Severity::Pass => "ok",
            Severity::Warning => "warn",
            Severity::Fatal => {
                fatal_count += 1;
                "FATAL"
            }
        };
        println!("{label:>5}  {}", item.message);
    }
    if fatal_count > 0 {
        bail!("doctor found {fatal_count} fatal issue(s)");
    }
    Ok(())
}
