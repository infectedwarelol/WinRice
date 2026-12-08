use anyhow::{Context, Result};

use crate::system::{capture_output, has_executable, run_interactive};

pub const REQUIRED_PACKAGES: [&str; 11] = [
    "plasma-workspace",
    "plasma5support",
    "kdeplasma-addons",
    "kvantum",
    "konsole",
    "ghostty",
    "fastfetch",
    "qt6-svg",
    "noto-fonts-cjk",
    "inter-font",
    "ttf-jetbrains-mono",
];

pub const REQUIRED_FONTS: [&str; 3] = ["Inter", "Noto Sans CJK SC", "JetBrains Mono"];

pub fn is_package_installed(package: &str) -> bool {
    capture_output("pacman", &["-Q", package]).is_some()
}

pub fn missing_packages() -> Vec<&'static str> {
    if !has_executable("pacman") {
        return Vec::new();
    }
    REQUIRED_PACKAGES
        .into_iter()
        .filter(|package| !is_package_installed(package))
        .collect()
}

pub fn missing_fonts() -> Vec<&'static str> {
    let Some(families) = capture_output("fc-list", &[":", "family"]) else {
        return REQUIRED_FONTS.to_vec();
    };
    REQUIRED_FONTS
        .into_iter()
        .filter(|font| {
            !families
                .lines()
                .any(|line| line.split(',').any(|family| family.trim() == *font))
        })
        .collect()
}

pub fn install_missing(is_dry_run: bool) -> Result<()> {
    let missing = missing_packages();
    if missing.is_empty() {
        println!("packages: all present");
        return Ok(());
    }
    println!("packages: missing {}", missing.join(" "));
    if is_dry_run {
        println!(
            "dry-run: would run sudo pacman -S --needed {}",
            missing.join(" ")
        );
        return Ok(());
    }
    let mut arguments = vec!["pacman", "-S", "--needed"];
    arguments.extend(missing.iter().copied());
    run_interactive("sudo", &arguments).context("package installation failed")
}
