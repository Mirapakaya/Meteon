//! Custom Toggle, Radio, Checkbox, SegmentedControl, Chip, StatusPill, Avatar.

use crate::components::primitives::{icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    md3::surface::{SurfaceStyle, surface},
    row::row,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier};

pub fn toggle_switch(checked: bool, p: Palette, on_toggle: Option<CallbackWith<bool, ()>>) {
    let track = if checked { p.accent } else { p.toggle_off };
    let mut s = surface()
        .modifier(Modifier::new().size(Dp(46.0), Dp(28.0)))
        .style(SurfaceStyle::Filled { color: track })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(if checked {
            Alignment::CenterEnd
        } else {
            Alignment::CenterStart
        })
        .accessibility_label(if checked { "On" } else { "Off" });
    if let Some(cb) = on_toggle {
        s = s.on_click(move || cb.call(!checked));
    }
    s.child(move || {
        row()
            .modifier(Modifier::new().padding_symmetric(Dp(3.0), Dp(0.0)))
            .children(move || {
                surface()
                    .modifier(Modifier::new().size(Dp(22.0), Dp(22.0)))
                    .style(SurfaceStyle::Filled {
                        color: Color::new(1.0, 1.0, 1.0, 1.0),
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_PILL));
            });
    });
}

pub fn radio_dot(selected: bool, p: Palette, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().size(Dp(22.0), Dp(22.0)))
        .style(if selected {
            SurfaceStyle::Filled { color: p.accent }
        } else {
            SurfaceStyle::Outlined {
                color: p.text_muted,
                width: Dp(1.5),
            }
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    s.child(move || {
        if selected {
            surface()
                .modifier(Modifier::new().size(Dp(8.0), Dp(8.0)))
                .style(SurfaceStyle::Filled { color: p.on_accent })
                .shape(Shape::rounded_rectangle(RADIUS_PILL));
        }
    });
}

pub fn check_box(checked: bool, p: Palette, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().size(Dp(20.0), Dp(20.0)))
        .style(if checked {
            SurfaceStyle::Filled { color: p.accent }
        } else {
            SurfaceStyle::FilledOutlined {
                fill_color: Color::TRANSPARENT,
                border_color: p.text_muted,
                border_width: Dp(1.5),
            }
        })
        .shape(Shape::rounded_rectangle(RADIUS_4))
        .content_alignment(Alignment::Center);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    s.child(move || {
        if checked {
            icon_vec(icons::CHECK, Dp(13.0), p.on_accent);
        }
    });
}

pub fn segmented_control(
    labels: Vec<String>,
    selected: usize,
    p: Palette,
    scale: f32,
    on_select: Option<CallbackWith<usize, ()>>,
) {
    surface()
        .modifier(Modifier::new().fill_max_width().height(Dp(36.0)))
        .style(SurfaceStyle::Filled { color: p.pill })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .child(move || {
            let labels = labels.clone();
            row()
                .modifier(Modifier::new().fill_max_size().padding_all(Dp(3.0)))
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    for (idx, lbl) in labels.iter().cloned().enumerate() {
                        let is_sel = idx == selected;
                        let lbl = lbl.clone();
                        let mut seg = surface()
                            .modifier(Modifier::new().weight(1.0).fill_max_height())
                            .style(SurfaceStyle::Filled {
                                color: if is_sel { p.card } else { Color::TRANSPARENT },
                            })
                            .shape(Shape::rounded_rectangle(Dp(6.0)))
                            .content_alignment(Alignment::Center);
                        if let Some(cb) = on_select {
                            seg = seg.on_click(move || cb.call(idx));
                        }
                        seg.child(move || {
                            txt(
                                lbl.clone(),
                                FS_SECTION,
                                if is_sel { 600 } else { 500 },
                                if is_sel { p.text } else { p.text_muted },
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        });
                    }
                });
        });
}

pub fn chip(label: String, active: bool, p: Palette, scale: f32, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().height(Dp(30.0)))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: if active { p.accent_soft } else { p.pill },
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
                    FS_CAPTION,
                    500,
                    if active { p.accent } else { p.text },
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            });
    });
}

pub fn status_pill(label: String, p: Palette, scale: f32) {
    let (bg, fg) = tag_colors(&label, p.is_dark);
    surface()
        .modifier(Modifier::new().height(Dp(24.0)))
        .style(SurfaceStyle::Filled { color: bg })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center)
        .child(move || {
            let label = label.clone();
            row()
                .modifier(Modifier::new().padding_symmetric(SPACE_8, Dp(0.0)))
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    txt(
                        label.clone(),
                        FS_CAPTION,
                        500,
                        fg,
                        Some("Inter"),
                        Some(true),
                        scale,
                    );
                });
        });
}

pub fn avatar(initial: String, size: Dp, p: Palette, scale: f32, on_click: Option<Callback>) {
    let mut s = surface()
        .modifier(Modifier::new().size(size, size))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.pill,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center)
        .accessibility_label("Workspace menu");
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let fs = if size.0 >= 72.0 { 28.0 } else { 14.0 };
    let initial = initial.clone();
    s.child(move || {
        let ch = if initial.trim().is_empty() {
            "M".to_string()
        } else {
            initial
                .trim()
                .chars()
                .next()
                .unwrap_or('M')
                .to_uppercase()
                .to_string()
        };
        txt(ch, fs, 600, p.text, Some("Inter"), Some(true), scale);
    });
}
