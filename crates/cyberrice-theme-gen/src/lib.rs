use std::path::PathBuf;

use cyberrice_core::{CoreError, Palette, TemplateRenderer};
use serde::Serialize;
use thiserror::Error;

pub const WALLPAPER_WIDTH: u32 = 3840;
pub const WALLPAPER_HEIGHT: u32 = 2160;
pub const PRIMARY_WALLPAPER: &str = "aero-sky";

const COLOR_SCHEME_TEMPLATE: &str = include_str!("../templates/color-scheme.colors.j2");
const KVANTUM_CONFIG_TEMPLATE: &str = include_str!("../templates/kvantum.kvconfig.j2");
const KVANTUM_SVG_TEMPLATE: &str = include_str!("../templates/kvantum.svg.j2");
const KONSOLE_SCHEME_TEMPLATE: &str = include_str!("../templates/konsole.colorscheme.j2");
const KONSOLE_PROFILE_TEMPLATE: &str = include_str!("../templates/konsole.profile.j2");
const GTK_COLORS_TEMPLATE: &str = include_str!("../templates/gtk.css.j2");
const SDDM_CONFIG_TEMPLATE: &str = include_str!("../templates/sddm-theme.conf.j2");
const FISH_PROMPT_TEMPLATE: &str = include_str!("../templates/fish-prompt.fish.j2");
const FASTFETCH_CONFIG_TEMPLATE: &str = include_str!("../templates/fastfetch.jsonc.j2");
const FASTFETCH_LOGO_TEMPLATE: &str = include_str!("../templates/fastfetch-logo.txt.j2");
const CURSOR_ENVIRONMENT_TEMPLATE: &str = include_str!("../templates/environment-cursor.conf.j2");
const BROWSER_PREFERENCES_TEMPLATE: &str = include_str!("../templates/zen-user.js.j2");
const BROWSER_CHROME_TEMPLATE: &str = include_str!("../templates/zen-userChrome.css.j2");
const BROWSER_CONTENT_TEMPLATE: &str = include_str!("../templates/zen-userContent.css.j2");
const LAUNCHER_ICON_TEMPLATE: &str = include_str!("../templates/launcher-icon.svg.j2");
const DESKTOP_THEME_METADATA_TEMPLATE: &str =
    include_str!("../templates/desktoptheme-metadata.json.j2");
const DESKTOP_THEME_COLORS_TEMPLATE: &str = include_str!("../templates/desktoptheme-colors.j2");
const DESKTOP_THEME_PANEL_TEMPLATE: &str =
    include_str!("../templates/desktoptheme-panel-background.svg.j2");
const WALLPAPER_TEMPLATES: [(&str, &str); 3] = [
    (
        "aero-sky",
        include_str!("../templates/wallpaper-aero-sky.svg.j2"),
    ),
    (
        "cyber-grid",
        include_str!("../templates/wallpaper-cyber-grid.svg.j2"),
    ),
    (
        "scanline-glass",
        include_str!("../templates/wallpaper-scanline-glass.svg.j2"),
    ),
];

#[derive(Debug, Error)]
pub enum ThemeGenError {
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("cannot serialize palette JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseDir {
    Config,
    Data,
    BrowserProfile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub base: BaseDir,
    pub relative: PathBuf,
    pub contents: String,
}

impl GeneratedFile {
    fn new(base: BaseDir, relative: impl Into<PathBuf>, contents: String) -> Self {
        GeneratedFile {
            base,
            relative: relative.into(),
            contents,
        }
    }
}

#[derive(Serialize)]
struct KvantumState {
    name: &'static str,
    top: &'static str,
    middle: &'static str,
    bottom: &'static str,
    edge: &'static str,
}

#[derive(Serialize)]
struct Bubble {
    x: f64,
    y: f64,
    radius: f64,
    opacity: f64,
}

#[derive(Serialize)]
struct GridRow {
    y: f64,
    opacity: f64,
    width: f64,
}

#[derive(Serialize)]
struct GlassPane {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    radius: f64,
}

struct SeededSequence {
    state: u64,
}

impl SeededSequence {
    fn next_unit(&mut self) -> f64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.state >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub fn wallpaper_file_name(palette: &Palette, variant: &str) -> String {
    format!("{}-{variant}.svg", palette.meta.id)
}

pub fn generate_all(palette: &Palette) -> Result<Vec<GeneratedFile>, ThemeGenError> {
    let renderer = TemplateRenderer::new(palette);
    let name = &palette.meta.name;
    let id = &palette.meta.id;
    let mut files = vec![
        GeneratedFile::new(
            BaseDir::Data,
            format!("color-schemes/{name}.colors"),
            renderer.render("color-scheme", COLOR_SCHEME_TEMPLATE)?,
        ),
        GeneratedFile::new(
            BaseDir::Config,
            format!("Kvantum/{name}/{name}.kvconfig"),
            renderer.render("kvantum-config", KVANTUM_CONFIG_TEMPLATE)?,
        ),
        GeneratedFile::new(
            BaseDir::Config,
            format!("Kvantum/{name}/{name}.svg"),
            render_kvantum_svg(&renderer)?,
        ),
        GeneratedFile::new(
            BaseDir::Data,
            format!("konsole/{name}.colorscheme"),
            renderer.render("konsole-scheme", KONSOLE_SCHEME_TEMPLATE)?,
        ),
        GeneratedFile::new(
            BaseDir::Data,
            format!("konsole/{name}.profile"),
            renderer.render("konsole-profile", KONSOLE_PROFILE_TEMPLATE)?,
        ),
        GeneratedFile::new(
            BaseDir::Data,
            format!("{id}/sddm/{id}/theme.conf"),
            renderer.render("sddm-config", SDDM_CONFIG_TEMPLATE)?,
        ),
        GeneratedFile::new(
            BaseDir::Data,
            format!("{id}/palette.json"),
            format!("{}\n", serde_json::to_string_pretty(palette)?),
        ),
    ];
    let fastfetch_logo = renderer.render("fastfetch-logo", FASTFETCH_LOGO_TEMPLATE)?;
    let fastfetch_extra = minijinja::context! {
        logo_json => serde_json::to_string(fastfetch_logo.trim_end())?,
    };
    let desktop_theme_dir = format!("plasma/desktoptheme/{id}");
    let rendered = [
        (
            BaseDir::Config,
            "fish/functions/fish_prompt.fish".to_owned(),
            renderer.render("fish-prompt", FISH_PROMPT_TEMPLATE)?,
        ),
        (
            BaseDir::Config,
            "fastfetch/config.jsonc".to_owned(),
            renderer.render_with("fastfetch", FASTFETCH_CONFIG_TEMPLATE, fastfetch_extra)?,
        ),
        (
            BaseDir::Config,
            format!("environment.d/{id}-cursor.conf"),
            renderer.render("cursor-environment", CURSOR_ENVIRONMENT_TEMPLATE)?,
        ),
        (
            BaseDir::BrowserProfile,
            "user.js".to_owned(),
            renderer.render("browser-preferences", BROWSER_PREFERENCES_TEMPLATE)?,
        ),
        (
            BaseDir::BrowserProfile,
            "chrome/userChrome.css".to_owned(),
            renderer.render("browser-chrome", BROWSER_CHROME_TEMPLATE)?,
        ),
        (
            BaseDir::BrowserProfile,
            "chrome/userContent.css".to_owned(),
            renderer.render("browser-content", BROWSER_CONTENT_TEMPLATE)?,
        ),
        (
            BaseDir::Data,
            format!("{desktop_theme_dir}/metadata.json"),
            renderer.render("desktop-theme-metadata", DESKTOP_THEME_METADATA_TEMPLATE)?,
        ),
        (
            BaseDir::Data,
            format!("{desktop_theme_dir}/colors"),
            renderer.render("desktop-theme-colors", DESKTOP_THEME_COLORS_TEMPLATE)?,
        ),
        (
            BaseDir::Data,
            format!("{desktop_theme_dir}/widgets/panel-background.svg"),
            renderer.render("desktop-theme-panel", DESKTOP_THEME_PANEL_TEMPLATE)?,
        ),
    ];
    files.push(GeneratedFile::new(
        BaseDir::Data,
        format!("icons/hicolor/scalable/apps/{id}-launcher.svg"),
        renderer.render("launcher-icon", LAUNCHER_ICON_TEMPLATE)?,
    ));
    for (base, relative, contents) in rendered {
        files.push(GeneratedFile::new(base, relative, contents));
    }
    let gtk_colors = renderer.render("gtk-colors", GTK_COLORS_TEMPLATE)?;
    for gtk_dir in ["gtk-3.0", "gtk-4.0"] {
        files.push(GeneratedFile::new(
            BaseDir::Config,
            format!("{gtk_dir}/{id}.css"),
            gtk_colors.clone(),
        ));
    }
    for (variant, source) in WALLPAPER_TEMPLATES {
        let contents = render_wallpaper(&renderer, variant, source)?;
        if variant == PRIMARY_WALLPAPER {
            files.push(GeneratedFile::new(
                BaseDir::Data,
                format!("{id}/sddm/{id}/wallpaper.svg"),
                contents.clone(),
            ));
        }
        files.push(GeneratedFile::new(
            BaseDir::Data,
            format!("wallpapers/{}", wallpaper_file_name(palette, variant)),
            contents,
        ));
    }
    Ok(files)
}

fn render_kvantum_svg(renderer: &TemplateRenderer) -> Result<String, ThemeGenError> {
    let states = [
        KvantumState {
            name: "normal",
            top: "glass_edge",
            middle: "surface",
            bottom: "sky_bottom",
            edge: "sky_top",
        },
        KvantumState {
            name: "focused",
            top: "glass_edge",
            middle: "sky_bottom",
            bottom: "sky_top",
            edge: "accent_bright",
        },
        KvantumState {
            name: "pressed",
            top: "accent_bright",
            middle: "accent",
            bottom: "accent_deep",
            edge: "accent_deep",
        },
        KvantumState {
            name: "toggled",
            top: "accent_bright",
            middle: "accent",
            bottom: "accent",
            edge: "accent",
        },
        KvantumState {
            name: "disabled",
            top: "surface",
            middle: "surface_alt",
            bottom: "surface_alt",
            edge: "surface_alt",
        },
    ];
    let elements = ["button", "progress"];
    let cell = 60;
    let margin = 10;
    let extra = minijinja::context! {
        states => states,
        elements => elements,
        cell => cell,
        margin => margin,
        frame => 3,
        inner => 40,
        width => margin * 2 + cell * states.len(),
        height => margin * 2 + cell * elements.len(),
    };
    Ok(renderer.render_with("kvantum-svg", KVANTUM_SVG_TEMPLATE, extra)?)
}

fn render_wallpaper(
    renderer: &TemplateRenderer,
    variant: &str,
    source: &str,
) -> Result<String, ThemeGenError> {
    let width = f64::from(WALLPAPER_WIDTH);
    let height = f64::from(WALLPAPER_HEIGHT);
    let mut sequence = SeededSequence {
        state: 0x00C0_FFEE_2000,
    };
    let horizon = height * 0.55;

    let bubbles: Vec<Bubble> = (0..14)
        .map(|_| {
            let radius = 30.0 + sequence.next_unit().powi(2) * 260.0;
            Bubble {
                x: (sequence.next_unit() * width).round(),
                y: (sequence.next_unit() * height * 0.95).round(),
                radius: radius.round(),
                opacity: 0.55 + sequence.next_unit() * 0.4,
            }
        })
        .collect();

    let vertical_lines: Vec<f64> = (-16..=16)
        .map(|offset| width / 2.0 + f64::from(offset) * width / 9.0)
        .collect();

    let horizontal_lines: Vec<GridRow> = (1..=14)
        .map(|step| {
            let progress = f64::from(step) / 14.0;
            GridRow {
                y: horizon + (height - horizon) * progress.powf(1.9),
                opacity: 0.15 + progress * 0.45,
                width: 1.5 + progress * 3.0,
            }
        })
        .collect();

    let panes: Vec<GlassPane> = (0..5)
        .map(|index| {
            let pane_width = 520.0 + sequence.next_unit() * 620.0;
            let pane_height = 320.0 + sequence.next_unit() * 520.0;
            GlassPane {
                x: (f64::from(index) * width / 5.2 + sequence.next_unit() * 180.0).round(),
                y: (120.0 + sequence.next_unit() * (height - pane_height - 240.0)).round(),
                width: pane_width.round(),
                height: pane_height.round(),
                radius: 36.0,
            }
        })
        .collect();

    let extra = minijinja::context! {
        width => WALLPAPER_WIDTH,
        height => WALLPAPER_HEIGHT,
        horizon => horizon,
        bubbles => bubbles,
        vertical_lines => vertical_lines,
        horizontal_lines => horizontal_lines,
        panes => panes,
        grid => 96,
    };
    Ok(renderer.render_with(variant, source, extra)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped_palette() -> Palette {
        Palette::parse(include_str!("../../../palette.toml")).unwrap()
    }

    fn find<'a>(files: &'a [GeneratedFile], relative: &str) -> &'a GeneratedFile {
        files
            .iter()
            .find(|file| file.relative.as_path() == std::path::Path::new(relative))
            .unwrap_or_else(|| panic!("missing {relative}"))
    }

    #[test]
    fn generates_every_artifact() {
        let files = generate_all(&shipped_palette()).unwrap();
        for relative in [
            "color-schemes/CyberRice.colors",
            "Kvantum/CyberRice/CyberRice.kvconfig",
            "Kvantum/CyberRice/CyberRice.svg",
            "konsole/CyberRice.colorscheme",
            "konsole/CyberRice.profile",
            "cyberrice/sddm/cyberrice/theme.conf",
            "cyberrice/sddm/cyberrice/wallpaper.svg",
            "cyberrice/palette.json",
            "icons/hicolor/scalable/apps/cyberrice-launcher.svg",
            "gtk-3.0/cyberrice.css",
            "gtk-4.0/cyberrice.css",
            "wallpapers/cyberrice-aero-sky.svg",
            "wallpapers/cyberrice-cyber-grid.svg",
            "wallpapers/cyberrice-scanline-glass.svg",
            "fish/functions/fish_prompt.fish",
            "fastfetch/config.jsonc",
            "environment.d/cyberrice-cursor.conf",
            "user.js",
            "chrome/userChrome.css",
            "chrome/userContent.css",
            "plasma/desktoptheme/cyberrice/metadata.json",
            "plasma/desktoptheme/cyberrice/colors",
            "plasma/desktoptheme/cyberrice/widgets/panel-background.svg",
        ] {
            assert!(
                !find(&files, relative).contents.is_empty(),
                "{relative} is empty"
            );
        }
    }

    #[test]
    fn color_scheme_uses_palette_values() {
        let files = generate_all(&shipped_palette()).unwrap();
        let scheme = &find(&files, "color-schemes/CyberRice.colors").contents;
        assert!(scheme.contains("[Colors:Selection]\nBackgroundNormal=15,116,181\n"));
        assert!(scheme.contains("[Colors:View]\nBackgroundNormal=242,250,255\n"));
        assert!(scheme.contains("ColorScheme=CyberRice"));
    }

    #[test]
    fn generation_is_deterministic() {
        let palette = shipped_palette();
        assert_eq!(
            generate_all(&palette).unwrap(),
            generate_all(&palette).unwrap()
        );
    }

    #[test]
    fn palette_change_propagates() {
        let mut palette = shipped_palette();
        palette
            .colors
            .insert("accent".to_owned(), "#0A5A8C".parse().unwrap());
        let files = generate_all(&palette).unwrap();
        let gtk = &find(&files, "gtk-4.0/cyberrice.css").contents;
        assert!(gtk.contains("@define-color accent_color #0A5A8C;"));
    }

    #[test]
    fn fastfetch_config_is_valid_json_after_comment_free_render() {
        let files = generate_all(&shipped_palette()).unwrap();
        let config = &find(&files, "fastfetch/config.jsonc").contents;
        let parsed: serde_json::Value = serde_json::from_str(config).unwrap();
        assert_eq!(parsed["logo"]["type"], "data");
        assert!(parsed["logo"]["source"].as_str().unwrap().contains("$2"));
    }

    #[test]
    fn panel_background_has_every_frame_element() {
        let files = generate_all(&shipped_palette()).unwrap();
        let svg = &find(
            &files,
            "plasma/desktoptheme/cyberrice/widgets/panel-background.svg",
        )
        .contents;
        for element in [
            "topleft",
            "top",
            "topright",
            "left",
            "center",
            "right",
            "bottomleft",
            "bottom",
            "bottomright",
        ] {
            assert!(
                svg.contains(&format!("id=\"{element}\"")),
                "missing {element}"
            );
        }
    }

    #[test]
    fn konsole_scheme_defines_sixteen_colors() {
        let files = generate_all(&shipped_palette()).unwrap();
        let scheme = &find(&files, "konsole/CyberRice.colorscheme").contents;
        for index in 0..8 {
            assert!(scheme.contains(&format!("[Color{index}]")));
            assert!(scheme.contains(&format!("[Color{index}Intense]")));
        }
    }
}
