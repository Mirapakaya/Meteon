//! Minimal hairline TextInput and floating bottom SearchField reusing Tessera's IME core.

use crate::components::primitives::icon_vec;
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment},
    md3::{
        surface::{SurfaceStyle, surface},
        text_input::text_input,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier, tessera};

#[tessera]
pub fn clean_input(
    value: String,
    placeholder: String,
    read_only: bool,
    single_line: bool,
    password: bool,
    font_size: f64,
    family: Option<&'static str>,
    p: Palette,
    scale: f32,
    on_change: Option<CallbackWith<String, String>>,
) {
    let st = text_style(sp(font_size, scale), 400, 1.4, family);
    let mut ti = text_input()
        .modifier(Modifier::new().fill_max_width())
        .initial_text(value)
        .read_only(read_only)
        .single_line(single_line)
        .show_scrollbar(false)
        .background_color(p.card)
        .focus_background_color(p.card)
        .border_width(Dp(1.0))
        .border_color(p.divider)
        .focus_border_width(Dp(1.5))
        .focus_border_color(p.accent)
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .padding(SPACE_12)
        .text_color(p.text)
        .cursor_color(p.accent)
        .selection_color(p.accent_soft)
        .style(st)
        .accessibility_label(placeholder);
    let _ = password;
    if let Some(cb) = on_change {
        ti = ti.on_change(move |v: String| cb.call(v));
    }
    let _ = ti;
}

#[tessera]
pub fn bare_input(
    value: String,
    placeholder: String,
    read_only: bool,
    size_dp: f64,
    weight: u16,
    family: Option<&'static str>,
    p: Palette,
    scale: f32,
    on_change: Option<CallbackWith<String, String>>,
) {
    let st = text_style(sp(size_dp, scale), weight, 1.45, family);
    let mut ti = text_input()
        .modifier(Modifier::new().fill_max_width())
        .initial_text(value)
        .read_only(read_only)
        .single_line(false)
        .show_scrollbar(false)
        .background_color(Color::TRANSPARENT)
        .focus_background_color(Color::TRANSPARENT)
        .border_width(Dp(0.0))
        .border_color(Color::TRANSPARENT)
        .focus_border_width(Dp(0.0))
        .focus_border_color(Color::TRANSPARENT)
        .padding(Dp(0.0))
        .text_color(p.text)
        .cursor_color(p.accent)
        .selection_color(p.accent_soft)
        .style(st)
        .accessibility_label(placeholder);
    if let Some(cb) = on_change {
        ti = ti.on_change(move |v: String| cb.call(v));
    }
    let _ = ti;
}

#[tessera]
pub fn search_field_bar(
    query: String,
    p: Palette,
    scale: f32,
    on_change: Option<CallbackWith<String, String>>,
    on_filter: Option<Callback>,
    on_close: Option<Callback>,
) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, SPACE_12),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let query = query.clone();
            surface()
                .modifier(Modifier::new().weight(1.0).height(DOCK_SIZE))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_PILL))
                .child(move || {
                    let query = query.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_size()
                                .padding_symmetric(SPACE_16, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon_vec(icons::SEARCH, Dp(18.0), p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            let mut ti = text_input()
                                .modifier(Modifier::new().weight(1.0))
                                .initial_text(query.clone())
                                .single_line(true)
                                .show_scrollbar(false)
                                .background_color(Color::TRANSPARENT)
                                .focus_background_color(Color::TRANSPARENT)
                                .border_width(Dp(0.0))
                                .border_color(Color::TRANSPARENT)
                                .focus_border_width(Dp(0.0))
                                .focus_border_color(Color::TRANSPARENT)
                                .padding(Dp(0.0))
                                .text_color(p.text)
                                .cursor_color(p.accent)
                                .selection_color(p.accent_soft)
                                .style(text_style(sp(FS_BODY, scale), 400, 1.3, Some("Inter")))
                                .accessibility_label("Search notes");
                            if let Some(cb) = on_change {
                                ti = ti.on_change(move |v: String| cb.call(v));
                            }
                            let _ = ti;
                            if let Some(fcb) = on_filter {
                                surface()
                                    .modifier(Modifier::new().size(Dp(34.0), Dp(34.0)))
                                    .style(SurfaceStyle::Filled {
                                        color: Color::TRANSPARENT,
                                    })
                                    .shape(Shape::rounded_rectangle(RADIUS_PILL))
                                    .content_alignment(Alignment::Center)
                                    .accessibility_label("Search filters")
                                    .on_click(move || fcb.call())
                                    .child(move || {
                                        icon_vec(icons::SLIDERS_HORIZONTAL, Dp(18.0), p.text_muted);
                                    });
                            }
                        });
                });

            if let Some(ccb) = on_close {
                spacer().modifier(Modifier::new().width(SPACE_8));
                surface()
                    .modifier(Modifier::new().size(DOCK_SIZE, DOCK_SIZE))
                    .style(SurfaceStyle::FilledOutlined {
                        fill_color: p.card,
                        border_color: p.divider,
                        border_width: Dp(1.0),
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_PILL))
                    .content_alignment(Alignment::Center)
                    .accessibility_label("Close search")
                    .on_click(move || ccb.call())
                    .child(move || {
                        icon_vec(icons::X, ICON_SIZE, p.text);
                    });
            }
        });
}
