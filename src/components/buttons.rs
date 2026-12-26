//! Custom buttons matching the reference spec (no Material 3 buttons or blue icon circles).

use crate::components::primitives::{icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    md3::surface::{SurfaceStyle, surface},
    row::row,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Color, Dp, Modifier};

pub fn primary_button(
    label: String,
    enabled: bool,
    p: Palette,
    scale: f32,
    on_click: Option<Callback>,
) {
    let bg = if enabled {
        p.accent
    } else {
        Color::new(p.accent.r, p.accent.g, p.accent.b, 0.35)
    };
    let mut s = surface()
        .modifier(Modifier::new().fill_max_width().height(PRIMARY_BTN_H))
        .style(SurfaceStyle::Filled { color: bg })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .content_alignment(Alignment::Center);
    if enabled && let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        txt(
            label.clone(),
            FS_BODY,
            600,
            p.on_accent,
            Some("Inter"),
            Some(true),
            scale,
        );
    });
}

pub fn destructive_button(label: String, p: Palette, scale: f32, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().fill_max_width().height(PRIMARY_BTN_H))
        .style(SurfaceStyle::Filled { color: p.danger })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .content_alignment(Alignment::Center);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        txt(
            label.clone(),
            FS_BODY,
            600,
            p.on_accent,
            Some("Inter"),
            Some(true),
            scale,
        );
    });
}

pub fn secondary_button(label: String, p: Palette, scale: f32, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().fill_max_width().height(PRIMARY_BTN_H))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .content_alignment(Alignment::Center);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        txt(
            label.clone(),
            FS_BODY,
            500,
            p.text,
            Some("Inter"),
            Some(true),
            scale,
        );
    });
}

pub fn compact_pill_button(
    label: String,
    active: bool,
    p: Palette,
    scale: f32,
    on_click: Option<Callback>,
) {
    let mut s = surface()
        .modifier(Modifier::new().height(Dp(34.0)))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: if active { p.pill_active } else { p.pill },
            border_color: if active { p.accent } else { p.divider },
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        row()
            .modifier(Modifier::new().padding_symmetric(SPACE_12, Dp(0.0)))
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                txt(
                    label.clone(),
                    FS_SECTION,
                    if active { 600 } else { 500 },
                    if active { p.accent } else { p.text },
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            });
    });
}

pub fn icon_circle(
    svg: &'static [u8],
    size: Dp,
    bg: Color,
    tint: Color,
    label: String,
    on_click: Option<Callback>,
) {
    let mut s = surface()
        .modifier(Modifier::new().size(size, size))
        .style(SurfaceStyle::Filled { color: bg })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center)
        .accessibility_label(label);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    s.child(move || {
        icon_vec(svg, ICON_SIZE, tint);
    });
}

pub fn ghost_icon(svg: &'static [u8], tint: Color, label: String, on_click: Option<Callback>) {
    icon_circle(svg, Dp(36.0), Color::TRANSPARENT, tint, label, on_click);
}

pub fn split_blue_button(p: Palette, on_add: Option<Callback>, on_menu: Option<Callback>) {
    surface()
        .modifier(Modifier::new().height(Dp(32.0)))
        .style(SurfaceStyle::Filled { color: p.accent })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .child(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .main_axis_alignment(MainAxisAlignment::Center)
                .children(move || {
                    let mut left = surface()
                        .modifier(Modifier::new().size(Dp(32.0), Dp(32.0)))
                        .style(SurfaceStyle::Filled {
                            color: Color::TRANSPARENT,
                        })
                        .content_alignment(Alignment::Center)
                        .accessibility_label("New row");
                    if let Some(cb) = on_add {
                        left = left.on_click(move || cb.call());
                    }
                    left.child(move || {
                        icon_vec(icons::PLUS, Dp(16.0), p.on_accent);
                    });

                    surface()
                        .modifier(Modifier::new().width(Dp(1.0)).height(Dp(18.0)))
                        .style(SurfaceStyle::Filled {
                            color: Color::new(1.0, 1.0, 1.0, 0.28),
                        });

                    let mut right = surface()
                        .modifier(Modifier::new().size(Dp(26.0), Dp(32.0)))
                        .style(SurfaceStyle::Filled {
                            color: Color::TRANSPARENT,
                        })
                        .content_alignment(Alignment::Center)
                        .accessibility_label("New options");
                    if let Some(cb) = on_menu {
                        right = right.on_click(move || cb.call());
                    }
                    right.child(move || {
                        icon_vec(icons::CHEVRON_DOWN, Dp(14.0), p.on_accent);
                    });
                });
        });
}

pub fn text_action(label: String, color: Color, scale: f32, on_click: Option<Callback>) {
    let mut s = surface()
        .style(SurfaceStyle::Filled {
            color: Color::TRANSPARENT,
        })
        .shape(Shape::rounded_rectangle(RADIUS_8));
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        row()
            .modifier(Modifier::new().padding_symmetric(SPACE_8, SPACE_6))
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                txt(
                    label.clone(),
                    FS_BODY,
                    500,
                    color,
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            });
    });
}
