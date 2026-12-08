use std::collections::BTreeMap;

use minijinja::{Environment, UndefinedBehavior};
use serde::Serialize;

use crate::color::Color;
use crate::error::CoreError;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColorView {
    pub hex: String,
    pub hex_alpha: String,
    pub qml: String,
    pub css: String,
    pub rgb: String,
    pub ansi: String,
    pub alpha: f32,
}

impl From<Color> for ColorView {
    fn from(color: Color) -> Self {
        ColorView {
            hex: color.hex(),
            hex_alpha: color.hex_with_alpha(),
            qml: color.qml(),
            css: color.css(),
            rgb: color.kde_rgb(),
            ansi: color.ansi_truecolor(),
            alpha: color.alpha,
        }
    }
}

pub fn color_views<'a>(
    colors: impl IntoIterator<Item = (&'a str, Color)>,
) -> BTreeMap<String, ColorView> {
    colors
        .into_iter()
        .map(|(name, color)| (name.to_owned(), ColorView::from(color)))
        .collect()
}

pub struct TemplateRenderer {
    environment: Environment<'static>,
}

impl TemplateRenderer {
    pub fn new(templates: &[(&'static str, &'static str)]) -> Result<Self, CoreError> {
        let mut environment = Environment::new();
        environment.set_undefined_behavior(UndefinedBehavior::Strict);
        environment.set_keep_trailing_newline(true);
        for (name, source) in templates {
            environment
                .add_template(name, source)
                .map_err(|source| CoreError::Template {
                    name: (*name).to_owned(),
                    source,
                })?;
        }
        Ok(TemplateRenderer { environment })
    }

    pub fn render(&self, name: &str, context: impl Serialize) -> Result<String, CoreError> {
        let wrap = |source| CoreError::Template {
            name: name.to_owned(),
            source,
        };
        self.environment
            .get_template(name)
            .map_err(wrap)?
            .render(context)
            .map_err(wrap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Mode, Palette, SAMPLE_PALETTE};

    #[test]
    fn renders_palette_values() {
        let palette = Palette::parse(SAMPLE_PALETTE).unwrap();
        let renderer = TemplateRenderer::new(&[(
            "sample",
            "{{ p.accent_cyan.hex }} {{ p.glass_surface.css }} {{ p.text.rgb }}\n",
        )])
        .unwrap();
        let mut context = BTreeMap::new();
        context.insert("p", color_views(palette.colors(Mode::Dark).named()));
        assert_eq!(
            renderer.render("sample", &context).unwrap(),
            "#5fc8ff rgba(16, 30, 52, 0.62) 221,241,255\n"
        );
    }

    #[test]
    fn missing_values_fail_instead_of_rendering_empty() {
        let renderer = TemplateRenderer::new(&[("sample", "{{ p.breeze_blue.hex }}")]).unwrap();
        let mut context = BTreeMap::new();
        context.insert("p", color_views([("text", Color::opaque(1, 2, 3))]));
        assert!(renderer.render("sample", &context).is_err());
    }
}
