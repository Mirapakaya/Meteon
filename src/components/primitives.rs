//! Low-level zero-Material building blocks on Tessera primitives.

use crate::design::tokens::*;
use tessera_components::{
    alignment::Alignment,
    boxed::boxed,
    md3::{
        icon::icon,
        surface::{SurfaceStyle, surface},
        text::text,
    },
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Color, Dp, Modifier};

pub fn txt(
    content: String,
    size_dp: f64,
    weight: u16,
    color: Color,
    family: Option<&'static str>,
    single_line: Option<bool>,
    scale: f32,
) {
    let sz = sp(size_dp, scale);
    let st = text_style(sz, weight, 1.38, family);
    let mut t = text(content).style(st).color(color);
    if single_line.unwrap_or(false) {
        t = t.single_line(true);
    }
    let _ = t;
}

pub fn body_txt(content: String, color: Color, scale: f32) {
    txt(
        content,
        FS_BODY,
        400,
        color,
        Some("Inter"),
        Some(false),
        scale,
    );
}

pub fn muted_txt(content: String, size_dp: f64, p: Palette, scale: f32) {
    txt(
        content,
        size_dp,
        400,
        p.text_muted,
        Some("Inter"),
        Some(false),
        scale,
    );
}

pub fn icon_vec(svg: &'static [u8], size: Dp, tint: Color) {
    icon().painter(svg).size(size).tint(tint);
}

pub fn hline(color: Color) {
    surface()
        .modifier(Modifier::new().fill_max_width().height(Dp(1.0)))
        .style(SurfaceStyle::Filled { color });
}

pub fn hline_inset(color: Color, start: Dp) {
    boxed()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(Dp(0.0), Dp(0.0)),
        )
        .children(move || {
            surface()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(Dp(1.0))
                        .padding_symmetric(start, Dp(0.0)),
                )
                .style(SurfaceStyle::Filled { color });
        });
}

pub fn vline(color: Color, height: Dp) {
    surface()
        .modifier(Modifier::new().width(Dp(1.0)).height(height))
        .style(SurfaceStyle::Filled { color });
}

pub fn hairline_card(p: Palette, children: impl Fn() + 'static) {
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .child(children);
}

pub fn press_box(
    fill: Color,
    border: Option<Color>,
    radius: Dp,
    on_click: Option<Callback>,
    label: Option<String>,
    children: impl Fn() + 'static,
) {
    let style = match border {
        Some(bc) => SurfaceStyle::FilledOutlined {
            fill_color: fill,
            border_color: bc,
            border_width: Dp(1.0),
        },
        None => SurfaceStyle::Filled { color: fill },
    };
    let mut s = surface()
        .style(style)
        .shape(Shape::rounded_rectangle(radius))
        .content_alignment(Alignment::Center);
    if let Some(l) = label {
        s = s.accessibility_label(l);
    }
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    s.child(children);
}
