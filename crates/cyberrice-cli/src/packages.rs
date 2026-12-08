use anyhow::{Result, bail};

use crate::environment::{capture_stdout, has_executable, run_checked};

pub const PACMAN_PACKAGES: [&str; 15] = [
    "plasma-desktop",
    "plasma-workspace",
    "kconfig",
    "kwin",
    "kvantum",
    "konsole",
    "qt6-tools",
    "sddm",
    "papirus-icon-theme",
    "inter-font",
    "ttf-jetbrains-mono",
    "ttf-mplus-nerd",
    "ttf-sharetech-mono-nerd",
    "fastfetch",
    "fish",
];

pub const AUR_PACKAGES: [&str; 1] = ["kwin-effect-rounded-corners-git"];

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MissingPackages {
    pub pacman: Vec<String>,
    pub aur: Vec<String>,
}

impl MissingPackages {
    pub fn is_empty(&self) -> bool {
        self.pacman.is_empty() && self.aur.is_empty()
    }

    pub fn all(&self) -> impl Iterator<Item = &String> {
        self.pacman.iter().chain(&self.aur)
    }
}

fn find_unsatisfied(packages: &[&str]) -> Vec<String> {
    let Some(stdout) = capture_stdout(
        "pacman",
        std::iter::once("-T").chain(packages.iter().copied()),
    ) else {
        return packages
            .iter()
            .map(|package| (*package).to_owned())
            .collect();
    };
    stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn find_missing_packages() -> MissingPackages {
    MissingPackages {
        pacman: find_unsatisfied(&PACMAN_PACKAGES),
        aur: find_unsatisfied(&AUR_PACKAGES),
    }
}

pub fn describe_install_commands(missing: &MissingPackages) -> Vec<String> {
    let mut commands = Vec::new();
    if !missing.pacman.is_empty() {
        commands.push(format!(
            "sudo pacman -S --needed {}",
            missing.pacman.join(" ")
        ));
    }
    if !missing.aur.is_empty() {
        commands.push(format!("yay -S --needed {}", missing.aur.join(" ")));
    }
    commands
}

pub fn install_missing_packages(missing: &MissingPackages) -> Result<()> {
    if !missing.pacman.is_empty() {
        let mut arguments = vec!["pacman", "-S", "--needed"];
        arguments.extend(missing.pacman.iter().map(String::as_str));
        run_checked("sudo", arguments)?;
    }
    if missing.aur.is_empty() {
        return Ok(());
    }
    if !has_executable("yay") {
        bail!(
            "yay is required for AUR packages: {}",
            missing.aur.join(" ")
        );
    }
    let mut arguments = vec!["-S", "--needed"];
    arguments.extend(missing.aur.iter().map(String::as_str));
    run_checked("yay", arguments)
}
