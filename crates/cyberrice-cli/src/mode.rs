use std::fmt;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};
use clap::ValueEnum;
use cyberrice_core::{Mode, Palette};
use cyberrice_theme_gen::solar::{self, SunDay};

use crate::paths::UserPaths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ModeSetting {
    Light,
    Dark,
    Auto,
}

impl ModeSetting {
    pub fn name(self) -> &'static str {
        match self {
            ModeSetting::Light => "light",
            ModeSetting::Dark => "dark",
            ModeSetting::Auto => "auto",
        }
    }
}

impl fmt::Display for ModeSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for ModeSetting {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self> {
        match input.trim() {
            "light" => Ok(ModeSetting::Light),
            "dark" => Ok(ModeSetting::Dark),
            "auto" => Ok(ModeSetting::Auto),
            other => bail!("unknown mode setting '{other}'"),
        }
    }
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

pub fn read_setting(paths: &UserPaths) -> Result<ModeSetting> {
    match std::fs::read_to_string(paths.mode_file()) {
        Ok(contents) => contents.parse(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(ModeSetting::Light),
        Err(error) => Err(error.into()),
    }
}

pub fn coordinates(palette: &Palette) -> Option<(f64, f64)> {
    palette
        .location
        .coordinates()
        .or_else(solar::system_coordinates)
}

pub fn sun_today(palette: &Palette, unix_seconds: i64) -> Option<SunDay> {
    let (latitude, longitude) = coordinates(palette)?;
    Some(solar::sun_day(latitude, longitude, unix_seconds))
}

pub fn resolve_mode(setting: ModeSetting, palette: &Palette, unix_seconds: i64) -> Mode {
    match setting {
        ModeSetting::Light => Mode::Light,
        ModeSetting::Dark => Mode::Dark,
        ModeSetting::Auto => match sun_today(palette, unix_seconds) {
            Some(sun) if sun.is_daylight(unix_seconds) => Mode::Light,
            Some(_) => Mode::Dark,
            None => {
                tracing::warn!("no location in palette.toml or system timezone, using dark mode");
                Mode::Dark
            }
        },
    }
}
