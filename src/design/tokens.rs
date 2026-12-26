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
    // Precomputed linear sRGB values (Tessera `Color` stores linear RGBA, not sRGB-encoded bytes).
    pub const LIGHT: Palette = Palette {
        is_dark: false,
        bg: Color::new(0.95597, 0.93869, 0.92158, 1.0),
        sidebar: Color::new(1.00000, 1.00000, 1.00000, 1.0),
        surface: Color::new(0.87137, 0.85499, 0.84687, 1.0),
        elevated: Color::new(1.00000, 1.00000, 1.00000, 1.0),
        text: Color::new(0.02519, 0.02519, 0.02416, 1.0),
        text_muted: Color::new(0.20508, 0.19462, 0.17789, 1.0),
        border: Color::new(0.81485, 0.79910, 0.77582, 1.0),
        accent: Color::new(0.02029, 0.22697, 0.73046, 1.0),
        danger: Color::new(0.78354, 0.12744, 0.09759, 1.0),
        success: Color::new(0.05781, 0.22697, 0.11954, 1.0),
        warning: Color::new(0.69387, 0.17144, 0.00402, 1.0),
        hover: Color::new(0.02519, 0.02519, 0.02416, 0.06),
    };

    pub const DARK: Palette = Palette {
        is_dark: true,
        bg: Color::new(0.01370, 0.01370, 0.01370, 1.0),
        sidebar: Color::new(0.01033, 0.01033, 0.01033, 1.0),
        surface: Color::new(0.02519, 0.02519, 0.02519, 1.0),
        elevated: Color::new(0.02519, 0.02519, 0.02519, 1.0),
        text: Color::new(0.80695, 0.80695, 0.79130, 1.0),
        text_muted: Color::new(0.32778, 0.32314, 0.30947, 1.0),
        border: Color::new(0.03689, 0.03689, 0.03689, 1.0),
        accent: Color::new(0.04519, 0.27468, 0.74540, 1.0),
        danger: Color::new(0.78354, 0.12744, 0.09759, 1.0),
        success: Color::new(0.10946, 0.37124, 0.20156, 1.0),
        warning: Color::new(0.79130, 0.28315, 0.03955, 1.0),
        hover: Color::new(1.00000, 1.00000, 1.00000, 0.07),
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
