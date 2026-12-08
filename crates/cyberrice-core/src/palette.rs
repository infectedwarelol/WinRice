use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const WCAG_AA_NORMAL_TEXT: f64 = 4.5;

const REQUIRED_COLORS: &[&str] = &[
    "background",
    "surface",
    "surface_alt",
    "glass",
    "glass_edge",
    "sky_top",
    "sky_bottom",
    "water",
    "accent",
    "accent_bright",
    "accent_deep",
    "aero_green",
    "lime",
    "text",
    "text_muted",
    "text_on_accent",
    "visited",
    "positive",
    "neutral",
    "negative",
    "shadow",
    "ink",
    "ice",
    "pink",
    "browser_accent",
    "browser_surface",
    "browser_sidebar",
    "browser_tab_active",
    "browser_text",
    "terminal_background",
    "terminal_background_alt",
    "terminal_text",
    "terminal_muted",
    "terminal_cursor",
    "terminal_cyan",
    "terminal_magenta",
    "terminal_green",
    "terminal_yellow",
    "terminal_red",
    "bar_background",
    "bar_pill",
    "bar_pill_edge",
    "bar_text",
    "titlebar_active",
    "titlebar_inactive",
    "titlebar_text",
    "window_border",
];

const READABLE_PAIRS: &[(&str, &str)] = &[
    ("text", "background"),
    ("text", "surface"),
    ("text", "surface_alt"),
    ("text_muted", "surface"),
    ("text_on_accent", "accent"),
    ("positive", "surface"),
    ("neutral", "surface"),
    ("negative", "surface"),
    ("visited", "surface"),
    ("terminal_text", "terminal_background"),
    ("terminal_muted", "terminal_background"),
    ("titlebar_text", "titlebar_active"),
    ("text_on_accent", "browser_tab_active"),
    ("browser_text", "browser_sidebar"),
    ("browser_text", "browser_surface"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Color {
    pub fn to_hex(self) -> String {
        if self.alpha == u8::MAX {
            return format!("#{:02X}{:02X}{:02X}", self.red, self.green, self.blue);
        }
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            self.red, self.green, self.blue, self.alpha
        )
    }

    pub fn to_rgb_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }

    pub fn to_argb_hex(self) -> String {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            self.alpha, self.red, self.green, self.blue
        )
    }

    pub fn to_rgb_triplet(self) -> String {
        format!("{},{},{}", self.red, self.green, self.blue)
    }

    pub fn alpha_fraction(self) -> f64 {
        f64::from(self.alpha) / f64::from(u8::MAX)
    }

    pub fn to_css_rgba(self) -> String {
        format!(
            "rgba({}, {}, {}, {:.3})",
            self.red,
            self.green,
            self.blue,
            self.alpha_fraction()
        )
    }

    pub fn mix(self, other: Color, weight_of_other: f64) -> Color {
        let weight = weight_of_other.clamp(0.0, 1.0);
        let blend = |from: u8, to: u8| -> u8 {
            let value = f64::from(from) * (1.0 - weight) + f64::from(to) * weight;
            value.round().clamp(0.0, 255.0) as u8
        };
        Color {
            red: blend(self.red, other.red),
            green: blend(self.green, other.green),
            blue: blend(self.blue, other.blue),
            alpha: blend(self.alpha, other.alpha),
        }
    }

    pub fn relative_luminance(self) -> f64 {
        let linearize = |channel: u8| -> f64 {
            let normalized = f64::from(channel) / 255.0;
            if normalized <= 0.039_28 {
                return normalized / 12.92;
            }
            ((normalized + 0.055) / 1.055).powf(2.4)
        };
        0.2126 * linearize(self.red)
            + 0.7152 * linearize(self.green)
            + 0.0722 * linearize(self.blue)
    }

    pub fn contrast_ratio(self, other: Color) -> f64 {
        let first = self.relative_luminance();
        let second = other.relative_luminance();
        let (lighter, darker) = if first >= second {
            (first, second)
        } else {
            (second, first)
        };
        (lighter + 0.05) / (darker + 0.05)
    }
}

impl FromStr for Color {
    type Err = CoreError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let invalid = || CoreError::InvalidColor(raw.to_owned());
        let digits = raw.trim().strip_prefix('#').ok_or_else(invalid)?;
        if !digits
            .chars()
            .all(|character| character.is_ascii_hexdigit())
        {
            return Err(invalid());
        }
        let channel = |index: usize| -> Result<u8, CoreError> {
            u8::from_str_radix(&digits[index..index + 2], 16).map_err(|_| invalid())
        };
        match digits.len() {
            6 => Ok(Color {
                red: channel(0)?,
                green: channel(2)?,
                blue: channel(4)?,
                alpha: u8::MAX,
            }),
            8 => Ok(Color {
                red: channel(0)?,
                green: channel(2)?,
                blue: channel(4)?,
                alpha: channel(6)?,
            }),
            _ => Err(invalid()),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_hex())
    }
}

impl Serialize for Color {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaletteMeta {
    pub name: String,
    pub id: String,
    pub is_dark_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FontSettings {
    pub ui: String,
    pub mono: String,
    pub size: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeSettings {
    pub icon_theme: String,
    pub cursor_theme: String,
    pub cursor_size: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShapeSettings {
    pub radius: u16,
    pub pill_radius: u16,
    pub window_radius: u16,
    pub bar_height: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Palette {
    pub meta: PaletteMeta,
    pub colors: BTreeMap<String, Color>,
    pub fonts: FontSettings,
    pub theme: ThemeSettings,
    pub shape: ShapeSettings,
}

impl Palette {
    pub fn parse(source: &str) -> Result<Self, CoreError> {
        let palette: Palette = toml::from_str(source)?;
        palette.validate()?;
        Ok(palette)
    }

    pub fn load(path: &Path) -> Result<Self, CoreError> {
        let source = std::fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&source)
    }

    pub fn color(&self, name: &str) -> Result<Color, CoreError> {
        self.colors
            .get(name)
            .copied()
            .ok_or_else(|| CoreError::MissingColor(name.to_owned()))
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        if self.meta.id.is_empty()
            || !self
                .meta
                .id
                .chars()
                .all(|character| character.is_ascii_lowercase() || character == '-')
        {
            return Err(CoreError::InvalidPalette(format!(
                "meta.id '{}' must be lowercase ascii letters or dashes",
                self.meta.id
            )));
        }
        if self.fonts.size == 0 {
            return Err(CoreError::InvalidPalette(
                "fonts.size must be positive".to_owned(),
            ));
        }
        for name in REQUIRED_COLORS.iter().copied() {
            self.color(name)?;
        }
        for (foreground, background) in READABLE_PAIRS.iter().copied() {
            let ratio = self
                .color(foreground)?
                .contrast_ratio(self.color(background)?);
            if ratio < WCAG_AA_NORMAL_TEXT {
                return Err(CoreError::InsufficientContrast {
                    foreground: foreground.to_owned(),
                    background: background.to_owned(),
                    ratio,
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED_PALETTE: &str = include_str!("../../../palette.toml");

    #[test]
    fn parses_rgb_and_rgba_hex() {
        let opaque: Color = "#0F74B5".parse().unwrap();
        assert_eq!(
            (opaque.red, opaque.green, opaque.blue, opaque.alpha),
            (15, 116, 181, 255)
        );
        let translucent: Color = "#FFFFFF8C".parse().unwrap();
        assert_eq!(translucent.alpha, 0x8C);
        assert_eq!(translucent.to_hex(), "#FFFFFF8C");
        assert_eq!(translucent.to_argb_hex(), "#8CFFFFFF");
        assert_eq!(opaque.to_rgb_triplet(), "15,116,181");
    }

    #[test]
    fn rejects_malformed_colors() {
        for raw in ["0F74B5", "#0F74B", "#GG74B5", "#0F74B5FF00", ""] {
            assert!(raw.parse::<Color>().is_err(), "{raw} should fail");
        }
    }

    #[test]
    fn computes_known_contrast_ratio() {
        let black: Color = "#000000".parse().unwrap();
        let white: Color = "#FFFFFF".parse().unwrap();
        assert!((black.contrast_ratio(white) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn mixes_channels_linearly() {
        let black: Color = "#000000".parse().unwrap();
        let white: Color = "#FFFFFF".parse().unwrap();
        assert_eq!(black.mix(white, 0.5).to_hex(), "#808080");
    }

    #[test]
    fn shipped_palette_is_valid_and_readable() {
        let palette = Palette::parse(SHIPPED_PALETTE).unwrap();
        assert_eq!(palette.meta.name, "CyberRice");
        assert!(!palette.meta.is_dark_mode);
    }

    #[test]
    fn reports_missing_color() {
        let broken = SHIPPED_PALETTE.replace("surface_alt = ", "surface_other = ");
        assert!(
            matches!(Palette::parse(&broken), Err(CoreError::MissingColor(name)) if name == "surface_alt")
        );
    }

    #[test]
    fn reports_unreadable_text() {
        let broken = SHIPPED_PALETTE.replace("text = \"#0B2537\"", "text = \"#C0D8E8\"");
        assert!(matches!(
            Palette::parse(&broken),
            Err(CoreError::InsufficientContrast { .. })
        ));
    }
}
