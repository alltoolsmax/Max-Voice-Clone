use crate::state::AppState;
use rune::{Color, Cx, Spring, TextStyle};

/// Also sets the default text colour on `cx`, so plain text is readable without an explicit colour.
pub fn palette(_s: &AppState, cx: &mut Cx<AppState>) -> Palette {
    let p = Palette::new();
    cx.foreground(p.text);
    p
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub aurora: [Color; 4],
    pub glass: Color,
    pub glass_top: Color,
    pub glass_bottom: Color,
    pub glass_hover: Color,
    pub glass_press: Color,
    pub rim_top: Color,
    pub rim_bottom: Color,
    /// Highlight line along a panel's top edge.
    pub sheen: Color,
    /// Inset input wells (text area, slider tracks).
    pub well: Color,
    pub well_rim: Color,
    pub text: Color,
    pub text_dim: Color,
    pub text_faint: Color,
    /// Text drawn on an accent-coloured surface.
    pub on_accent: Color,
    pub accent: Color,
    pub accent_top: Color,
    #[allow(dead_code)]
    pub accent_bottom: Color,
    pub accent_glow: Color,
    pub ok: Color,
    pub warn: Color,
    pub bad: Color,
    pub shadow: Color,
    pub shadow_soft: Color,
    /// Inner specular highlight along a glass edge (inset shadow colour).
    pub highlight: Color,
    /// Base tint of accent-coloured glass (primary button, active tab lens).
    pub lens: Color,
}

impl Palette {
    pub fn new() -> Palette {
        let dec = |v: u8| rune::color::srgb_decode(f32::from(v) / 255.0);
        let rgb = |r: u8, g: u8, b: u8, a: f32| Color { r: dec(r), g: dec(g), b: dec(b), a };
        let hex = |h: u32| rgb((h >> 16) as u8, (h >> 8) as u8, h as u8, 1.0);
        let accent = hex(0xA5B8FF);
        let line = |a: f32| rgb(215, 210, 255, a);
        Palette {
            bg_top: hex(0x0E1030),
            bg_bottom: hex(0x070818),
            aurora: [hex(0x6FD6FF), hex(0x8B6CFF), hex(0xE06BEB), hex(0x2F5BEA)],
            glass: rgb(14, 16, 40, 0.58),
            glass_top: rgb(110, 90, 200, 0.12),
            glass_bottom: rgb(5, 4, 18, 0.3),
            glass_hover: accent.alpha(0.12),
            glass_press: accent.alpha(0.2),
            rim_top: rgb(220, 215, 255, 0.4),
            rim_bottom: line(0.07),
            sheen: rgb(235, 245, 255, 0.45),
            well: rgb(18, 18, 48, 0.7),
            well_rim: line(0.1),
            text: hex(0xF2F6FB),
            text_dim: hex(0xB7B9D6),
            text_faint: hex(0x9095B5),
            on_accent: hex(0x0A0A24),
            accent,
            accent_top: hex(0xC2D0FF),
            accent_bottom: hex(0x7B8CFF),
            accent_glow: hex(0x8B6CFF).alpha(0.45),
            ok: hex(0x6FD08C),
            warn: hex(0xFFD27A),
            bad: hex(0xFF7A85),
            shadow: Color::BLACK.alpha(0.55),
            shadow_soft: Color::BLACK.alpha(0.35),
            highlight: rgb(215, 205, 255, 0.2),
            lens: accent.alpha(0.3),
        }
    }
}

pub mod ty {
    use super::TextStyle;
    pub const DISPLAY: TextStyle = TextStyle::new(22.0, 650.0).lh(28.0);
    pub const TITLE: TextStyle = TextStyle::new(14.0, 700.0).lh(19.0);
    pub const BODY: TextStyle = TextStyle::new(13.0, 400.0).lh(19.0);
    pub const EDITOR: TextStyle = TextStyle::new(16.0, 400.0).lh(25.0);
    pub const LABEL: TextStyle = TextStyle::new(12.5, 500.0).lh(17.0);
    pub const CAPTION: TextStyle = TextStyle::new(11.0, 400.0).lh(15.0);
    pub const OVERLINE: TextStyle = TextStyle::new(10.5, 600.0).lh(14.0).tracking(0.4);
    /// Tabular figures so changing numbers do not jitter.
    pub const NUM: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0).features("'tnum' 1");
}

pub mod radius {
    pub const PANEL: f32 = 16.0;
    pub const CARD: f32 = 12.0;
    pub const CONTROL: f32 = 10.0;
    #[allow(dead_code)]
    pub const SMALL: f32 = 6.0;
}

pub mod motion {
    use super::Spring;
    // Short, no overshoot: every frame is a redraw, and a 0.34 s bouncy spring kept the GPU drawing
    // for half a second per control crossed.
    pub const UI: Spring = Spring::new(0.16, 0.0);
    pub const SNAP: Spring = Spring::new(0.22, 0.0);
    pub const SOFT: Spring = Spring::new(0.45, 0.0);
    pub const BOUNCY: Spring = Spring::new(0.4, 0.2);
    // A tab switch: Rune's default fade (0.3 s) kept a 4K window drawing for 0.7 s, its last 0.3 s invisible.
    pub const SCREEN: Spring = Spring::new(0.1, 0.0);
    pub const SCREEN_EXIT: Spring = Spring::new(0.08, 0.0);
    pub const TAB_LEAD: Spring = Spring::new(0.13, 0.0);
}
