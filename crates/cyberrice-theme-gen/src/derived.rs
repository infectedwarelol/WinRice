use cyberrice_core::{Color, Mode, ModeColors};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivedColors {
    pub window: Color,
    pub view: Color,
    pub view_alt: Color,
    pub button: Color,
    pub header: Color,
    pub tooltip: Color,
    pub selection: Color,
    pub selection_text: Color,
    pub hover: Color,
    pub focus: Color,
    pub link: Color,
    pub border: Color,
    pub inactive_text: Color,
    pub disabled_text: Color,
    pub complementary: Color,
    pub complementary_text: Color,
    pub term_background: Color,
    pub term_foreground: Color,
}

impl DerivedColors {
    pub fn from_palette(colors: &ModeColors, mode: Mode) -> Self {
        let window = colors.glass_surface.over(colors.background);
        let button = colors.glass_highlight.over(window);
        let view = if mode.is_dark() {
            window.mix(colors.background, 0.45)
        } else {
            button
        };
        let header = window.mix(colors.accent_blue, 0.18);
        let term_background = if mode.is_dark() {
            colors.background.mix(colors.accent_blue, 0.06)
        } else {
            button.mix(colors.paper, 0.6)
        };
        DerivedColors {
            window,
            view,
            view_alt: view.mix(colors.accent_cyan, 0.06),
            button,
            header,
            tooltip: view,
            selection: colors.accent_blue,
            selection_text: colors.on_accent,
            hover: colors.accent_cyan,
            focus: colors.accent_blue,
            link: if mode.is_dark() {
                colors.accent_cyan
            } else {
                colors.accent_blue
            },
            border: button.mix(colors.accent_cyan, 0.3),
            inactive_text: colors.muted_text,
            disabled_text: colors.muted_text.mix(window, 0.35),
            complementary: if mode.is_dark() {
                colors.background
            } else {
                colors.text
            },
            complementary_text: if mode.is_dark() {
                colors.text
            } else {
                colors.on_accent
            },
            term_background,
            term_foreground: colors.text,
        }
    }

    pub fn named(&self) -> [(&'static str, Color); 18] {
        [
            ("window", self.window),
            ("view", self.view),
            ("view_alt", self.view_alt),
            ("button", self.button),
            ("header", self.header),
            ("tooltip", self.tooltip),
            ("selection", self.selection),
            ("selection_text", self.selection_text),
            ("hover", self.hover),
            ("focus", self.focus),
            ("link", self.link),
            ("border", self.border),
            ("inactive_text", self.inactive_text),
            ("disabled_text", self.disabled_text),
            ("complementary", self.complementary),
            ("complementary_text", self.complementary_text),
            ("term_background", self.term_background),
            ("term_foreground", self.term_foreground),
        ]
    }

    pub fn terminal_slots(&self, colors: &ModeColors, mode: Mode) -> [Color; 8] {
        let (black, white) = if mode.is_dark() {
            (self.window, colors.text)
        } else {
            (colors.text, self.window)
        };
        [
            black,
            colors.signal_negative,
            colors.signal_positive,
            colors.signal_warning,
            colors.accent_blue,
            colors.accent_lavender,
            colors.accent_cyan,
            white,
        ]
    }
}
