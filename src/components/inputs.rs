//! Borderless/clean inputs using Tessera's text_input IME core with custom visual chrome.

use crate::components::primitives::{icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment},
    boxed::boxed,
    md3::{
        surface::{SurfaceStyle, surface},
        text_input::{TextInputController, text_input},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{
    Callback, CallbackWith, Color, Dp, Modifier, remember, remember_with_key, tessera,
};

/// Detect whether `next` differs from `prev` by inserting a newline (`'\n'`).
/// Returns the byte offset in `prev` where the newline was inserted.
pub fn find_inserted_newline(prev: &str, next: &str) -> Option<usize> {
    if next.len() <= prev.len() {
        return None;
    }
    let pb = prev.as_bytes();
    let nb = next.as_bytes();
    let mut prefix = 0usize;
    while prefix < pb.len() && prefix < nb.len() && pb[prefix] == nb[prefix] {
        prefix += 1;
    }
    while prefix > 0 && !prev.is_char_boundary(prefix) {
        prefix -= 1;
    }
    let mut suffix = 0usize;
    while suffix < pb.len().saturating_sub(prefix)
        && suffix < nb.len().saturating_sub(prefix)
        && pb[pb.len() - 1 - suffix] == nb[nb.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let inserted = &next[prefix..next.len() - suffix];
    if let Some(nl_rel) = inserted.find('\n') {
        let split_pos = prefix + nl_rel;
        if prev.is_char_boundary(split_pos) {
            return Some(split_pos);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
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
    let show_ph = value.is_empty() && !placeholder.is_empty();
    let ph_text = placeholder.clone();
    let st = text_style(sp(font_size, scale), 400, 1.35, family);
    boxed()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let ph_text = ph_text.clone();
            let mut ti = text_input()
                .modifier(Modifier::new().fill_max_width())
                .initial_text(value.clone())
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
                .accessibility_label(placeholder.clone());
            let _ = password;
            if let Some(cb) = on_change {
                ti = ti.on_change(move |v: String| cb.call(v));
            }
            let _ = ti;
            if show_ph {
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .align(if single_line {
                                Alignment::CenterStart
                            } else {
                                Alignment::TopStart
                            })
                            .padding_symmetric(SPACE_12, SPACE_12),
                    )
                    .children(move || {
                        let mut t = txt(
                            ph_text.clone(),
                            font_size,
                            400,
                            Color::new(p.text_muted.r, p.text_muted.g, p.text_muted.b, 0.72),
                            scale,
                        )
                        .single_line(single_line);
                        if let Some(fam) = family {
                            t = t.family(fam);
                        }
                        let _ = t;
                    });
            }
        });
}

#[allow(clippy::too_many_arguments)]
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
    sync_key: Option<String>,
    sync_rev: Option<u64>,
    auto_focus: Option<bool>,
    single_line: Option<bool>,
    on_submit: Option<Callback>,
    on_enter_split: Option<CallbackWith<usize, String>>,
) {
    let sz = sp(size_dp, scale);
    let lh = Dp(sz.0 * 1.45);
    let st = text_style(sz, weight, 1.45, family);
    let key = sync_key.unwrap_or_default();
    let rev = sync_rev.unwrap_or(0);
    let is_single = single_line.unwrap_or(false);

    let prev_text = remember(|| value.clone());
    let controller = if !key.is_empty() {
        let init_text = value.clone();
        let c = remember_with_key(key.clone(), move || {
            let mut ctrl = TextInputController::new(sz, Some(lh));
            ctrl.set_text(&init_text);
            ctrl
        });
        let last_key = remember(|| key.clone());
        let last_rev = remember(|| rev);
        if last_key.with(|k| k != &key) || last_rev.get() != rev {
            c.with_mut(|ctrl| ctrl.set_text(&value));
            prev_text.set(value.clone());
            last_key.set(key.clone());
            last_rev.set(rev);
        }
        let want_focus = auto_focus.unwrap_or(false);
        let prev_want_focus = remember(|| false);
        let focus_countdown = remember(|| 0u8);
        if want_focus && !prev_want_focus.get() {
            focus_countdown.set(2);
        }
        let rem = focus_countdown.get();
        if rem > 0 {
            c.with(|ctrl| ctrl.request_focus());
            focus_countdown.set(rem - 1);
        }
        prev_want_focus.set(want_focus);
        Some(c)
    } else {
        None
    };

    let show_ph = value.is_empty() && !placeholder.is_empty();
    let ph_text = placeholder.clone();
    boxed()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let ph_text = ph_text.clone();
            if show_ph {
                let mut t = txt(
                    ph_text,
                    size_dp,
                    weight,
                    Color::new(p.text_muted.r, p.text_muted.g, p.text_muted.b, 0.72),
                    scale,
                )
                .single_line(is_single);
                if let Some(fam) = family {
                    t = t.family(fam);
                }
                let _ = t;
            }
            let mut ti = text_input()
                .modifier(Modifier::new().fill_max_width())
                .read_only(read_only)
                .single_line(is_single)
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
                .accessibility_label(placeholder.clone());

            if let Some(c) = controller {
                ti = ti.controller(c);
            } else {
                ti = ti.initial_text(value.clone());
            }
            if let Some(sub) = on_submit {
                ti = ti.on_submit(move || sub.call());
            }
            if let Some(cb) = on_change {
                ti = ti.on_change(move |v: String| {
                    if let Some(split_cb) = on_enter_split {
                        let prev = prev_text.get();
                        if let Some(pos) = find_inserted_newline(&prev, &v) {
                            let out = split_cb.call(pos);
                            prev_text.set(out.clone());
                            return out;
                        }
                    }
                    let out = cb.call(v);
                    prev_text.set(out.clone());
                    out
                });
            }
            let _ = ti;
        });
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
                .shape(Shape::rounded_rectangle(Dp(20.0)))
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
                                    .shape(Shape::rounded_rectangle(Dp(20.0)))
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
                    .shape(Shape::rounded_rectangle(Dp(20.0)))
                    .content_alignment(Alignment::Center)
                    .accessibility_label("Close search")
                    .on_click(move || ccb.call())
                    .child(move || {
                        icon_vec(icons::X, ICON_SIZE, p.text);
                    });
            }
        });
}
