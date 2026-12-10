use std::fmt::Write as _;

use winrice_core::{Color, ModeColors};
use serde::Serialize;

use crate::derived::DerivedColors;

const INTERIOR_SIZE: f32 = 24.0;
const CELL_SPACING: f32 = 8.0;
const COLUMNS: usize = 10;
const STATES: [&str; 5] = ["normal", "focused", "pressed", "toggled", "disabled"];

#[derive(Debug, Clone, Serialize)]
pub struct KvantumSection {
    pub name: &'static str,
    pub inherits: Option<&'static str>,
    pub element: &'static str,
    pub frame: u32,
    pub has_frame: bool,
    pub text_normal: String,
    pub text_focus: String,
    pub text_press: String,
    pub text_toggle: String,
}

#[derive(Debug, Clone, Copy)]
struct Fill {
    top: Color,
    bottom: Color,
    border: Color,
}

impl Fill {
    fn flat(color: Color, border: Color) -> Self {
        Fill {
            top: color,
            bottom: color,
            border,
        }
    }

    fn faded(self, alpha: f32) -> Self {
        Fill {
            top: self.top.with_alpha(self.top.alpha * alpha),
            bottom: self.bottom.with_alpha(self.bottom.alpha * alpha),
            border: self.border.with_alpha(self.border.alpha * alpha),
        }
    }
}

struct ElementSpec {
    element: &'static str,
    frame: u32,
}

const ELEMENTS: [ElementSpec; 17] = [
    ElementSpec {
        element: "button",
        frame: 6,
    },
    ElementSpec {
        element: "lineedit",
        frame: 6,
    },
    ElementSpec {
        element: "tab",
        frame: 6,
    },
    ElementSpec {
        element: "tabframe",
        frame: 6,
    },
    ElementSpec {
        element: "menu",
        frame: 8,
    },
    ElementSpec {
        element: "menubar",
        frame: 2,
    },
    ElementSpec {
        element: "menuitem",
        frame: 4,
    },
    ElementSpec {
        element: "tooltip",
        frame: 6,
    },
    ElementSpec {
        element: "scrollbarslider",
        frame: 4,
    },
    ElementSpec {
        element: "scrollbargroove",
        frame: 4,
    },
    ElementSpec {
        element: "slider",
        frame: 3,
    },
    ElementSpec {
        element: "slidercursor",
        frame: 0,
    },
    ElementSpec {
        element: "progress",
        frame: 4,
    },
    ElementSpec {
        element: "progress-pattern",
        frame: 4,
    },
    ElementSpec {
        element: "itemview",
        frame: 4,
    },
    ElementSpec {
        element: "header",
        frame: 4,
    },
    ElementSpec {
        element: "focus",
        frame: 2,
    },
];

fn frame_of(element: &str) -> u32 {
    ELEMENTS
        .iter()
        .find(|spec| spec.element == element)
        .map_or(0, |spec| spec.frame)
}

pub fn kvantum_sections(colors: &ModeColors) -> Vec<KvantumSection> {
    let text = colors.text.hex();
    let on_accent = colors.on_accent.hex();
    let section = |name: &'static str,
                   inherits: Option<&'static str>,
                   element: &'static str,
                   focus_on_accent: bool| {
        let frame = frame_of(element);
        KvantumSection {
            name,
            inherits,
            element,
            frame,
            has_frame: frame > 0,
            text_normal: text.clone(),
            text_focus: if focus_on_accent {
                on_accent.clone()
            } else {
                text.clone()
            },
            text_press: on_accent.clone(),
            text_toggle: on_accent.clone(),
        }
    };
    vec![
        section("PanelButtonCommand", None, "button", false),
        section(
            "PanelButtonTool",
            Some("PanelButtonCommand"),
            "button",
            false,
        ),
        section("ToolbarButton", Some("PanelButtonCommand"), "button", false),
        section(
            "DropDownButton",
            Some("PanelButtonCommand"),
            "button",
            false,
        ),
        section("ToolboxTab", Some("PanelButtonCommand"), "button", false),
        section("ComboBox", Some("PanelButtonCommand"), "button", false),
        section("LineEdit", None, "lineedit", false),
        section("Tab", None, "tab", false),
        section("TabFrame", None, "tabframe", false),
        section("Menu", None, "menu", false),
        section("MenuBar", None, "menubar", false),
        section("Toolbar", None, "menubar", false),
        section("MenuItem", None, "menuitem", true),
        section("MenuBarItem", None, "menuitem", true),
        section("ToolTip", None, "tooltip", false),
        section("ScrollbarSlider", None, "scrollbarslider", false),
        section("ScrollbarGroove", None, "scrollbargroove", false),
        section("Slider", None, "slider", false),
        section("SliderCursor", None, "slidercursor", false),
        section("Progressbar", None, "progress", false),
        section("ProgressbarContents", None, "progress-pattern", true),
        section("ItemView", None, "itemview", false),
        section("HeaderSection", None, "header", false),
        section("GroupBox", None, "tabframe", false),
    ]
}

fn fill_for(element: &str, state: &str, colors: &ModeColors, derived: &DerivedColors) -> Fill {
    let highlight = colors.glass_highlight;
    let border = derived.border;
    let glossy = |base: Color, edge: Color| Fill {
        top: highlight.over(base),
        bottom: base,
        border: edge,
    };
    let accent = glossy(
        colors.accent_cyan.mix(colors.accent_blue, 0.35),
        colors.accent_cyan,
    );
    let transparent = Fill::flat(
        derived.window.with_alpha(0.0),
        derived.window.with_alpha(0.0),
    );
    let normal = match element {
        "button" | "header" => glossy(derived.button, border),
        "lineedit" | "tabframe" | "slider" | "progress" => Fill::flat(derived.view, border),
        "tab" => Fill::flat(derived.window.with_alpha(0.6), border.with_alpha(0.5)),
        "menu" => Fill::flat(derived.view.with_alpha(0.94), border),
        "menubar" => Fill::flat(derived.view_alt, derived.view_alt),
        "tooltip" => Fill::flat(derived.view, colors.accent_cyan),
        "scrollbarslider" => Fill::flat(colors.accent_cyan.mix(derived.window, 0.45), border),
        "scrollbargroove" => Fill::flat(
            derived.window.with_alpha(0.3),
            derived.window.with_alpha(0.0),
        ),
        "slidercursor" | "progress-pattern" => accent,
        "menuitem" | "itemview" | "focus" => transparent,
        _ => glossy(derived.button, border),
    };
    match (element, state) {
        ("focus", _) => Fill::flat(derived.window.with_alpha(0.0), colors.accent_cyan),
        (_, "disabled") => normal.faded(0.5),
        ("lineedit", "focused") => Fill::flat(derived.view, colors.accent_cyan),
        ("itemview", "focused") => Fill::flat(
            colors.accent_cyan.with_alpha(0.22),
            colors.accent_cyan.with_alpha(0.4),
        ),
        ("itemview", "pressed" | "toggled") => {
            Fill::flat(colors.accent_blue.with_alpha(0.5), colors.accent_cyan)
        }
        ("menuitem", "focused" | "pressed" | "toggled") => accent,
        ("tab", "toggled") => accent,
        ("tab", "focused") => glossy(derived.button, border),
        ("scrollbarslider", "focused") => Fill::flat(colors.accent_cyan, colors.accent_cyan),
        ("scrollbarslider", "pressed") => Fill::flat(colors.accent_blue, colors.accent_cyan),
        ("button" | "header" | "slidercursor", "focused") => glossy(
            colors.accent_cyan.mix(derived.button, 0.55),
            colors.accent_cyan,
        ),
        ("button" | "header" | "slidercursor", "pressed") => {
            glossy(colors.accent_blue, colors.accent_cyan)
        }
        ("button" | "header", "toggled") => accent,
        _ => normal,
    }
}

fn paint(color: Color) -> String {
    format!(
        "fill=\"{}\" fill-opacity=\"{:.3}\"",
        color.hex(),
        color.alpha.clamp(0.0, 1.0)
    )
}

fn write_gradient(svg: &mut String, id: &str, fill: Fill) {
    let middle = fill.top.mix(fill.bottom, 0.65);
    let _ = write!(
        svg,
        "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
<stop offset=\"0\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>\
<stop offset=\"0.5\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>\
<stop offset=\"1\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>\
</linearGradient>",
        fill.top.hex(),
        fill.top.alpha,
        middle.hex(),
        middle.alpha,
        fill.bottom.hex(),
        fill.bottom.alpha
    );
}

fn write_nine_slice(
    svg: &mut String,
    id: &str,
    x: f32,
    y: f32,
    frame: f32,
    fill: Fill,
    gradient: &str,
) {
    let inner = INTERIOR_SIZE;
    let width = inner + frame * 2.0;
    let height = width;
    let radius = frame;
    let inset = (radius - 1.0).max(0.0);
    let border = paint(fill.border);
    let top = paint(fill.top);
    let bottom = paint(fill.bottom);
    let right_edge = x + width;
    let bottom_edge = y + height;
    let inner_right = x + frame + inner;
    let inner_bottom = y + frame + inner;
    let gradient_fill = format!("fill=\"url(#{gradient})\"");

    let _ = write!(
        svg,
        "<rect id=\"{id}\" x=\"{}\" y=\"{}\" width=\"{inner}\" height=\"{inner}\" {gradient_fill}/>",
        x + frame,
        y + frame
    );

    let _ = write!(
        svg,
        "<g id=\"{id}-topleft\"><path d=\"M{x},{} V{} A{radius},{radius} 0 0 1 {},{y} H{} V{} Z\" {border}/>\
<path d=\"M{},{} V{} A{inset},{inset} 0 0 1 {},{} H{} V{} Z\" {top}/></g>",
        y + frame,
        y + radius,
        x + radius,
        x + frame,
        y + frame,
        x + 1.0,
        y + frame,
        y + radius,
        x + radius,
        y + 1.0,
        x + frame,
        y + frame
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-top\"><rect x=\"{}\" y=\"{y}\" width=\"{inner}\" height=\"1\" {border}/>\
<rect x=\"{}\" y=\"{}\" width=\"{inner}\" height=\"{}\" {top}/></g>",
        x + frame,
        x + frame,
        y + 1.0,
        frame - 1.0
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-topright\"><path d=\"M{inner_right},{y} H{} A{radius},{radius} 0 0 1 {right_edge},{} V{} H{inner_right} Z\" {border}/>\
<path d=\"M{inner_right},{} H{} A{inset},{inset} 0 0 1 {},{} V{} H{inner_right} Z\" {top}/></g>",
        right_edge - radius,
        y + radius,
        y + frame,
        y + 1.0,
        right_edge - radius,
        right_edge - 1.0,
        y + radius,
        y + frame
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-left\"><rect x=\"{x}\" y=\"{}\" width=\"1\" height=\"{inner}\" {border}/>\
<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{inner}\" {gradient_fill}/></g>",
        y + frame,
        x + 1.0,
        y + frame,
        frame - 1.0
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-right\"><rect x=\"{}\" y=\"{}\" width=\"1\" height=\"{inner}\" {border}/>\
<rect x=\"{inner_right}\" y=\"{}\" width=\"{}\" height=\"{inner}\" {gradient_fill}/></g>",
        right_edge - 1.0,
        y + frame,
        y + frame,
        frame - 1.0
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-bottomleft\"><path d=\"M{x},{inner_bottom} H{} V{bottom_edge} H{} A{radius},{radius} 0 0 1 {x},{} Z\" {border}/>\
<path d=\"M{},{inner_bottom} H{} V{} H{} A{inset},{inset} 0 0 1 {},{} Z\" {bottom}/></g>",
        x + frame,
        x + radius,
        bottom_edge - radius,
        x + 1.0,
        x + frame,
        bottom_edge - 1.0,
        x + radius,
        x + 1.0,
        bottom_edge - radius
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-bottom\"><rect x=\"{}\" y=\"{inner_bottom}\" width=\"{inner}\" height=\"{}\" {bottom}/>\
<rect x=\"{}\" y=\"{}\" width=\"{inner}\" height=\"1\" {border}/></g>",
        x + frame,
        frame - 1.0,
        x + frame,
        bottom_edge - 1.0
    );
    let _ = write!(
        svg,
        "<g id=\"{id}-bottomright\"><path d=\"M{inner_right},{inner_bottom} H{right_edge} V{} A{radius},{radius} 0 0 1 {},{bottom_edge} H{inner_right} Z\" {border}/>\
<path d=\"M{inner_right},{inner_bottom} H{} V{} A{inset},{inset} 0 0 1 {},{} H{inner_right} Z\" {bottom}/></g>",
        bottom_edge - radius,
        right_edge - radius,
        right_edge - 1.0,
        bottom_edge - radius,
        right_edge - radius,
        bottom_edge - 1.0
    );
}

fn write_round_interior(svg: &mut String, id: &str, x: f32, y: f32, fill: Fill, gradient: &str) {
    let radius = INTERIOR_SIZE / 2.0;
    let _ = write!(
        svg,
        "<g id=\"{id}\"><circle cx=\"{}\" cy=\"{}\" r=\"{radius}\" {}/>\
<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"url(#{gradient})\"/></g>",
        x + radius,
        y + radius,
        paint(fill.border),
        x + radius,
        y + radius,
        radius - 1.0
    );
}

fn write_indicators(svg: &mut String, colors: &ModeColors, derived: &DerivedColors, origin_y: f32) {
    let size = 16.0;
    let mut x = 0.0;
    for kind in ["checkbox", "radio"] {
        for is_checked in [false, true] {
            for state in ["normal", "focused", "pressed", "disabled"] {
                let id = if is_checked {
                    format!("{kind}-checked-{state}")
                } else {
                    format!("{kind}-{state}")
                };
                let alpha = if state == "disabled" { 0.5 } else { 1.0 };
                let edge = if state == "normal" {
                    derived.border
                } else {
                    colors.accent_cyan
                };
                let body = if is_checked {
                    colors.accent_blue
                } else {
                    derived.view
                };
                let border = paint(edge.with_alpha(alpha));
                let fill = paint(body.with_alpha(alpha));
                let mark = paint(colors.on_accent.with_alpha(alpha));
                let _ = write!(svg, "<g id=\"{id}\">");
                if kind == "checkbox" {
                    let _ = write!(
                        svg,
                        "<rect x=\"{x}\" y=\"{origin_y}\" width=\"{size}\" height=\"{size}\" rx=\"4\" {border}/>\
<rect x=\"{}\" y=\"{}\" width=\"14\" height=\"14\" rx=\"3\" {fill}/>",
                        x + 1.0,
                        origin_y + 1.0
                    );
                    if is_checked {
                        let _ = write!(
                            svg,
                            "<path d=\"M{},{} L{},{} L{},{} L{},{} L{},{} L{},{} Z\" {mark}/>",
                            x + 3.5,
                            origin_y + 8.0,
                            x + 6.5,
                            origin_y + 11.5,
                            x + 12.5,
                            origin_y + 4.0,
                            x + 13.5,
                            origin_y + 5.0,
                            x + 6.5,
                            origin_y + 13.5,
                            x + 2.5,
                            origin_y + 9.0
                        );
                    }
                } else {
                    let center_x = x + size / 2.0;
                    let center_y = origin_y + size / 2.0;
                    let _ = write!(
                        svg,
                        "<circle cx=\"{center_x}\" cy=\"{center_y}\" r=\"8\" {border}/>\
<circle cx=\"{center_x}\" cy=\"{center_y}\" r=\"7\" {fill}/>"
                    );
                    if is_checked {
                        let _ = write!(
                            svg,
                            "<circle cx=\"{center_x}\" cy=\"{center_y}\" r=\"3\" {mark}/>"
                        );
                    }
                }
                svg.push_str("</g>");
                x += size + CELL_SPACING;
            }
        }
    }
}

pub fn kvantum_svg(colors: &ModeColors, derived: &DerivedColors) -> String {
    let mut definitions = String::new();
    let mut body = String::new();
    let cell = INTERIOR_SIZE + 16.0 + CELL_SPACING;
    let mut index = 0usize;
    for spec in &ELEMENTS {
        for state in STATES {
            let fill = fill_for(spec.element, state, colors, derived);
            let id = format!("{}-{state}", spec.element);
            let gradient = format!("gradient-{id}");
            write_gradient(&mut definitions, &gradient, fill);
            let x = (index % COLUMNS) as f32 * cell;
            let y = (index / COLUMNS) as f32 * cell;
            if spec.frame == 0 {
                write_round_interior(&mut body, &id, x, y, fill, &gradient);
            } else {
                write_nine_slice(&mut body, &id, x, y, spec.frame as f32, fill, &gradient);
            }
            index += 1;
        }
    }
    let indicator_y = (index.div_ceil(COLUMNS)) as f32 * cell;
    write_indicators(&mut body, colors, derived, indicator_y);
    let width = COLUMNS as f32 * cell;
    let height = indicator_y + 32.0;
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\
<defs>{definitions}</defs>{body}</svg>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use winrice_core::{Mode, Palette};

    #[test]
    fn svg_contains_every_frame_piece_and_indicator() {
        let palette = Palette::parse(include_str!("../../../palette.toml")).unwrap();
        let derived = DerivedColors::from_palette(&palette.dark, Mode::Dark);
        let svg = kvantum_svg(&palette.dark, &derived);
        for piece in [
            "",
            "-top",
            "-bottom",
            "-left",
            "-right",
            "-topleft",
            "-topright",
            "-bottomleft",
            "-bottomright",
        ] {
            assert!(
                svg.contains(&format!("id=\"button-normal{piece}\"")),
                "{piece}"
            );
        }
        assert!(svg.contains("id=\"slidercursor-pressed\""));
        assert!(svg.contains("id=\"checkbox-checked-focused\""));
        assert!(svg.contains("id=\"radio-disabled\""));
        assert!(!svg.contains("NaN"));
    }
}
