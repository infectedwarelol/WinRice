use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use cyberrice_core::{Color, ModeColors};

pub const THEME_NAME: &str = "CyberRice-Cursor";
pub const NOMINAL_SIZES: [u32; 4] = [20, 24, 32, 48];
const SUPERSAMPLING: u32 = 4;
const XCURSOR_IMAGE_TYPE: u32 = 0xfffd_0002;
const XCURSOR_IMAGE_VERSION: u32 = 1;
const XCURSOR_FILE_VERSION: u32 = 0x0001_0000;
const ANIMATION_FRAMES: u32 = 8;
const ANIMATION_DELAY_MS: u32 = 70;

type Point = (f32, f32);

#[derive(Debug, Clone)]
enum Shape {
    Polygon(Vec<Point>),
    Circle {
        center: Point,
        radius: f32,
    },
    Capsule {
        from: Point,
        to: Point,
        radius: f32,
    },
    Ring {
        center: Point,
        outer: f32,
        inner: f32,
    },
}

fn distance_to_segment(point: Point, from: Point, to: Point) -> f32 {
    let segment = (to.0 - from.0, to.1 - from.1);
    let offset = (point.0 - from.0, point.1 - from.1);
    let length_squared = segment.0 * segment.0 + segment.1 * segment.1;
    let progress = if length_squared == 0.0 {
        0.0
    } else {
        ((offset.0 * segment.0 + offset.1 * segment.1) / length_squared).clamp(0.0, 1.0)
    };
    let closest = (from.0 + segment.0 * progress, from.1 + segment.1 * progress);
    ((point.0 - closest.0).powi(2) + (point.1 - closest.1).powi(2)).sqrt()
}

impl Shape {
    fn signed_distance(&self, point: Point) -> f32 {
        match self {
            Shape::Circle { center, radius } => {
                ((point.0 - center.0).powi(2) + (point.1 - center.1).powi(2)).sqrt() - radius
            }
            Shape::Capsule { from, to, radius } => distance_to_segment(point, *from, *to) - radius,
            Shape::Ring {
                center,
                outer,
                inner,
            } => {
                let distance = ((point.0 - center.0).powi(2) + (point.1 - center.1).powi(2)).sqrt();
                (distance - (outer + inner) / 2.0).abs() - (outer - inner) / 2.0
            }
            Shape::Polygon(vertices) => {
                let mut nearest = f32::MAX;
                let mut is_inside = false;
                for index in 0..vertices.len() {
                    let current = vertices[index];
                    let previous = vertices[(index + vertices.len() - 1) % vertices.len()];
                    nearest = nearest.min(distance_to_segment(point, previous, current));
                    let crosses = (current.1 > point.1) != (previous.1 > point.1)
                        && point.0
                            < (previous.0 - current.0) * (point.1 - current.1)
                                / (previous.1 - current.1)
                                + current.0;
                    if crosses {
                        is_inside = !is_inside;
                    }
                }
                if is_inside { -nearest } else { nearest }
            }
        }
    }

    fn rotated(&self, angle: f32) -> Shape {
        let rotate = |point: Point| {
            let (sine, cosine) = angle.sin_cos();
            let (x, y) = (point.0 - 0.5, point.1 - 0.5);
            (0.5 + x * cosine - y * sine, 0.5 + x * sine + y * cosine)
        };
        match self {
            Shape::Polygon(vertices) => {
                Shape::Polygon(vertices.iter().copied().map(rotate).collect())
            }
            Shape::Circle { center, radius } => Shape::Circle {
                center: rotate(*center),
                radius: *radius,
            },
            Shape::Capsule { from, to, radius } => Shape::Capsule {
                from: rotate(*from),
                to: rotate(*to),
                radius: *radius,
            },
            Shape::Ring {
                center,
                outer,
                inner,
            } => Shape::Ring {
                center: rotate(*center),
                outer: *outer,
                inner: *inner,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Paint {
    Gloss,
    Spinner { phase: f32, center: Point },
}

#[derive(Debug, Clone)]
struct Layer {
    shapes: Vec<Shape>,
    paint: Paint,
}

impl Layer {
    fn gloss(shapes: Vec<Shape>) -> Self {
        Layer {
            shapes,
            paint: Paint::Gloss,
        }
    }

    fn distance(&self, point: Point) -> f32 {
        self.shapes
            .iter()
            .map(|shape| shape.signed_distance(point))
            .fold(f32::MAX, f32::min)
    }
}

#[derive(Debug, Clone)]
struct CursorDesign {
    layers: Vec<Layer>,
    hotspot: Point,
}

struct CursorPalette {
    top: Color,
    bottom: Color,
    gloss: Color,
    outline: Color,
    rim: Color,
}

struct CursorImage {
    nominal_size: u32,
    width: u32,
    height: u32,
    hotspot_x: u32,
    hotspot_y: u32,
    delay_ms: u32,
    pixels: Vec<u32>,
}

fn arrow_shape() -> Shape {
    Shape::Polygon(vec![
        (0.14, 0.06),
        (0.14, 0.80),
        (0.31, 0.64),
        (0.43, 0.91),
        (0.55, 0.86),
        (0.43, 0.60),
        (0.66, 0.60),
    ])
}

fn arrow() -> CursorDesign {
    CursorDesign {
        layers: vec![Layer::gloss(vec![arrow_shape()])],
        hotspot: (0.14, 0.06),
    }
}

fn arrow_with_badge(badge: Vec<Shape>) -> CursorDesign {
    CursorDesign {
        layers: vec![Layer::gloss(vec![arrow_shape()]), Layer::gloss(badge)],
        hotspot: (0.14, 0.06),
    }
}

fn plus_badge() -> Vec<Shape> {
    vec![
        Shape::Capsule {
            from: (0.68, 0.80),
            to: (0.90, 0.80),
            radius: 0.035,
        },
        Shape::Capsule {
            from: (0.79, 0.69),
            to: (0.79, 0.91),
            radius: 0.035,
        },
    ]
}

fn pointing_hand() -> CursorDesign {
    CursorDesign {
        layers: vec![Layer::gloss(vec![
            Shape::Capsule {
                from: (0.40, 0.12),
                to: (0.40, 0.52),
                radius: 0.08,
            },
            Shape::Capsule {
                from: (0.56, 0.44),
                to: (0.56, 0.56),
                radius: 0.075,
            },
            Shape::Capsule {
                from: (0.70, 0.48),
                to: (0.70, 0.60),
                radius: 0.07,
            },
            Shape::Capsule {
                from: (0.22, 0.56),
                to: (0.32, 0.70),
                radius: 0.07,
            },
            Shape::Circle {
                center: (0.52, 0.70),
                radius: 0.22,
            },
        ])],
        hotspot: (0.40, 0.04),
    }
}

fn open_hand(is_closed: bool) -> CursorDesign {
    let finger_top = if is_closed { 0.42 } else { 0.18 };
    CursorDesign {
        layers: vec![Layer::gloss(vec![
            Shape::Capsule {
                from: (0.30, finger_top + 0.08),
                to: (0.33, 0.55),
                radius: 0.065,
            },
            Shape::Capsule {
                from: (0.44, finger_top),
                to: (0.45, 0.52),
                radius: 0.07,
            },
            Shape::Capsule {
                from: (0.58, finger_top + 0.02),
                to: (0.58, 0.52),
                radius: 0.07,
            },
            Shape::Capsule {
                from: (0.71, finger_top + 0.10),
                to: (0.70, 0.56),
                radius: 0.06,
            },
            Shape::Capsule {
                from: (0.16, 0.52),
                to: (0.27, 0.66),
                radius: 0.065,
            },
            Shape::Circle {
                center: (0.50, 0.68),
                radius: 0.22,
            },
        ])],
        hotspot: (0.5, 0.5),
    }
}

fn text_beam(is_vertical: bool) -> CursorDesign {
    let shapes = vec![
        Shape::Capsule {
            from: (0.5, 0.18),
            to: (0.5, 0.82),
            radius: 0.045,
        },
        Shape::Capsule {
            from: (0.36, 0.15),
            to: (0.64, 0.15),
            radius: 0.04,
        },
        Shape::Capsule {
            from: (0.36, 0.85),
            to: (0.64, 0.85),
            radius: 0.04,
        },
    ];
    let shapes = if is_vertical {
        shapes
            .iter()
            .map(|shape| shape.rotated(FRAC_PI_2))
            .collect()
    } else {
        shapes
    };
    CursorDesign {
        layers: vec![Layer::gloss(shapes)],
        hotspot: (0.5, 0.5),
    }
}

fn double_arrow(angle: f32) -> CursorDesign {
    let shapes = [
        Shape::Polygon(vec![(0.06, 0.5), (0.30, 0.28), (0.30, 0.72)]),
        Shape::Polygon(vec![(0.94, 0.5), (0.70, 0.28), (0.70, 0.72)]),
        Shape::Capsule {
            from: (0.26, 0.5),
            to: (0.74, 0.5),
            radius: 0.07,
        },
    ];
    CursorDesign {
        layers: vec![Layer::gloss(
            shapes.iter().map(|shape| shape.rotated(angle)).collect(),
        )],
        hotspot: (0.5, 0.5),
    }
}

fn four_way_arrow() -> CursorDesign {
    let mut shapes = Vec::new();
    for quarter in 0..4 {
        let angle = quarter as f32 * FRAC_PI_2;
        shapes.push(Shape::Polygon(vec![(0.04, 0.5), (0.22, 0.34), (0.22, 0.66)]).rotated(angle));
        shapes.push(
            Shape::Capsule {
                from: (0.18, 0.5),
                to: (0.5, 0.5),
                radius: 0.055,
            }
            .rotated(angle),
        );
    }
    CursorDesign {
        layers: vec![Layer::gloss(shapes)],
        hotspot: (0.5, 0.5),
    }
}

fn crosshair(is_thick: bool) -> CursorDesign {
    let radius = if is_thick { 0.07 } else { 0.035 };
    CursorDesign {
        layers: vec![Layer::gloss(vec![
            Shape::Capsule {
                from: (0.5, 0.08),
                to: (0.5, 0.92),
                radius,
            },
            Shape::Capsule {
                from: (0.08, 0.5),
                to: (0.92, 0.5),
                radius,
            },
            Shape::Ring {
                center: (0.5, 0.5),
                outer: 0.2,
                inner: 0.14,
            },
        ])],
        hotspot: (0.5, 0.5),
    }
}

fn not_allowed() -> CursorDesign {
    CursorDesign {
        layers: vec![Layer::gloss(vec![
            Shape::Ring {
                center: (0.5, 0.5),
                outer: 0.38,
                inner: 0.27,
            },
            Shape::Capsule {
                from: (0.30, 0.30),
                to: (0.70, 0.70),
                radius: 0.055,
            },
        ])],
        hotspot: (0.5, 0.5),
    }
}

fn magnifier(has_plus: bool) -> CursorDesign {
    let mut shapes = vec![
        Shape::Ring {
            center: (0.42, 0.42),
            outer: 0.30,
            inner: 0.22,
        },
        Shape::Capsule {
            from: (0.64, 0.64),
            to: (0.88, 0.88),
            radius: 0.07,
        },
        Shape::Capsule {
            from: (0.30, 0.42),
            to: (0.54, 0.42),
            radius: 0.035,
        },
    ];
    if has_plus {
        shapes.push(Shape::Capsule {
            from: (0.42, 0.30),
            to: (0.42, 0.54),
            radius: 0.035,
        });
    }
    CursorDesign {
        layers: vec![Layer::gloss(shapes)],
        hotspot: (0.42, 0.42),
    }
}

fn spinner(phase: f32, center: Point, outer: f32, inner: f32) -> Layer {
    Layer {
        shapes: vec![Shape::Ring {
            center,
            outer,
            inner,
        }],
        paint: Paint::Spinner { phase, center },
    }
}

fn wait_frames() -> Vec<CursorDesign> {
    (0..ANIMATION_FRAMES)
        .map(|frame| CursorDesign {
            layers: vec![spinner(
                frame as f32 / ANIMATION_FRAMES as f32,
                (0.5, 0.5),
                0.40,
                0.24,
            )],
            hotspot: (0.5, 0.5),
        })
        .collect()
}

fn progress_frames() -> Vec<CursorDesign> {
    (0..ANIMATION_FRAMES)
        .map(|frame| CursorDesign {
            layers: vec![
                Layer::gloss(vec![arrow_shape()]),
                spinner(
                    frame as f32 / ANIMATION_FRAMES as f32,
                    (0.76, 0.76),
                    0.2,
                    0.11,
                ),
            ],
            hotspot: (0.14, 0.06),
        })
        .collect()
}

fn paint_color(paint: Paint, point: Point, palette: &CursorPalette) -> Color {
    match paint {
        Paint::Gloss => {
            let base = palette.top.mix(palette.bottom, point.1.clamp(0.0, 1.0));
            if point.1 < 0.42 {
                base.mix(palette.gloss, 0.22)
            } else {
                base
            }
        }
        Paint::Spinner { phase, center } => {
            let angle = (point.1 - center.1).atan2(point.0 - center.0);
            let turn = (angle / TAU - phase).rem_euclid(1.0);
            palette
                .bottom
                .mix(palette.top, turn)
                .mix(palette.gloss, turn * turn * 0.4)
        }
    }
}

fn sample(
    design: &CursorDesign,
    point: Point,
    pixel_size: f32,
    palette: &CursorPalette,
) -> Option<Color> {
    let outline_width = 1.4 * pixel_size;
    let rim_width = outline_width + pixel_size;
    let mut result = None;
    for layer in &design.layers {
        let distance = layer.distance(point);
        if distance <= 0.0 {
            result = Some(paint_color(layer.paint, point, palette));
        } else if distance <= outline_width {
            result = Some(palette.outline);
        } else if distance <= rim_width && result.is_none() {
            result = Some(palette.rim);
        }
    }
    result
}

const CURSOR_MARGIN_PIXELS: f32 = 2.5;

fn rasterize(
    design: &CursorDesign,
    nominal_size: u32,
    delay_ms: u32,
    palette: &CursorPalette,
) -> CursorImage {
    let size = nominal_size;
    let margin = CURSOR_MARGIN_PIXELS / size as f32;
    let scale = 1.0 - 2.0 * margin;
    let pixel_size = 1.0 / size as f32;
    let design_pixel_size = pixel_size / scale;
    let samples_per_pixel = (SUPERSAMPLING * SUPERSAMPLING) as f32;
    let mut pixels = Vec::with_capacity((size * size) as usize);
    for row in 0..size {
        for column in 0..size {
            let (mut red, mut green, mut blue, mut alpha) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sub_row in 0..SUPERSAMPLING {
                for sub_column in 0..SUPERSAMPLING {
                    let point = (
                        (column as f32 + (sub_column as f32 + 0.5) / SUPERSAMPLING as f32)
                            * pixel_size,
                        (row as f32 + (sub_row as f32 + 0.5) / SUPERSAMPLING as f32) * pixel_size,
                    );
                    let design_point = ((point.0 - margin) / scale, (point.1 - margin) / scale);
                    let Some(color) = sample(design, design_point, design_pixel_size, palette)
                    else {
                        continue;
                    };
                    red += f32::from(color.red) * color.alpha;
                    green += f32::from(color.green) * color.alpha;
                    blue += f32::from(color.blue) * color.alpha;
                    alpha += color.alpha;
                }
            }
            let channel = |value: f32| (value / samples_per_pixel).round().clamp(0.0, 255.0) as u32;
            pixels.push(
                (channel(alpha * 255.0) << 24)
                    | (channel(red) << 16)
                    | (channel(green) << 8)
                    | channel(blue),
            );
        }
    }
    let hotspot = |value: f32| (((margin + value * scale) * size as f32) as u32).min(size - 1);
    CursorImage {
        nominal_size,
        width: size,
        height: size,
        hotspot_x: hotspot(design.hotspot.0),
        hotspot_y: hotspot(design.hotspot.1),
        delay_ms,
        pixels,
    }
}

fn encode_xcursor(images: &[CursorImage]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let push = |bytes: &mut Vec<u8>, value: u32| bytes.extend_from_slice(&value.to_le_bytes());
    bytes.extend_from_slice(b"Xcur");
    push(&mut bytes, 16);
    push(&mut bytes, XCURSOR_FILE_VERSION);
    push(&mut bytes, images.len() as u32);
    let mut position = 16 + 12 * images.len() as u32;
    for image in images {
        push(&mut bytes, XCURSOR_IMAGE_TYPE);
        push(&mut bytes, image.nominal_size);
        push(&mut bytes, position);
        position += 36 + image.width * image.height * 4;
    }
    for image in images {
        for value in [
            36,
            XCURSOR_IMAGE_TYPE,
            image.nominal_size,
            XCURSOR_IMAGE_VERSION,
            image.width,
            image.height,
            image.hotspot_x,
            image.hotspot_y,
            image.delay_ms,
        ] {
            push(&mut bytes, value);
        }
        for pixel in &image.pixels {
            push(&mut bytes, *pixel);
        }
    }
    bytes
}

fn render_cursor(frames: &[CursorDesign], palette: &CursorPalette) -> Vec<u8> {
    let delay = if frames.len() > 1 {
        ANIMATION_DELAY_MS
    } else {
        0
    };
    let images: Vec<CursorImage> = NOMINAL_SIZES
        .iter()
        .flat_map(|size| frames.iter().map(move |frame| (size, frame)))
        .map(|(size, frame)| rasterize(frame, *size, delay, palette))
        .collect();
    encode_xcursor(&images)
}

fn cursor_set() -> Vec<(Vec<CursorDesign>, &'static [&'static str])> {
    vec![
        (
            vec![arrow()],
            &[
                "default",
                "left_ptr",
                "arrow",
                "top_left_arrow",
                "left-arrow",
                "context-menu",
            ],
        ),
        (
            vec![pointing_hand()],
            &[
                "pointer",
                "hand1",
                "hand2",
                "pointing_hand",
                "e29285e634086352946a0e7090d73106",
                "9d800788f1b08800ae810202380a0822",
            ],
        ),
        (vec![text_beam(false)], &["text", "xterm", "ibeam"]),
        (vec![text_beam(true)], &["vertical-text"]),
        (wait_frames(), &["wait", "watch"]),
        (
            progress_frames(),
            &[
                "progress",
                "left_ptr_watch",
                "half-busy",
                "00000000000000020006000e7e9ffc3f",
                "08e8e1c95fe2fc01f976f1e063a24ccd",
                "3ecb610c1bf2410f44200f48c40d3599",
            ],
        ),
        (
            vec![crosshair(false)],
            &[
                "crosshair",
                "cross",
                "tcross",
                "cross_reverse",
                "diamond_cross",
            ],
        ),
        (vec![crosshair(true)], &["cell", "plus"]),
        (
            vec![four_way_arrow()],
            &[
                "move",
                "all-scroll",
                "fleur",
                "size_all",
                "dnd-move",
                "4498f0e0c1937ffe01fd06f973665830",
                "9081237383d90e509aa00f00170e968f",
            ],
        ),
        (
            vec![double_arrow(0.0)],
            &[
                "ew-resize",
                "col-resize",
                "sb_h_double_arrow",
                "h_double_arrow",
                "size_hor",
                "split_h",
                "e-resize",
                "w-resize",
                "left_side",
                "right_side",
                "14fef782d02440884392942c11205230",
                "028006030e0e7ebffc7f7070c0600140",
            ],
        ),
        (
            vec![double_arrow(FRAC_PI_2)],
            &[
                "ns-resize",
                "row-resize",
                "sb_v_double_arrow",
                "v_double_arrow",
                "size_ver",
                "split_v",
                "n-resize",
                "s-resize",
                "top_side",
                "bottom_side",
                "00008160000006810000408080010102",
                "2870a09082c103050810ffdffffe0204",
            ],
        ),
        (
            vec![double_arrow(FRAC_PI_4)],
            &[
                "nwse-resize",
                "nw-resize",
                "se-resize",
                "size_fdiag",
                "top_left_corner",
                "bottom_right_corner",
                "bd_double_arrow",
                "c7088f0f3e6c8088236ef8e1e3e70000",
            ],
        ),
        (
            vec![double_arrow(-FRAC_PI_4)],
            &[
                "nesw-resize",
                "ne-resize",
                "sw-resize",
                "size_bdiag",
                "top_right_corner",
                "bottom_left_corner",
                "fd_double_arrow",
                "fcf1c3c7cd4491d801f1e1c78f100000",
            ],
        ),
        (
            vec![not_allowed()],
            &[
                "not-allowed",
                "forbidden",
                "crossed_circle",
                "circle",
                "no-drop",
                "dnd-no-drop",
                "dnd-none",
                "03b6e0fcb3499374a867c041f52298f0",
            ],
        ),
        (
            vec![arrow_with_badge(vec![Shape::Ring {
                center: (0.78, 0.78),
                outer: 0.13,
                inner: 0.07,
            }])],
            &[
                "help",
                "question_arrow",
                "whats_this",
                "left_ptr_help",
                "5c6cd98b3f3ebcb1f9c7f1c204630408",
                "d9ce0ab605698f320427677b458ad60b",
            ],
        ),
        (
            vec![open_hand(false)],
            &[
                "grab",
                "openhand",
                "9141b49c8149039304290b508d208c40",
                "5aca4d189052212118709018842178c0",
            ],
        ),
        (
            vec![open_hand(true)],
            &[
                "grabbing",
                "closedhand",
                "208530c400c041818281048008011002",
                "fcf21c00b30f7e3f83fe0dfd12e71cff",
            ],
        ),
        (
            vec![arrow_with_badge(plus_badge())],
            &[
                "copy",
                "dnd-copy",
                "1081e37283d90000800003c07f3ef6bf",
                "6407b0e94181790501fd1e167b474872",
                "b66166c04f8c3109214a4fbd64a50fc8",
            ],
        ),
        (
            vec![arrow_with_badge(vec![Shape::Capsule {
                from: (0.68, 0.86),
                to: (0.90, 0.70),
                radius: 0.04,
            }])],
            &[
                "alias",
                "link",
                "dnd-link",
                "3085a0e285430894940527032f8b26df",
                "640fb0e74195791501fd1ed57b41487f",
                "a2a266d0498c3104214a47bd64ab0fc8",
            ],
        ),
        (vec![magnifier(true)], &["zoom-in"]),
        (vec![magnifier(false)], &["zoom-out"]),
    ]
}

pub fn index_theme() -> String {
    format!("[Icon Theme]\nName={THEME_NAME}\nComment=CyberRice glossy aqua cursors\n")
}

pub fn generate_cursor_files(colors: &ModeColors) -> Vec<(String, Vec<u8>)> {
    let palette = CursorPalette {
        top: colors.accent_cyan,
        bottom: colors.accent_blue,
        gloss: colors.on_accent,
        outline: colors.on_accent,
        rim: colors.background,
    };
    let mut files = Vec::new();
    for (frames, names) in cursor_set() {
        let bytes = render_cursor(&frames, &palette);
        for name in names {
            files.push(((*name).to_owned(), bytes.clone()));
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn encodes_valid_xcursor_header_and_toc() {
        let palette = CursorPalette {
            top: Color::opaque(95, 200, 255),
            bottom: Color::opaque(47, 123, 255),
            gloss: Color::opaque(255, 255, 255),
            outline: Color::opaque(255, 255, 255),
            rim: Color::opaque(5, 8, 15),
        };
        let bytes = render_cursor(&[arrow()], &palette);
        assert_eq!(&bytes[..4], b"Xcur");
        let read = |offset: usize| {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        assert_eq!(read(12), NOMINAL_SIZES.len() as u32);
        let first_image = read(24) as usize;
        assert_eq!(read(first_image), 36);
        assert_eq!(read(first_image + 16), 20);
        let expected: usize = 16
            + 12 * NOMINAL_SIZES.len()
            + NOMINAL_SIZES
                .iter()
                .map(|size| 36 + (size * size * 4) as usize)
                .sum::<usize>();
        assert_eq!(bytes.len(), expected);
        let hotspot_pixel_alpha = read(first_image + 36 + (2 * 20 + 3) * 4) >> 24;
        assert!(hotspot_pixel_alpha > 0);
    }

    #[test]
    fn cursor_names_are_unique() {
        let mut seen = HashSet::new();
        for (_, names) in cursor_set() {
            for name in names {
                assert!(seen.insert(*name), "duplicate cursor name {name}");
            }
        }
        assert!(seen.contains("left_ptr") && seen.contains("pointer") && seen.contains("text"));
    }
}
