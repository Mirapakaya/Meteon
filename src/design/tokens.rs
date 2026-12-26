use meteon_core::ThemeMode;
use tessera_components::md3::theme::{MaterialColorScheme, MaterialTheme};
use tessera_ui::{Color, Dp};

/// Design tokens measured from reference frames (dp; text scales with system font scale).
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
        bg: Color::from_rgb_u8(0xFA, 0xF8, 0xF6),
        sidebar: Color::from_rgb_u8(0xFF, 0xFF, 0xFF),
        surface: Color::from_rgb_u8(0xF0, 0xEE, 0xED),
        elevated: Color::from_rgb_u8(0xFF, 0xFF, 0xFF),
        text: Color::from_rgb_u8(0x2C, 0x2C, 0x2B),
        text_muted: Color::from_rgb_u8(0x7D, 0x7A, 0x75),
        border: Color::from_rgb_u8(0xE9, 0xE7, 0xE4),
        accent: Color::from_rgb_u8(0x27, 0x83, 0xDE),
        danger: Color::from_rgb_u8(0xE5, 0x64, 0x58),
        success: Color::from_rgb_u8(0x44, 0x83, 0x61),
        warning: Color::from_rgb_u8(0xD9, 0x73, 0x0D),
        hover: Color::from_rgba_u8(44, 44, 43, 16),
    };

    pub const DARK: Palette = Palette {
        is_dark: true,
        bg: Color::from_rgb_u8(0x1F, 0x1F, 0x1F),
        sidebar: Color::from_rgb_u8(0x1A, 0x1A, 0x1A),
        surface: Color::from_rgb_u8(0x2C, 0x2C, 0x2C),
        elevated: Color::from_rgb_u8(0x2C, 0x2C, 0x2C),
        text: Color::from_rgb_u8(0xE8, 0xE8, 0xE6),
        text_muted: Color::from_rgb_u8(0x9B, 0x9A, 0x97),
        border: Color::from_rgb_u8(0x36, 0x36, 0x36),
        accent: Color::from_rgb_u8(0x3C, 0x8F, 0xE0),
        danger: Color::from_rgb_u8(0xE5, 0x64, 0x58),
        success: Color::from_rgb_u8(0x5D, 0xA4, 0x7C),
        warning: Color::from_rgb_u8(0xE6, 0x91, 0x38),
        hover: Color::from_rgba_u8(255, 255, 255, 18),
    };

    /// Resolve Light/Dark, actually querying Android system night mode for `ThemeMode::System`.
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

/// Scale text size by Android's configured fontScale (clamped 0.85..=2.0).
#[allow(dead_code)]
pub fn sp(base: f64, font_scale: f32) -> Dp {
    let sys = crate::platform::android::system_font_scale();
    Dp(base * (font_scale * sys).clamp(0.85, 2.0) as f64)
}

pub const SPACE_XS: Dp = Dp(4.0);
pub const SPACE_SM: Dp = Dp(8.0);
pub const SPACE_MD: Dp = Dp(12.0);
pub const SPACE_LG: Dp = Dp(16.0);
#[allow(dead_code)]
pub const SPACE_XL: Dp = Dp(20.0);
pub const SPACE_2XL: Dp = Dp(24.0);

#[allow(dead_code)]
pub const RADIUS_SM: Dp = Dp(8.0);
pub const RADIUS_MD: Dp = Dp(12.0);
pub const RADIUS_CARD: Dp = Dp(12.0);
pub const RADIUS_SHEET: Dp = Dp(16.0);
pub const RADIUS_PILL: Dp = Dp(999.0);

pub const TEXT_META: Dp = Dp(12.0);
pub const TEXT_SMALL: Dp = Dp(14.0);
pub const TEXT_UI: Dp = Dp(16.0);
pub const TEXT_BODY: Dp = Dp(16.0);
pub const TEXT_HEADING: Dp = Dp(20.0);
pub const TEXT_TITLE: Dp = Dp(30.0);

#[allow(dead_code)]
pub const TOUCH_TARGET: Dp = Dp(48.0);
pub const PILL_HEIGHT: Dp = Dp(40.0);
pub const DOCK_HEIGHT: Dp = Dp(48.0);
#[allow(dead_code)]
pub const RECENT_CARD_SIZE: Dp = Dp(144.0);
#[allow(dead_code)]
pub const PAGE_TOP_BAR_HEIGHT: Dp = Dp(56.0);
#[allow(dead_code)]
pub const ROW_HEIGHT: Dp = Dp(44.0);
