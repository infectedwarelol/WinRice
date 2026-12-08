use std::fmt;

use serde::{Deserialize, Deserializer};

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: f32,
}

impl Color {
    pub const fn opaque(red: u8, green: u8, blue: u8) -> Self {
        Color {
            red,
            green,
            blue,
            alpha: 1.0,
        }
    }

    pub fn parse(input: &str) -> Result<Self, CoreError> {
        let trimmed = input.trim();
        let parsed = if let Some(hex) = trimmed.strip_prefix('#') {
            Self::parse_hex(hex)
        } else if let Some(body) = trimmed
            .strip_prefix("rgba(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            Self::parse_rgba(body)
        } else {
            None
        };
        parsed.ok_or_else(|| CoreError::InvalidColor(input.to_owned()))
    }

    fn parse_hex(hex: &str) -> Option<Self> {
        if !hex.is_ascii() || !matches!(hex.len(), 6 | 8) {
            return None;
        }
        let channel = |start: usize| u8::from_str_radix(&hex[start..start + 2], 16).ok();
        let alpha = if hex.len() == 8 {
            f32::from(channel(6)?) / 255.0
        } else {
            1.0
        };
        Some(Color {
            red: channel(0)?,
            green: channel(2)?,
            blue: channel(4)?,
            alpha,
        })
    }

    fn parse_rgba(body: &str) -> Option<Self> {
        let parts: Vec<&str> = body.split(',').map(str::trim).collect();
        let [red, green, blue, alpha] = parts.as_slice() else {
            return None;
        };
        let alpha: f32 = alpha.parse().ok()?;
        if !(0.0..=1.0).contains(&alpha) {
            return None;
        }
        Some(Color {
            red: red.parse().ok()?,
            green: green.parse().ok()?,
            blue: blue.parse().ok()?,
            alpha,
        })
    }

    pub fn alpha_byte(&self) -> u8 {
        (self.alpha.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }

    pub fn hex_with_alpha(&self) -> String {
        format!("{}{:02x}", self.hex(), self.alpha_byte())
    }

    pub fn qml(&self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            self.alpha_byte(),
            self.red,
            self.green,
            self.blue
        )
    }

    pub fn css(&self) -> String {
        if self.alpha >= 1.0 {
            return self.hex();
        }
        format!(
            "rgba({}, {}, {}, {})",
            self.red,
            self.green,
            self.blue,
            format_alpha(self.alpha)
        )
    }

    pub fn kde_rgb(&self) -> String {
        format!("{},{},{}", self.red, self.green, self.blue)
    }

    pub fn ansi_truecolor(&self) -> String {
        format!("38;2;{};{};{}", self.red, self.green, self.blue)
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        Color {
            alpha: alpha.clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn mix(self, other: Color, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let blend = |from: u8, to: u8| {
            (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
        };
        Color {
            red: blend(self.red, other.red),
            green: blend(self.green, other.green),
            blue: blend(self.blue, other.blue),
            alpha: self.alpha + (other.alpha - self.alpha) * amount,
        }
    }

    pub fn over(self, background: Color) -> Self {
        background
            .with_alpha(1.0)
            .mix(self.with_alpha(1.0), self.alpha)
    }

    pub fn relative_luminance(&self) -> f64 {
        let linear = |channel: u8| {
            let value = f64::from(channel) / 255.0;
            if value <= 0.039_28 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.red) + 0.7152 * linear(self.green) + 0.0722 * linear(self.blue)
    }
}

fn format_alpha(alpha: f32) -> String {
    let rounded = format!("{alpha:.3}");
    rounded
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

impl fmt::Display for Color {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.css())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Color::parse(&raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgba() {
        assert_eq!(
            Color::parse("#5FC8FF").unwrap(),
            Color::opaque(95, 200, 255)
        );
        let glass = Color::parse("rgba(16, 30, 52, 0.62)").unwrap();
        assert_eq!((glass.red, glass.green, glass.blue), (16, 30, 52));
        assert!((glass.alpha - 0.62).abs() < f32::EPSILON);
        assert_eq!(Color::parse("#00000080").unwrap().alpha_byte(), 128);
    }

    #[test]
    fn rejects_malformed_colors() {
        for input in [
            "5FC8FF",
            "#5FC8F",
            "#GGGGGG",
            "rgba(1,2,3)",
            "rgba(1,2,3,1.5)",
            "#ééé",
        ] {
            assert!(Color::parse(input).is_err(), "{input} should fail");
        }
    }

    #[test]
    fn formats_for_each_target() {
        let glass = Color::parse("rgba(16, 30, 52, 0.62)").unwrap();
        assert_eq!(glass.css(), "rgba(16, 30, 52, 0.62)");
        assert_eq!(glass.qml(), "#9e101e34");
        assert_eq!(glass.kde_rgb(), "16,30,52");
        assert_eq!(Color::opaque(95, 200, 255).css(), "#5fc8ff");
        assert_eq!(
            Color::opaque(95, 200, 255).ansi_truecolor(),
            "38;2;95;200;255"
        );
    }

    #[test]
    fn composites_over_background() {
        let half_white = Color::opaque(255, 255, 255).with_alpha(0.5);
        assert_eq!(
            half_white.over(Color::opaque(0, 0, 0)),
            Color::opaque(128, 128, 128)
        );
    }
}
