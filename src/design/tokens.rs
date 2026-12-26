#![allow(dead_code)]
//! Measured design system tokens (Section 3).
//! All colors are precomputed linear sRGB because Tessera `Color` stores linear RGBA.

use meteon_core::{ReadingFont, ThemeMode};
use tessera_components::md3::theme::TextStyle;
use tessera_ui::{Color, Dp};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color,
    pub page: Color,
    pub card: Color,
    pub pill: Color,
    pub pill_active: Color,
    pub text: Color,
    pub text_muted: Color,
    pub divider: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub danger: Color,
    pub success: Color,
    pub warning: Color,
    pub on_accent: Color,
    pub scrim: Color,
    pub highlight: Color,
    pub toggle_off: Color,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        is_dark: false,
        bg: Color::new(0.95597, 0.93869, 0.92158, 1.00),
        page: Color::new(1.00000, 1.00000, 1.00000, 1.00),
        card: Color::new(1.00000, 1.00000, 1.00000, 1.00),
        pill: Color::new(0.87137, 0.85499, 0.84687, 1.00),
        pill_active: Color::new(0.79130, 0.76815, 0.73791, 1.00),
        text: Color::new(0.02519, 0.02519, 0.02416, 1.00),
        text_muted: Color::new(0.20508, 0.19462, 0.17789, 1.00),
        divider: Color::new(0.81485, 0.79910, 0.77582, 1.00),
        accent: Color::new(0.02029, 0.22697, 0.73046, 1.00),
        accent_soft: Color::new(0.02029, 0.22697, 0.73046, 0.12),
        danger: Color::new(0.78354, 0.12744, 0.09759, 1.00),
        success: Color::new(0.05781, 0.22697, 0.11954, 1.00),
        warning: Color::new(0.69387, 0.17144, 0.00402, 1.00),
        on_accent: Color::new(1.0, 1.0, 1.0, 1.0),
        scrim: Color::new(0.0, 0.0, 0.0, 0.36),
        highlight: Color::new(0.96469, 0.89627, 0.70838, 1.00),
        toggle_off: Color::new(0.72306, 0.70838, 0.68669, 1.00),
    };

    pub const DARK: Palette = Palette {
        is_dark: true,
        bg: Color::new(0.01370, 0.01370, 0.01370, 1.00),
        page: Color::new(0.01033, 0.01033, 0.01033, 1.00),
        card: Color::new(0.02519, 0.02519, 0.02519, 1.00),
        pill: Color::new(0.02519, 0.02519, 0.02519, 1.00),
        pill_active: Color::new(0.04231, 0.04231, 0.04231, 1.00),
        text: Color::new(0.80695, 0.80695, 0.79130, 1.00),
        text_muted: Color::new(0.32778, 0.32314, 0.30947, 1.00),
        divider: Color::new(0.03689, 0.03689, 0.03689, 1.00),
        accent: Color::new(0.04519, 0.27468, 0.74540, 1.00),
        accent_soft: Color::new(0.04519, 0.27468, 0.74540, 0.20),
        danger: Color::new(0.78354, 0.12744, 0.09759, 1.00),
        success: Color::new(0.10946, 0.34191, 0.19462, 1.00),
        warning: Color::new(0.79130, 0.28315, 0.03955, 1.00),
        on_accent: Color::new(1.0, 1.0, 1.0, 1.0),
        scrim: Color::new(0.0, 0.0, 0.0, 0.58),
        highlight: Color::new(0.10224, 0.06848, 0.01161, 1.00),
        toggle_off: Color::new(0.05951, 0.05951, 0.05951, 1.00),
    };

    pub fn for_mode(mode: ThemeMode) -> Palette {
        match mode {
            ThemeMode::Light => Self::LIGHT,
            ThemeMode::Dark => Self::DARK,
            ThemeMode::System => {
                if crate::platform::android::system_is_dark() {
                    Self::DARK
                } else {
                    Self::LIGHT
                }
            }
        }
    }
}

#[allow(dead_code)]
pub fn srgb_u8(r: u8, g: u8, b: u8) -> Color {
    fn ch(v: u8) -> f32 {
        let x = v as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    }
    Color::new(ch(r), ch(g), ch(b), 1.0)
}

pub fn sp(base: f64, user_scale: f32) -> Dp {
    let sys = crate::platform::android::system_font_scale();
    Dp(base * (user_scale * sys).clamp(0.85, 2.0) as f64)
}

pub fn font_family_name(font: ReadingFont) -> &'static str {
    match font {
        ReadingFont::Sans => "Inter",
        ReadingFont::Serif => "Source Serif 4",
        ReadingFont::Mono => "JetBrains Mono",
    }
}

pub fn text_style(size: Dp, weight: u16, line_mul: f64, family: Option<&'static str>) -> TextStyle {
    TextStyle {
        font_size: size,
        line_height: Some(Dp(size.0 * line_mul)),
        font_weight: weight,
        letter_spacing: Dp(0.0),
        font_family: family,
    }
}

pub const EDGE: Dp = Dp(16.0);
pub const PAGE_MARGIN: Dp = Dp(24.0);
pub const SPACE_2: Dp = Dp(2.0);
pub const SPACE_4: Dp = Dp(4.0);
pub const SPACE_6: Dp = Dp(6.0);
pub const SPACE_8: Dp = Dp(8.0);
pub const SPACE_12: Dp = Dp(12.0);
pub const SPACE_16: Dp = Dp(16.0);
pub const SPACE_20: Dp = Dp(20.0);
pub const SPACE_24: Dp = Dp(24.0);
pub const SPACE_32: Dp = Dp(32.0);

pub const ROW_HEIGHT: Dp = Dp(44.0);
pub const TOUCH_MIN: Dp = Dp(48.0);
pub const ICON_SIZE: Dp = Dp(20.0);
pub const ICON_SM: Dp = Dp(16.0);
pub const ICON_LG: Dp = Dp(22.0);
pub const ROW_ICON_GAP: Dp = Dp(18.0);
pub const TOP_PILL_H: Dp = Dp(40.0);
pub const TOP_PILL_GAP: Dp = Dp(8.0);
pub const RECENT_CARD_SIZE: Dp = Dp(144.0);
pub const DOCK_SIZE: Dp = Dp(48.0);
pub const HANDLE_W: Dp = Dp(36.0);
pub const HANDLE_H: Dp = Dp(4.0);
pub const PRIMARY_BTN_H: Dp = Dp(44.0);

pub const RADIUS_4: Dp = Dp(4.0);
pub const RADIUS_8: Dp = Dp(8.0);
pub const RADIUS_12: Dp = Dp(12.0);
pub const RADIUS_16: Dp = Dp(16.0);
pub const RADIUS_PILL: Dp = Dp(999.0);

pub const FS_TITLE: f64 = 30.0;
pub const FS_H1: f64 = 24.0;
pub const FS_H2: f64 = 20.0;
pub const FS_H3: f64 = 18.0;
pub const FS_BODY: f64 = 16.0;
pub const FS_SHEET_TITLE: f64 = 16.0;
pub const FS_SECTION: f64 = 14.0;
pub const FS_CAPTION: f64 = 12.0;

pub fn tag_colors(label: &str, dark: bool) -> (Color, Color) {
    let hash = label.bytes().fold(0u32, |a, b| a.wrapping_add(b as u32));
    match hash % 6 {
        0 => {
            if dark {
                (
                    Color::new(0.03820, 0.03820, 0.03820, 1.00),
                    Color::new(0.65837, 0.65837, 0.65837, 1.00),
                )
            } else {
                (
                    Color::new(0.87962, 0.87962, 0.86316, 1.00),
                    Color::new(0.03820, 0.03560, 0.02843, 1.00),
                )
            }
        }
        1 => {
            if dark {
                (
                    Color::new(0.01370, 0.03560, 0.07421, 1.00),
                    Color::new(0.14996, 0.43415, 0.87137, 1.00),
                )
            } else {
                (
                    Color::new(0.79910, 0.89627, 0.93869, 1.00),
                    Color::new(0.02029, 0.22697, 0.73046, 1.00),
                )
            }
        }
        2 => {
            if dark {
                (
                    Color::new(0.01444, 0.03955, 0.02624, 1.00),
                    Color::new(0.17465, 0.56471, 0.33716, 1.00),
                )
            } else {
                (
                    Color::new(0.84687, 0.89627, 0.83880, 1.00),
                    Color::new(0.05781, 0.22697, 0.11954, 1.00),
                )
            }
        }
        3 => {
            if dark {
                (
                    Color::new(0.07036, 0.04374, 0.00913, 1.00),
                    Color::new(0.90466, 0.58408, 0.10946, 1.00),
                )
            } else {
                (
                    Color::new(0.96469, 0.89627, 0.70838, 1.00),
                    Color::new(0.32314, 0.14703, 0.00000, 1.00),
                )
            }
        }
        4 => {
            if dark {
                (
                    Color::new(0.06848, 0.01850, 0.01764, 1.00),
                    Color::new(0.88792, 0.25818, 0.22323, 1.00),
                )
            } else {
                (
                    Color::new(0.98225, 0.83077, 0.83880, 1.00),
                    Color::new(0.65837, 0.07227, 0.06301, 1.00),
                )
            }
        }
        _ => {
            if dark {
                (
                    Color::new(0.03820, 0.02416, 0.06301, 1.00),
                    Color::new(0.54572, 0.32778, 0.87137, 1.00),
                )
            } else {
                (
                    Color::new(0.90466, 0.87137, 0.93011, 1.00),
                    Color::new(0.20156, 0.07619, 0.47932, 1.00),
                )
            }
        }
    }
}
