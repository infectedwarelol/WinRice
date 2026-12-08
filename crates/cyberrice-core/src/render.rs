use std::collections::BTreeMap;

use minijinja::{Environment, UndefinedBehavior, Value, context};
use serde::Serialize;

use crate::error::CoreError;
use crate::palette::{Color, Palette};

#[derive(Debug, Serialize)]
struct ColorView {
    hex: String,
    rgb_hex: String,
    bare_hex: String,
    ansi: String,
    argb_hex: String,
    rgb: String,
    rgba: String,
    red: u8,
    green: u8,
    blue: u8,
    alpha: String,
}

impl From<Color> for ColorView {
    fn from(color: Color) -> Self {
        ColorView {
            hex: color.to_hex(),
            rgb_hex: color.to_rgb_hex(),
            bare_hex: color.to_rgb_hex().trim_start_matches('#').to_owned(),
            ansi: format!("38;2;{};{};{}", color.red, color.green, color.blue),
            argb_hex: color.to_argb_hex(),
            rgb: color.to_rgb_triplet(),
            rgba: color.to_css_rgba(),
            red: color.red,
            green: color.green,
            blue: color.blue,
            alpha: format!("{:.3}", color.alpha_fraction()),
        }
    }
}

pub struct TemplateRenderer {
    environment: Environment<'static>,
    palette_context: Value,
}

impl TemplateRenderer {
    pub fn new(palette: &Palette) -> Self {
        let mut environment = Environment::new();
        environment.set_undefined_behavior(UndefinedBehavior::Strict);
        environment.set_keep_trailing_newline(true);
        environment.add_filter("mix", mix_colors);
        let colors: BTreeMap<&str, ColorView> = palette
            .colors
            .iter()
            .map(|(name, color)| (name.as_str(), ColorView::from(*color)))
            .collect();
        let palette_context = context! {
            meta => &palette.meta,
            fonts => &palette.fonts,
            theme => &palette.theme,
            shape => &palette.shape,
            colors => colors,
            raw_colors => &palette.colors,
        };
        TemplateRenderer {
            environment,
            palette_context,
        }
    }

    pub fn render(&self, name: &str, source: &str) -> Result<String, CoreError> {
        self.render_with(name, source, Value::UNDEFINED)
    }

    pub fn render_with(&self, name: &str, source: &str, extra: Value) -> Result<String, CoreError> {
        let wrap = |source| CoreError::Template {
            name: name.to_owned(),
            source,
        };
        let template = self.environment.template_from_str(source).map_err(wrap)?;
        let merged = context! { extra => extra, ..self.palette_context.clone() };
        template.render(merged).map_err(wrap)
    }
}

fn mix_colors(
    first: String,
    second: String,
    weight_of_second: f64,
) -> Result<String, minijinja::Error> {
    let parse = |raw: &str| {
        raw.parse::<Color>().map_err(|error| {
            minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, error.to_string())
        })
    };
    Ok(parse(&first)?
        .mix(parse(&second)?, weight_of_second)
        .to_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped_palette() -> Palette {
        Palette::parse(include_str!("../../../palette.toml")).unwrap()
    }

    #[test]
    fn renders_color_forms() {
        let renderer = TemplateRenderer::new(&shipped_palette());
        let output = renderer
            .render(
                "forms",
                "{{ colors.accent.hex }} {{ colors.accent.rgb }} {{ colors.glass.rgba }} {{ fonts.ui }}",
            )
            .unwrap();
        assert_eq!(
            output,
            "#0F74B5 15,116,181 rgba(255, 255, 255, 0.549) M+1 Nerd Font"
        );
    }

    #[test]
    fn mixes_colors_in_templates() {
        let renderer = TemplateRenderer::new(&shipped_palette());
        let output = renderer
            .render(
                "mix",
                "{{ raw_colors.text | mix(raw_colors.text_on_accent, 1.0) }}",
            )
            .unwrap();
        assert_eq!(output, "#FFFFFF");
    }

    #[test]
    fn rejects_unknown_colors() {
        let renderer = TemplateRenderer::new(&shipped_palette());
        let result = renderer.render("unknown", "{{ colors.nonexistent.hex }}");
        assert!(matches!(result, Err(CoreError::Template { .. })));
    }

    #[test]
    fn exposes_extra_context() {
        let renderer = TemplateRenderer::new(&shipped_palette());
        let output = renderer
            .render_with(
                "extra",
                "{{ extra.width }}x{{ extra.height }}",
                context! { width => 3840, height => 2160 },
            )
            .unwrap();
        assert_eq!(output, "3840x2160");
    }
}
