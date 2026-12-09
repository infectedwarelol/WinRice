pub mod cursor;
pub mod derived;
pub mod kvantum;
pub mod solar;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use winrice_core::{ColorView, CoreError, Fonts, Mode, Palette, TemplateRenderer, color_views};
use serde::Serialize;

use crate::derived::DerivedColors;

pub const CURSOR_SIZE: u32 = 32;
pub const KONSOLE_PROFILE: &str = "WinRice.profile";
pub const TICK_TIMER: &str = "winrice-tick.timer";
pub const SPECTACLE_SERVICE: &str = "winrice-spectacle.service";

const TEMPLATES: &[(&str, &str)] = &[
    (
        "color-scheme.colors",
        include_str!("../templates/color-scheme.colors.j2"),
    ),
    (
        "konsole.colorscheme",
        include_str!("../templates/konsole.colorscheme.j2"),
    ),
    (
        "konsole.profile",
        include_str!("../templates/konsole.profile.j2"),
    ),
    (
        "kvantum.kvconfig",
        include_str!("../templates/kvantum.kvconfig.j2"),
    ),
    (
        "fastfetch.jsonc",
        include_str!("../templates/fastfetch.jsonc.j2"),
    ),
    (
        "fish_prompt.fish",
        include_str!("../templates/fish_prompt.fish.j2"),
    ),
    (
        "ghostty.config",
        include_str!("../templates/ghostty.config.j2"),
    ),
    (
        "panel-background.svg",
        include_str!("../templates/panel-background.svg.j2"),
    ),
    ("gtk.css", include_str!("../templates/gtk.css.j2")),
    (
        "userChrome.css",
        include_str!("../templates/userChrome.css.j2"),
    ),
    (
        "userContent.css",
        include_str!("../templates/userContent.css.j2"),
    ),
    (
        "sddm-theme.conf",
        include_str!("../templates/sddm-theme.conf.j2"),
    ),
    (
        "cursor-environment.conf",
        include_str!("../templates/cursor-environment.conf.j2"),
    ),
    (
        "WinTheme.qml",
        include_str!("../templates/WinTheme.qml.j2"),
    ),
    (
        "winrice-tick.service",
        include_str!("../templates/winrice-tick.service.j2"),
    ),
    (
        "winrice-tick.timer",
        include_str!("../templates/winrice-tick.timer.j2"),
    ),
    (
        "winrice-spectacle.service",
        include_str!("../templates/winrice-spectacle.service.j2"),
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Config(PathBuf),
    Data(PathBuf),
    Home(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Contents {
    Text(String),
    Binary(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub destination: Destination,
    pub contents: Contents,
}

impl GeneratedFile {
    fn config(path: impl Into<PathBuf>, text: String) -> Self {
        GeneratedFile {
            destination: Destination::Config(path.into()),
            contents: Contents::Text(text),
        }
    }

    fn data(path: impl Into<PathBuf>, text: String) -> Self {
        GeneratedFile {
            destination: Destination::Data(path.into()),
            contents: Contents::Text(text),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserTheme {
    pub user_chrome: String,
    pub user_content: String,
}

pub struct ThemeInputs<'a> {
    pub palette: &'a Palette,
    pub mode: Mode,
    pub helper_path: &'a Path,
}

#[derive(Serialize)]
struct QmlColor {
    name: String,
    dark: String,
    light: String,
}

#[derive(Serialize)]
struct TerminalSlot {
    index: usize,
    normal: String,
    intense: String,
    faint: String,
    hex: String,
    intense_hex: String,
}

#[derive(Serialize)]
struct TemplateContext<'a> {
    p: BTreeMap<String, ColorView>,
    d: BTreeMap<String, ColorView>,
    dark: BTreeMap<String, ColorView>,
    light: BTreeMap<String, ColorView>,
    dark_derived: BTreeMap<String, ColorView>,
    light_derived: BTreeMap<String, ColorView>,
    fonts: &'a Fonts,
    mode: &'static str,
    mode_title: &'static str,
    is_dark: bool,
    helper_path: String,
    cursor_size: u32,
    qml_colors: Vec<QmlColor>,
    terminal_slots: Vec<TerminalSlot>,
    sections: Vec<kvantum::KvantumSection>,
}

fn camel_case(snake: &str) -> String {
    let mut result = String::with_capacity(snake.len());
    let mut is_next_upper = false;
    for character in snake.chars() {
        if character == '_' {
            is_next_upper = true;
            continue;
        }
        if is_next_upper {
            result.extend(character.to_uppercase());
            is_next_upper = false;
        } else {
            result.push(character);
        }
    }
    result
}

fn qml_property_name(snake: &str) -> String {
    match snake {
        "focus" => "focusColor".to_owned(),
        other => camel_case(other),
    }
}

fn validate_helper_path(path: &Path) -> Result<String, CoreError> {
    let text = path.to_str().ok_or_else(|| {
        CoreError::InvalidPalette(format!("helper path {} is not UTF-8", path.display()))
    })?;
    if text.contains(['\'', '"', '\\', '\n']) {
        return Err(CoreError::InvalidPalette(format!(
            "helper path {text} contains a quote, backslash, or newline"
        )));
    }
    Ok(text.to_owned())
}

pub struct ThemeGenerator {
    renderer: TemplateRenderer,
}

impl ThemeGenerator {
    pub fn new() -> Result<Self, CoreError> {
        Ok(ThemeGenerator {
            renderer: TemplateRenderer::new(TEMPLATES)?,
        })
    }

    fn context<'a>(
        &self,
        inputs: &ThemeInputs<'a>,
        mode: Mode,
    ) -> Result<TemplateContext<'a>, CoreError> {
        let palette = inputs.palette;
        let colors = palette.colors(mode);
        let derived = DerivedColors::from_palette(colors, mode);
        let dark_derived = DerivedColors::from_palette(&palette.dark, Mode::Dark);
        let light_derived = DerivedColors::from_palette(&palette.light, Mode::Light);
        let qml_colors = palette
            .dark
            .named()
            .into_iter()
            .zip(palette.light.named())
            .map(|((name, dark), (_, light))| QmlColor {
                name: qml_property_name(name),
                dark: dark.qml(),
                light: light.qml(),
            })
            .chain(
                dark_derived
                    .named()
                    .into_iter()
                    .zip(light_derived.named())
                    .map(|((name, dark), (_, light))| QmlColor {
                        name: qml_property_name(name),
                        dark: dark.qml(),
                        light: light.qml(),
                    }),
            )
            .collect();
        let terminal_slots = derived
            .terminal_slots(colors, mode)
            .into_iter()
            .enumerate()
            .map(|(index, color)| TerminalSlot {
                index,
                normal: color.kde_rgb(),
                intense: color.mix(colors.on_accent, 0.25).kde_rgb(),
                faint: color.mix(derived.term_background, 0.4).kde_rgb(),
                hex: color.hex(),
                intense_hex: color.mix(colors.on_accent, 0.25).hex(),
            })
            .collect();
        Ok(TemplateContext {
            p: color_views(colors.named()),
            d: color_views(derived.named()),
            dark: color_views(palette.dark.named()),
            light: color_views(palette.light.named()),
            dark_derived: color_views(dark_derived.named()),
            light_derived: color_views(light_derived.named()),
            fonts: &palette.fonts,
            mode: mode.name(),
            mode_title: mode.title(),
            is_dark: mode.is_dark(),
            helper_path: validate_helper_path(inputs.helper_path)?,
            cursor_size: CURSOR_SIZE,
            qml_colors,
            terminal_slots,
            sections: kvantum::kvantum_sections(colors),
        })
    }

    pub fn generate(&self, inputs: &ThemeInputs<'_>) -> Result<Vec<GeneratedFile>, CoreError> {
        let mut files = Vec::new();
        for mode in Mode::ALL {
            let context = self.context(inputs, mode)?;
            let colors = inputs.palette.colors(mode);
            let derived = DerivedColors::from_palette(colors, mode);
            let scheme = format!("WinRice{}", mode.title());
            let scheme_text = self.renderer.render("color-scheme.colors", &context)?;
            if mode == Mode::Dark {
                files.push(GeneratedFile::data(
                    Path::new("plasma")
                        .join("desktoptheme")
                        .join("winrice")
                        .join("colors"),
                    scheme_text.clone(),
                ));
            }
            files.push(GeneratedFile::data(
                Path::new("color-schemes").join(format!("{scheme}.colors")),
                scheme_text,
            ));
            files.push(GeneratedFile::data(
                Path::new("konsole").join(format!("{scheme}.colorscheme")),
                self.renderer.render("konsole.colorscheme", &context)?,
            ));
            let kvantum_dir = Path::new("Kvantum").join(&scheme);
            files.push(GeneratedFile::config(
                kvantum_dir.join(format!("{scheme}.kvconfig")),
                self.renderer.render("kvantum.kvconfig", &context)?,
            ));
            files.push(GeneratedFile::config(
                kvantum_dir.join(format!("{scheme}.svg")),
                kvantum::kvantum_svg(colors, &derived),
            ));
        }

        let context = self.context(inputs, inputs.mode)?;
        files.push(GeneratedFile::data(
            Path::new("konsole").join(KONSOLE_PROFILE),
            self.renderer.render("konsole.profile", &context)?,
        ));
        let panel_svg = self.renderer.render("panel-background.svg", &context)?;
        let desktop_theme = Path::new("plasma").join("desktoptheme").join("winrice");
        files.push(GeneratedFile::data(
            desktop_theme.join("widgets").join("panel-background.svg"),
            panel_svg.clone(),
        ));
        files.push(GeneratedFile::data(
            desktop_theme
                .join("translucent")
                .join("widgets")
                .join("panel-background.svg"),
            panel_svg,
        ));
        files.push(GeneratedFile::config(
            Path::new("ghostty").join("config.ghostty"),
            self.renderer.render("ghostty.config", &context)?,
        ));
        files.push(GeneratedFile::config(
            Path::new("fastfetch").join("config.jsonc"),
            self.renderer.render("fastfetch.jsonc", &context)?,
        ));
        files.push(GeneratedFile::config(
            Path::new("fish").join("functions").join("fish_prompt.fish"),
            self.renderer.render("fish_prompt.fish", &context)?,
        ));
        for gtk_dir in ["gtk-3.0", "gtk-4.0"] {
            files.push(GeneratedFile::config(
                Path::new(gtk_dir).join("gtk.css"),
                self.renderer
                    .render("gtk.css", &context)?
                    .trim_end()
                    .to_owned(),
            ));
        }
        files.push(GeneratedFile::config(
            Path::new("environment.d").join("winrice-cursor.conf"),
            self.renderer.render("cursor-environment.conf", &context)?,
        ));
        let systemd_dir = Path::new("systemd").join("user");
        files.push(GeneratedFile::config(
            systemd_dir.join("winrice-tick.service"),
            self.renderer.render("winrice-tick.service", &context)?,
        ));
        files.push(GeneratedFile::config(
            systemd_dir.join(TICK_TIMER),
            self.renderer.render("winrice-tick.timer", &context)?,
        ));
        files.push(GeneratedFile::config(
            systemd_dir.join(SPECTACLE_SERVICE),
            self.renderer.render("winrice-spectacle.service", &context)?,
        ));
        files.push(GeneratedFile::data(
            Path::new("winrice")
                .join("sddm")
                .join("winrice")
                .join("theme.conf"),
            self.renderer.render("sddm-theme.conf", &context)?,
        ));

        let cursor_dir = Path::new(".icons").join(cursor::THEME_NAME);
        files.push(GeneratedFile {
            destination: Destination::Home(cursor_dir.join("index.theme")),
            contents: Contents::Text(cursor::index_theme()),
        });
        files.push(GeneratedFile {
            destination: Destination::Home(Path::new(".icons").join("default").join("index.theme")),
            contents: Contents::Text(format!("[Icon Theme]\nInherits={}\n", cursor::THEME_NAME)),
        });
        for (name, bytes) in cursor::generate_cursor_files(&inputs.palette.dark) {
            files.push(GeneratedFile {
                destination: Destination::Home(cursor_dir.join("cursors").join(name)),
                contents: Contents::Binary(bytes),
            });
        }
        Ok(files)
    }

    pub fn render_qml_theme(&self, inputs: &ThemeInputs<'_>) -> Result<String, CoreError> {
        self.renderer
            .render("WinTheme.qml", self.context(inputs, inputs.mode)?)
    }

    pub fn render_browser_theme(
        &self,
        inputs: &ThemeInputs<'_>,
    ) -> Result<BrowserTheme, CoreError> {
        let context = self.context(inputs, inputs.mode)?;
        Ok(BrowserTheme {
            user_chrome: self.renderer.render("userChrome.css", &context)?,
            user_content: self.renderer.render("userContent.css", &context)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::parse(include_str!("../../../palette.toml")).unwrap()
    }

    fn text_of<'a>(files: &'a [GeneratedFile], suffix: &str) -> &'a str {
        files
            .iter()
            .find_map(|file| {
                let path = match &file.destination {
                    Destination::Config(path) | Destination::Data(path) => path,
                };
                match &file.contents {
                    Contents::Text(text) if path.ends_with(suffix) => Some(text.as_str()),
                    _ => None,
                }
            })
            .unwrap_or_else(|| panic!("{suffix} not generated"))
    }

    #[test]
    fn renders_every_template_for_both_modes() {
        let palette = palette();
        let generator = ThemeGenerator::new().unwrap();
        for mode in Mode::ALL {
            let inputs = ThemeInputs {
                palette: &palette,
                mode,
                helper_path: Path::new("/home/test/.local/bin/winrice"),
            };
            let files = generator.generate(&inputs).unwrap();
            let dark_scheme = text_of(&files, "WinRiceDark.colors");
            assert!(dark_scheme.contains(
                "[Colors:Selection]\nBackgroundAlternate=95,200,255\nBackgroundNormal=47,123,255"
            ));
            assert!(dark_scheme.contains("ColorScheme=WinRiceDark"));
            let profile = text_of(&files, KONSOLE_PROFILE);
            assert!(profile.contains(&format!("ColorScheme=WinRice{}", mode.title())));
            assert!(text_of(&files, "config.jsonc").contains("\"symbol\": \"block\""));
            let qml = generator.render_qml_theme(&inputs).unwrap();
            assert!(qml.contains(
                "readonly property color accentCyan: isDarkMode ? \"#ff5fc8ff\" : \"#ff2aaee8\""
            ));
            assert!(qml.contains("readonly property color glassSurface"));
            let browser = generator.render_browser_theme(&inputs).unwrap();
            assert!(
                browser
                    .user_chrome
                    .contains("--winrice-accent-cyan: #5fc8ff;")
            );
            for file in &files {
                if let Contents::Text(text) = &file.contents {
                    assert!(
                        !text.contains("61,174,233"),
                        "breeze blue leaked into {:?}",
                        file.destination
                    );
                }
            }
        }
    }

    #[test]
    fn rejects_helper_paths_that_break_quoting() {
        let palette = palette();
        let generator = ThemeGenerator::new().unwrap();
        let inputs = ThemeInputs {
            palette: &palette,
            mode: Mode::Dark,
            helper_path: Path::new("/home/o'brien/.local/bin/winrice"),
        };
        assert!(generator.generate(&inputs).is_err());
    }

    #[test]
    fn converts_snake_to_camel_case() {
        assert_eq!(camel_case("glass_surface"), "glassSurface");
        assert_eq!(camel_case("text"), "text");
        assert_eq!(qml_property_name("focus"), "focusColor");
    }
}
