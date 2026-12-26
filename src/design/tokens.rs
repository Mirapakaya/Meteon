use meteon_core::ThemeMode;
use tessera_components::md3::theme::{MaterialColorScheme, MaterialTheme};
use tessera_ui::{Color, Dp};

/// Design tokens distilled from the supplied reference screenshots (density-independent units).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub elevated: Color,
    pub text: Color,
    pub text_muted: Color,
    pub border: Color,
    pub accent: Color,
    pub danger: Color,
    pub success: Color,
    pub warning: Color,
    pub hover: Color,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        is_dark: false,
        bg: Color::from_rgb_u8(0xFF, 0xFF, 0xFF),
        sidebar: Color::from_rgb_u8(0xF7, 0xF7, 0xF5),
        surface: Color::from_rgb_u8(0xF1, 0xF1, 0xEF),
        elevated: Color::from_rgb_u8(0xFF, 0xFF, 0xFF),
        text: Color::from_rgb_u8(0x37, 0x35, 0x2F),
        text_muted: Color::from_rgb_u8(0x78, 0x77, 0x74),
        border: Color::from_rgb_u8(0xE9, 0xE9, 0xE7),
        accent: Color::from_rgb_u8(0x23, 0x83, 0xE2),
        danger: Color::from_rgb_u8(0xC9, 0x37, 0x2C),
        success: Color::from_rgb_u8(0x44, 0x83, 0x61),
        warning: Color::from_rgb_u8(0xD9, 0x73, 0x0D),
        hover: Color::from_rgba_u8(55, 53, 47, 16),
    };

    pub const DARK: Palette = Palette {
        is_dark: true,
        bg: Color::from_rgb_u8(0x19, 0x19, 0x19),
        sidebar: Color::from_rgb_u8(0x20, 0x20, 0x20),
        surface: Color::from_rgb_u8(0x25, 0x25, 0x25),
        elevated: Color::from_rgb_u8(0x2A, 0x2A, 0x2A),
        text: Color::from_rgb_u8(0xE6, 0xE6, 0xE4),
        text_muted: Color::from_rgb_u8(0xA3, 0xA3, 0xA0),
        border: Color::from_rgb_u8(0x30, 0x30, 0x30),
        accent: Color::from_rgb_u8(0x52, 0x9C, 0xCA),
        danger: Color::from_rgb_u8(0xEB, 0x57, 0x57),
        success: Color::from_rgb_u8(0x5D, 0xA4, 0x7C),
        warning: Color::from_rgb_u8(0xE6, 0x91, 0x38),
        hover: Color::from_rgba_u8(255, 255, 255, 18),
    };

    pub fn for_mode(mode: ThemeMode) -> Palette {
        match mode {
            ThemeMode::Light => Self::LIGHT,
            ThemeMode::Dark | ThemeMode::System => Self::DARK,
        }
    }

    pub fn to_material_theme(self) -> MaterialTheme {
        let mut scheme = if self.is_dark {
            MaterialColorScheme::dark_from_seed(self.accent)
        } else {
            MaterialColorScheme::light_from_seed(self.accent)
        };
        scheme.background = self.bg;
        scheme.on_background = self.text;
        scheme.surface = self.bg;
        scheme.on_surface = self.text;
        scheme.on_surface_variant = self.text_muted;
        scheme.surface_container_low = self.sidebar;
        scheme.surface_container = self.surface;
        scheme.surface_container_high = self.elevated;
        scheme.outline = self.border;
        scheme.outline_variant = self.border;
        scheme.primary = self.accent;
        scheme.error = self.danger;
        MaterialTheme::from_color_scheme(scheme)
    }
}

pub const SPACE_XS: Dp = Dp(4.0);
pub const SPACE_SM: Dp = Dp(8.0);
pub const SPACE_MD: Dp = Dp(12.0);
pub const SPACE_LG: Dp = Dp(16.0);
#[allow(dead_code)]
pub const SPACE_XL: Dp = Dp(20.0);
pub const SPACE_2XL: Dp = Dp(24.0);

#[allow(dead_code)]
pub const RADIUS_SM: Dp = Dp(6.0);
pub const RADIUS_MD: Dp = Dp(10.0);
pub const RADIUS_CARD: Dp = Dp(14.0);
pub const RADIUS_SHEET: Dp = Dp(22.0);
pub const RADIUS_PILL: Dp = Dp(999.0);

pub const TEXT_META: Dp = Dp(12.0);
pub const TEXT_SMALL: Dp = Dp(13.0);
pub const TEXT_UI: Dp = Dp(14.5);
pub const TEXT_BODY: Dp = Dp(16.0);
pub const TEXT_HEADING: Dp = Dp(20.0);
pub const TEXT_TITLE: Dp = Dp(28.0);

pub const TOUCH_TARGET: Dp = Dp(48.0);
pub const PILL_HEIGHT: Dp = Dp(36.0);
pub const DOCK_HEIGHT: Dp = Dp(56.0);
