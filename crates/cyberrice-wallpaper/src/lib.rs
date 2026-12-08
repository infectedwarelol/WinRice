use std::f64::consts::TAU;
use std::fmt::Write as _;

use cyberrice_core::{Color, Mode, ModeColors, Palette};

pub const WALLPAPERS_PER_MODE: usize = 4;
pub const ROTATION_SECONDS: u64 = 30 * 60;
const WIDTH: f64 = 1920.0;
const HEIGHT: f64 = 1080.0;
const CALM_ZONE: (f64, f64, f64, f64) = (520.0, 220.0, 1400.0, 860.0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wallpaper {
    pub mode: Mode,
    pub index: usize,
    pub svg: String,
}

impl Wallpaper {
    pub fn file_name(&self) -> String {
        file_name(self.mode, self.index)
    }
}

pub fn file_name(mode: Mode, index: usize) -> String {
    format!("cyberrice-{}-{}.svg", mode.name(), index + 1)
}

pub fn rotation_index(unix_seconds: u64) -> usize {
    ((unix_seconds / ROTATION_SECONDS) % WALLPAPERS_PER_MODE as u64) as usize
}

struct SeededRandom(u64);

impl SeededRandom {
    fn new(seed: u64) -> Self {
        SeededRandom(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn next_unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let value = self.0.wrapping_mul(0x2545_f491_4f6c_dd1d);
        (value >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.next_unit()
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        let index = ((self.next_unit() * items.len() as f64) as usize).min(items.len() - 1);
        items[index]
    }
}

fn stop(svg: &mut String, offset: f64, color: Color, opacity: f64) {
    let _ = write!(
        svg,
        "<stop offset=\"{offset:.3}\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
        color.hex(),
        (f64::from(color.alpha) * opacity).clamp(0.0, 1.0)
    );
}

fn open_svg(svg: &mut String) {
    let _ = write!(
        svg,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3840\" height=\"2160\" viewBox=\"0 0 {WIDTH} {HEIGHT}\" preserveAspectRatio=\"xMidYMid slice\">"
    );
}

fn is_in_calm_zone(x: f64, y: f64, margin: f64) -> bool {
    let (left, top, right, bottom) = CALM_ZONE;
    x > left - margin && x < right + margin && y > top - margin && y < bottom + margin
}

fn dark_wallpaper(colors: &ModeColors, seed: u64) -> String {
    let mut random = SeededRandom::new(seed);
    let center_x = WIDTH / 2.0 + random.range(-220.0, 220.0);
    let center_y = HEIGHT * random.range(0.48, 0.62);
    let swirl = random.pick(&[-1.0, 1.0]) * random.range(0.35, 0.9);
    let streak_count = 34 + (seed % 3) as usize * 6;
    let glow = colors.accent_blue.mix(colors.background, 0.82);
    let streak_colors = [
        colors.accent_cyan,
        colors.accent_blue,
        colors.accent_lavender,
    ];

    let mut svg = String::new();
    open_svg(&mut svg);
    svg.push_str("<defs>");
    let _ = write!(
        svg,
        "<radialGradient id=\"base\" cx=\"{:.3}\" cy=\"{:.3}\" r=\"0.75\">",
        center_x / WIDTH,
        center_y / HEIGHT
    );
    stop(&mut svg, 0.0, glow, 1.0);
    stop(&mut svg, 0.55, colors.background, 1.0);
    stop(&mut svg, 1.0, colors.background, 1.0);
    svg.push_str("</radialGradient>");
    let _ = write!(
        svg,
        "<radialGradient id=\"dim\" cx=\"{:.3}\" cy=\"{:.3}\" r=\"0.32\">",
        center_x / WIDTH,
        center_y / HEIGHT
    );
    stop(&mut svg, 0.0, colors.background, 0.85);
    stop(&mut svg, 1.0, colors.background, 0.0);
    svg.push_str("</radialGradient>");
    for (index, color) in streak_colors.iter().enumerate() {
        let _ = write!(
            svg,
            "<linearGradient id=\"streak{index}\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">"
        );
        stop(&mut svg, 0.0, *color, 0.0);
        stop(&mut svg, 0.35, *color, 0.9);
        stop(&mut svg, 1.0, *color, 0.0);
        svg.push_str("</linearGradient>");
    }
    svg.push_str("<filter id=\"blur\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"7\"/></filter>");
    svg.push_str("<filter id=\"soft\"><feGaussianBlur stdDeviation=\"1.2\"/></filter>");
    svg.push_str("</defs>");
    let _ = write!(
        svg,
        "<rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"url(#base)\"/>"
    );

    let base_angle = random.range(0.0, TAU);
    for index in 0..streak_count {
        let angle =
            base_angle + TAU * index as f64 / streak_count as f64 + random.range(-0.08, 0.08);
        let start_radius = random.range(110.0, 260.0);
        let end_radius = random.range(1100.0, 1500.0);
        let bend = swirl * random.range(0.6, 1.2);
        let start = (
            center_x + angle.cos() * start_radius,
            center_y + angle.sin() * start_radius,
        );
        let control_angle = angle + bend * 0.5;
        let control_radius = (start_radius + end_radius) * 0.45;
        let control = (
            center_x + control_angle.cos() * control_radius,
            center_y + control_angle.sin() * control_radius,
        );
        let end_angle = angle + bend;
        let end = (
            center_x + end_angle.cos() * end_radius,
            center_y + end_angle.sin() * end_radius,
        );
        let gradient = random.pick(&[0usize, 0, 1, 1, 2]);
        let is_glow = index % 5 == 0;
        let width = if is_glow {
            random.range(8.0, 18.0)
        } else {
            random.range(0.8, 3.2)
        };
        let opacity = if is_glow {
            random.range(0.10, 0.22)
        } else {
            random.range(0.12, 0.42)
        };
        let filter = if is_glow { "url(#blur)" } else { "url(#soft)" };
        let _ = write!(
            svg,
            "<path d=\"M{:.1},{:.1} Q{:.1},{:.1} {:.1},{:.1}\" fill=\"none\" stroke=\"url(#streak{gradient})\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\" opacity=\"{opacity:.3}\" filter=\"{filter}\"/>",
            start.0, start.1, control.0, control.1, end.0, end.1
        );
    }

    for _ in 0..90 {
        let x = random.range(0.0, WIDTH);
        let y = random.range(0.0, HEIGHT);
        if is_in_calm_zone(x, y, 0.0) {
            continue;
        }
        let _ = write!(
            svg,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{:.2}\" fill=\"{}\" opacity=\"{:.3}\"/>",
            random.range(0.5, 1.6),
            colors.text.hex(),
            random.range(0.05, 0.3)
        );
    }
    let _ = write!(
        svg,
        "<rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"url(#dim)\"/>"
    );
    svg.push_str("</svg>\n");
    svg
}

fn write_bubble(svg: &mut String, colors: &ModeColors, x: f64, y: f64, radius: f64) {
    let _ = write!(
        svg,
        "<g><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{radius:.1}\" fill=\"url(#bubble)\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"{:.2}\"/>\
<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{}\" opacity=\"0.75\" transform=\"rotate(-35 {:.1} {:.1})\"/></g>",
        colors.on_accent.hex(),
        (radius * 0.05).max(0.8),
        x - radius * 0.38,
        y - radius * 0.42,
        radius * 0.32,
        radius * 0.16,
        colors.on_accent.hex(),
        x - radius * 0.38,
        y - radius * 0.42
    );
}

fn light_wallpaper(colors: &ModeColors, seed: u64) -> String {
    let mut random = SeededRandom::new(seed.wrapping_add(101));
    let surface = colors.background.mix(colors.on_accent, 0.55);
    let deep = colors.accent_blue.mix(colors.text, 0.35);
    let middle = colors.background.mix(colors.accent_blue, 0.35);

    let mut svg = String::new();
    open_svg(&mut svg);
    svg.push_str("<defs><linearGradient id=\"water\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">");
    stop(&mut svg, 0.0, surface, 1.0);
    stop(&mut svg, 0.28, colors.background, 1.0);
    stop(&mut svg, 0.65, middle, 1.0);
    stop(&mut svg, 1.0, deep, 1.0);
    svg.push_str(
        "</linearGradient><linearGradient id=\"ray\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">",
    );
    stop(&mut svg, 0.0, colors.on_accent, 0.55);
    stop(&mut svg, 1.0, colors.on_accent, 0.0);
    svg.push_str("</linearGradient><radialGradient id=\"bubble\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\">");
    stop(&mut svg, 0.0, colors.on_accent, 0.02);
    stop(&mut svg, 0.75, colors.accent_cyan, 0.12);
    stop(&mut svg, 1.0, colors.on_accent, 0.6);
    svg.push_str("</radialGradient><radialGradient id=\"calm\" cx=\"0.5\" cy=\"0.52\" r=\"0.38\">");
    stop(&mut svg, 0.0, colors.background, 0.35);
    stop(&mut svg, 1.0, colors.background, 0.0);
    svg.push_str("</radialGradient>");
    svg.push_str("<filter id=\"rayblur\" x=\"-30%\" y=\"-10%\" width=\"160%\" height=\"120%\"><feGaussianBlur stdDeviation=\"14\"/></filter>");
    svg.push_str("<filter id=\"shimmer\"><feGaussianBlur stdDeviation=\"1.5\"/></filter>");
    svg.push_str("</defs>");
    let _ = write!(
        svg,
        "<rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"url(#water)\"/>"
    );

    let ray_count = 7 + (seed % 3) as usize * 2;
    let lean = random.range(-0.35, 0.35);
    for _ in 0..ray_count {
        let top_x = random.range(-100.0, WIDTH + 100.0);
        let top_width = random.range(30.0, 110.0);
        let length = random.range(650.0, 1100.0);
        let bottom_x = top_x + lean * length;
        let bottom_width = top_width * random.range(2.2, 3.6);
        let _ = write!(
            svg,
            "<polygon points=\"{:.1},-10 {:.1},-10 {:.1},{length:.1} {:.1},{length:.1}\" fill=\"url(#ray)\" opacity=\"{:.3}\" filter=\"url(#rayblur)\"/>",
            top_x,
            top_x + top_width,
            bottom_x + bottom_width,
            bottom_x,
            random.range(0.35, 0.7)
        );
    }

    for row in 0..5 {
        let base_y = 18.0 + row as f64 * 34.0 + random.range(-6.0, 6.0);
        let mut path = format!("M-20,{base_y:.1}");
        let mut x = -20.0;
        while x < WIDTH + 40.0 {
            let step = random.range(50.0, 110.0);
            let crest = base_y + random.range(-14.0, 14.0);
            let _ = write!(
                path,
                " Q{:.1},{crest:.1} {:.1},{base_y:.1}",
                x + step / 2.0,
                x + step
            );
            x += step;
        }
        let _ = write!(
            svg,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\" opacity=\"{:.3}\" filter=\"url(#shimmer)\"/>",
            colors.on_accent.hex(),
            random.range(1.0, 2.6),
            0.32 - row as f64 * 0.05
        );
    }

    for _ in 0..140 {
        let x = random.range(0.0, WIDTH);
        let y = random.range(0.0, 260.0);
        let _ = write!(
            svg,
            "<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.2\" opacity=\"{:.3}\" transform=\"rotate({:.1} {x:.1} {y:.1})\"/>",
            random.range(12.0, 40.0),
            random.range(5.0, 14.0),
            colors.on_accent.hex(),
            random.range(0.05, 0.18),
            random.range(-25.0, 25.0)
        );
    }

    let bubble_target = 26 + (seed % 4) as usize * 6;
    let mut placed = 0;
    let mut attempts = 0;
    while placed < bubble_target && attempts < 2_000 {
        attempts += 1;
        let radius = if random.next_unit() < 0.12 {
            random.range(34.0, 70.0)
        } else {
            random.range(4.0, 22.0)
        };
        let x = random.range(radius, WIDTH - radius);
        let y = random.range(HEIGHT * 0.25, HEIGHT - radius);
        if is_in_calm_zone(x, y, radius + 20.0) {
            continue;
        }
        write_bubble(&mut svg, colors, x, y, radius);
        placed += 1;
    }

    let _ = write!(
        svg,
        "<rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"url(#calm)\"/>"
    );
    svg.push_str("</svg>\n");
    svg
}

pub fn generate_wallpapers(palette: &Palette) -> Vec<Wallpaper> {
    let mut wallpapers = Vec::with_capacity(WALLPAPERS_PER_MODE * 2);
    for mode in Mode::ALL {
        let colors = palette.colors(mode);
        for index in 0..WALLPAPERS_PER_MODE {
            let seed = index as u64 + 1;
            let svg = match mode {
                Mode::Dark => dark_wallpaper(colors, seed),
                Mode::Light => light_wallpaper(colors, seed),
            };
            wallpapers.push(Wallpaper { mode, index, svg });
        }
    }
    wallpapers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::parse(include_str!("../../../palette.toml")).unwrap()
    }

    #[test]
    fn generates_four_distinct_wallpapers_per_mode() {
        let wallpapers = generate_wallpapers(&palette());
        assert_eq!(wallpapers.len(), WALLPAPERS_PER_MODE * 2);
        for mode in Mode::ALL {
            let set: Vec<&Wallpaper> = wallpapers
                .iter()
                .filter(|wallpaper| wallpaper.mode == mode)
                .collect();
            assert_eq!(set.len(), WALLPAPERS_PER_MODE);
            for (index, wallpaper) in set.iter().enumerate() {
                assert!(wallpaper.svg.starts_with("<?xml"));
                assert!(wallpaper.svg.trim_end().ends_with("</svg>"));
                assert!(!wallpaper.svg.contains("NaN") && !wallpaper.svg.contains("inf"));
                for other in &set[index + 1..] {
                    assert_ne!(wallpaper.svg, other.svg);
                }
            }
        }
    }

    #[test]
    fn generation_is_deterministic() {
        assert_eq!(
            generate_wallpapers(&palette()),
            generate_wallpapers(&palette())
        );
    }

    #[test]
    fn rotates_every_thirty_minutes() {
        assert_eq!(rotation_index(0), 0);
        assert_eq!(rotation_index(ROTATION_SECONDS - 1), 0);
        assert_eq!(rotation_index(ROTATION_SECONDS), 1);
        assert_eq!(rotation_index(ROTATION_SECONDS * 4), 0);
        assert_eq!(file_name(Mode::Light, 0), "cyberrice-light-1.svg");
    }

    #[test]
    fn uses_only_palette_colors() {
        let palette = palette();
        let svg = &generate_wallpapers(&palette)[0].svg;
        assert!(svg.contains(&palette.dark.accent_cyan.hex()));
    }
}
