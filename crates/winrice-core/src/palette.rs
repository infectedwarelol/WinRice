use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::color::Color;
use crate::error::{CoreError, io_error};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Dark, Mode::Light];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Mode::Dark => "Dark",
            Mode::Light => "Light",
        }
    }

    pub fn is_dark(self) -> bool {
        self == Mode::Dark
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for Mode {
    type Err = CoreError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim() {
            "dark" => Ok(Mode::Dark),
            "light" => Ok(Mode::Light),
            other => Err(CoreError::InvalidPalette(format!("unknown mode '{other}'"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeColors {
    pub background: Color,
    pub glass_surface: Color,
    pub glass_highlight: Color,
    pub accent_cyan: Color,
    pub accent_blue: Color,
    pub accent_lavender: Color,
    pub text: Color,
    pub muted_text: Color,
    pub on_accent: Color,
    pub shadow: Color,
    pub sun: Color,
    pub signal_positive: Color,
    pub signal_warning: Color,
    pub signal_negative: Color,
    pub paper: Color,
    pub paper_line: Color,
    pub paper_ink: Color,
    pub lcd: Color,
    pub screen: Color,
    pub console: Color,
    pub console_text: Color,
}

impl ModeColors {
    pub fn named(&self) -> [(&'static str, Color); 21] {
        [
            ("background", self.background),
            ("glass_surface", self.glass_surface),
            ("glass_highlight", self.glass_highlight),
            ("accent_cyan", self.accent_cyan),
            ("accent_blue", self.accent_blue),
            ("accent_lavender", self.accent_lavender),
            ("text", self.text),
            ("muted_text", self.muted_text),
            ("on_accent", self.on_accent),
            ("shadow", self.shadow),
            ("sun", self.sun),
            ("signal_positive", self.signal_positive),
            ("signal_warning", self.signal_warning),
            ("signal_negative", self.signal_negative),
            ("paper", self.paper),
            ("paper_line", self.paper_line),
            ("paper_ink", self.paper_ink),
            ("lcd", self.lcd),
            ("screen", self.screen),
            ("console", self.console),
            ("console_text", self.console_text),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fonts {
    pub ui: String,
    pub cjk: String,
    pub mono: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

impl Location {
    pub fn coordinates(&self) -> Option<(f64, f64)> {
        Some((self.latitude?, self.longitude?))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallpaperOverride {
    pub light: Option<String>,
    pub dark: Option<String>,
}

impl WallpaperOverride {
    pub fn for_mode(&self, mode: Mode) -> Option<&str> {
        match mode {
            Mode::Light => self.light.as_deref(),
            Mode::Dark => self.dark.as_deref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub fonts: Fonts,
    #[serde(default)]
    pub location: Location,
    #[serde(default)]
    pub wallpaper: WallpaperOverride,
    pub dark: ModeColors,
    pub light: ModeColors,
}

impl Palette {
    pub fn parse(contents: &str) -> Result<Self, CoreError> {
        let palette: Palette = toml::from_str(contents)?;
        palette.validate()?;
        Ok(palette)
    }

    pub fn load(path: &Path) -> Result<Self, CoreError> {
        let contents = std::fs::read_to_string(path).map_err(io_error(path))?;
        Self::parse(&contents)
    }

    pub fn colors(&self, mode: Mode) -> &ModeColors {
        match mode {
            Mode::Dark => &self.dark,
            Mode::Light => &self.light,
        }
    }

    fn validate(&self) -> Result<(), CoreError> {
        for (role, family) in [
            ("ui", &self.fonts.ui),
            ("cjk", &self.fonts.cjk),
            ("mono", &self.fonts.mono),
        ] {
            if family.trim().is_empty() {
                return Err(CoreError::InvalidPalette(format!("font '{role}' is empty")));
            }
            if family.contains(['"', '\'', ',', '\n']) {
                return Err(CoreError::InvalidPalette(format!(
                    "font '{role}' contains a quote, comma, or newline"
                )));
            }
        }
        let Location {
            latitude,
            longitude,
        } = self.location;
        if latitude.is_some() != longitude.is_some() {
            return Err(CoreError::InvalidPalette(
                "location needs both latitude and longitude".to_owned(),
            ));
        }
        if latitude.is_some_and(|value| !(-90.0..=90.0).contains(&value)) {
            return Err(CoreError::InvalidPalette(
                "latitude must be within -90 and 90".to_owned(),
            ));
        }
        if longitude.is_some_and(|value| !(-180.0..=180.0).contains(&value)) {
            return Err(CoreError::InvalidPalette(
                "longitude must be within -180 and 180".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) const SAMPLE_PALETTE: &str = include_str!("../../../palette.toml");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shipped_palette() {
        let palette = Palette::parse(SAMPLE_PALETTE).unwrap();
        assert_eq!(palette.dark.background, Color::opaque(0x05, 0x08, 0x0f));
        assert_eq!(palette.light.accent_blue, Color::opaque(0x17, 0x58, 0xc7));
        assert_eq!(
            palette.colors(Mode::Light).text,
            Color::opaque(0x0b, 0x2a, 0x4a)
        );
        assert!((palette.dark.glass_surface.alpha - 0.62).abs() < f32::EPSILON);
    }

    #[test]
    fn rejects_unknown_keys_and_bad_colors() {
        let unknown = SAMPLE_PALETTE.replacen("[dark]", "[dark]\nbreeze_blue = \"#3daee9\"", 1);
        assert!(Palette::parse(&unknown).is_err());
        let broken = SAMPLE_PALETTE.replacen("#05080F", "#05080", 1);
        assert!(Palette::parse(&broken).is_err());
    }

    #[test]
    fn rejects_half_location() {
        let half = SAMPLE_PALETTE.replacen("[location]", "[location]\nlatitude = 48.85", 1);
        assert!(matches!(
            Palette::parse(&half),
            Err(CoreError::InvalidPalette(_))
        ));
    }

    #[test]
    fn parses_modes() {
        assert_eq!("dark".parse::<Mode>().unwrap(), Mode::Dark);
        assert_eq!("light".parse::<Mode>().unwrap(), Mode::Light);
        assert!("auto".parse::<Mode>().is_err());
    }
}
