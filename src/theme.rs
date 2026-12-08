//! Two complete skins: Organico (warm light) and Midnight Brass (deep dark).
//!
//! Every color the UI draws comes from [`Palette`], so switching [`Skin`] at
//! runtime repaints the whole window without touching layout code.

use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    Organico,
    Brass,
}

impl Skin {
    pub fn key(self) -> &'static str {
        match self {
            Skin::Organico => "organico",
            Skin::Brass => "brass",
        }
    }

    pub fn from_key(s: &str) -> Skin {
        match s {
            "brass" => Skin::Brass,
            _ => Skin::Organico,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Skin::Organico => "Organico",
            Skin::Brass => "Midnight Brass",
        }
    }

    pub fn next(self) -> Skin {
        match self {
            Skin::Organico => Skin::Brass,
            Skin::Brass => Skin::Organico,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Skin::Brass)
    }

    pub fn pal(self) -> Palette {
        match self {
            Skin::Organico => Palette {
                bg: 0xFBF3E9,
                bg_soft: 0xF6ECDF,
                surface: 0xFFFBF5,
                surface_2: 0xF5E9DA,
                surface_3: 0xF1E2CF,
                line: 0xEADCCC,
                line_2: 0xDFCEB8,
                text: 0x372A22,
                text_2: 0x6E5B4C,
                text_3: 0x9C8879,
                accent: 0xC4643F,
                accent_2: 0xA85233,
                accent_dim: 0x8A4A2E,
                accent_soft: 0xE8BCA5,
                accent_bg: 0xFDF1E8,
                olive: 0x7A8450,
                olive_soft: 0xD6DBC0,
                blue: 0x5F8398,
                blue_soft: 0xCBDCE4,
                plum: 0x8A5A72,
                teal: 0x5F8398,
                rose: 0x8A5A72,
                on_accent: 0xFFF7F0,
                shadow: 0x372A22,
                sans: "Bricolage Grotesque",
                serif: "Instrument Serif",
                mono: "DM Mono",
                radius: 22.0,
                radius_sm: 12.0,
                diamond: false,
                uppercase: false,
            },
            Skin::Brass => Palette {
                bg: 0x0A0D12,
                bg_soft: 0x0E121A,
                surface: 0x121822,
                surface_2: 0x161D28,
                surface_3: 0x1B2330,
                line: 0x212A38,
                line_2: 0x2C3747,
                text: 0xF2EDE2,
                text_2: 0xB4BCC9,
                text_3: 0x6E7A8B,
                accent: 0xC9A961,
                accent_2: 0xE3CB91,
                accent_dim: 0x8A7442,
                accent_soft: 0x3B3527,
                accent_bg: 0x1A2028,
                olive: 0x9DA86A,
                olive_soft: 0x2B3220,
                blue: 0x7D8FA8,
                blue_soft: 0x202A36,
                plum: 0xB07A7A,
                teal: 0x5FA89C,
                rose: 0xB07A7A,
                on_accent: 0x0A0D12,
                shadow: 0x000000,
                sans: "Outfit",
                serif: "Cormorant Garamond",
                mono: "IBM Plex Mono",
                radius: 2.0,
                radius_sm: 2.0,
                diamond: true,
                uppercase: true,
            },
        }
    }
}

/// The complete color + type vocabulary for one skin.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub bg_soft: u32,
    pub surface: u32,
    pub surface_2: u32,
    pub surface_3: u32,
    pub line: u32,
    pub line_2: u32,
    pub text: u32,
    pub text_2: u32,
    pub text_3: u32,
    pub accent: u32,
    pub accent_2: u32,
    pub accent_dim: u32,
    pub accent_soft: u32,
    pub accent_bg: u32,
    pub olive: u32,
    pub olive_soft: u32,
    pub blue: u32,
    pub blue_soft: u32,
    pub plum: u32,
    pub teal: u32,
    pub rose: u32,
    pub on_accent: u32,
    pub shadow: u32,
    pub sans: &'static str,
    pub serif: &'static str,
    pub mono: &'static str,
    pub radius: f32,
    pub radius_sm: f32,
    pub diamond: bool,
    pub uppercase: bool,
}

pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn a(hex: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = rgb(hex).into();
    color.a = alpha;
    color
}

/// Named project tones used across the app ("clay", "olive", ...).
pub fn tone_color(pal: &Palette, tone: &str) -> Hsla {
    let hex = match tone {
        "olive" => pal.olive,
        "blue" => pal.blue,
        "plum" => pal.plum,
        "teal" => pal.teal,
        "rose" => pal.rose,
        "accent" | "" => pal.accent,
        _ => pal.accent,
    };
    c(hex)
}

impl Palette {
    pub fn soft_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: a(self.shadow, 0.10),
            offset: point(px(0.), px(14.)),
            blur_radius: px(34.),
            spread_radius: px(-26.),
            inset: false,
        }]
    }

    pub fn lift_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: a(self.shadow, 0.20),
            offset: point(px(0.), px(24.)),
            blur_radius: px(50.),
            spread_radius: px(-38.),
            inset: false,
        }]
    }
}
