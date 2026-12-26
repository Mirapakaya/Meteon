//! SectionHeader, ListRow (44h/48touch, icon x=16, label x=54), TreeRow, GroupedList, RecentCard.

use crate::components::primitives::{hline_inset, icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::surface::{SurfaceStyle, surface},
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Color, Dp, Modifier, RenderSlot};

pub fn section_header(
    label: String,
    expanded: Option<bool>,
    p: Palette,
    scale: f32,
    on_toggle: Option<Callback>,
    on_more: Option<Callback>,
) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, SPACE_8),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let label = label.clone();
            let mut left = surface()
                .style(SurfaceStyle::Filled {
                    color: Color::TRANSPARENT,
                })
                .shape(Shape::rounded_rectangle(RADIUS_8));
            if let Some(cb) = on_toggle {
                left = left.on_click(move || cb.call());
            }
            left.child(move || {
                let label = label.clone();
                row()
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        txt(
                            label.clone(),
                            FS_SECTION,
                            500,
                            p.text_muted,
                            Some("Inter"),
                            Some(true),
                            scale,
                        );
                        if let Some(is_exp) = expanded {
                            spacer().modifier(Modifier::new().width(SPACE_4));
                            icon_vec(
                                if is_exp {
                                    icons::CHEVRON_DOWN
                                } else {
                                    icons::CHEVRON_RIGHT
                                },
                                Dp(14.0),
                                p.text_muted,
                            );
                        }
                    });
            });

            if let Some(cb) = on_more {
                surface()
                    .modifier(Modifier::new().size(Dp(32.0), Dp(32.0)))
                    .style(SurfaceStyle::Filled {
                        color: Color::TRANSPARENT,
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_PILL))
                    .content_alignment(Alignment::Center)
                    .accessibility_label("More options")
                    .on_click(move || cb.call())
                    .child(move || {
                        icon_vec(icons::MORE_HORIZONTAL, Dp(18.0), p.text_muted);
                    });
            }
        });
}

#[allow(clippy::too_many_arguments)]
pub fn list_row(
    title: String,
    subtitle: Option<String>,
    leading_svg: Option<&'static [u8]>,
    leading_emoji: Option<String>,
    trailing_text: Option<String>,
    show_chevron: bool,
    danger: bool,
    show_divider: bool,
    p: Palette,
    scale: f32,
    on_click: Option<Callback>,
) {
    let fg = if danger { p.danger } else { p.text };
    let icon_tint = if danger { p.danger } else { p.text_muted };
    let has_lead = leading_svg.is_some() || leading_emoji.is_some();
    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let title = title.clone();
            let subtitle = subtitle.clone();
            let leading_emoji = leading_emoji.clone();
            let trailing_text = trailing_text.clone();
            let mut s = surface()
                .modifier(Modifier::new().fill_max_width().height(TOUCH_MIN))
                .style(SurfaceStyle::Filled {
                    color: Color::TRANSPARENT,
                })
                .content_alignment(Alignment::CenterStart);
            if let Some(cb) = on_click {
                s = s.on_click(move || cb.call());
            }
            s.child(move || {
                let title = title.clone();
                let subtitle = subtitle.clone();
                let leading_emoji = leading_emoji.clone();
                let trailing_text = trailing_text.clone();
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .padding_symmetric(EDGE, SPACE_8),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let title = title.clone();
                        let subtitle = subtitle.clone();
                        let leading_emoji = leading_emoji.clone();
                        let trailing_text = trailing_text.clone();
                        if let Some(em) = leading_emoji.clone()
                            && !em.trim().is_empty()
                        {
                            surface()
                                .modifier(Modifier::new().size(ICON_SIZE, ICON_SIZE))
                                .style(SurfaceStyle::Filled {
                                    color: Color::TRANSPARENT,
                                })
                                .content_alignment(Alignment::Center)
                                .child(move || {
                                    txt(em.clone(), 17.0, 400, fg, None, Some(true), scale);
                                });
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                        } else if let Some(svg) = leading_svg {
                            icon_vec(svg, ICON_SIZE, icon_tint);
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                        }

                        column()
                            .modifier(Modifier::new().weight(1.0))
                            .children(move || {
                                txt(
                                    title.clone(),
                                    FS_BODY,
                                    400,
                                    fg,
                                    Some("Inter"),
                                    Some(true),
                                    scale,
                                );
                                if let Some(sub) = subtitle.clone() {
                                    spacer().modifier(Modifier::new().height(SPACE_2));
                                    txt(
                                        sub,
                                        FS_CAPTION,
                                        400,
                                        p.text_muted,
                                        Some("Inter"),
                                        Some(true),
                                        scale,
                                    );
                                }
                            });

                        if let Some(tr) = trailing_text.clone() {
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            txt(
                                tr,
                                FS_SECTION,
                                400,
                                p.text_muted,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        }
                        if show_chevron {
                            spacer().modifier(Modifier::new().width(SPACE_6));
                            icon_vec(icons::CHEVRON_RIGHT, Dp(16.0), p.text_muted);
                        }
                    });
            });
            if show_divider {
                hline_inset(p.divider, Dp(if has_lead { 54.0 } else { 16.0 }));
            }
        });
}

#[allow(clippy::too_many_arguments)]
pub fn tree_row(
    title: String,
    emoji: Option<String>,
    depth: usize,
    has_children: bool,
    expanded: bool,
    p: Palette,
    scale: f32,
    on_toggle: Option<Callback>,
    on_open: Option<Callback>,
) {
    let indent = Dp((depth as f64) * 20.0);
    let mut s = surface()
        .modifier(Modifier::new().fill_max_width().height(ROW_HEIGHT))
        .style(SurfaceStyle::Filled {
            color: Color::TRANSPARENT,
        })
        .content_alignment(Alignment::CenterStart);
    if let Some(cb) = on_open {
        s = s.on_click(move || cb.call());
    }
    s.child(move || {
        let title = title.clone();
        let emoji = emoji.clone();
        row()
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(EDGE, Dp(0.0)),
            )
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                if indent.0 > 0.0 {
                    spacer().modifier(Modifier::new().width(indent));
                }
                if has_children {
                    let mut chev = surface()
                        .modifier(Modifier::new().size(Dp(24.0), Dp(28.0)))
                        .style(SurfaceStyle::Filled {
                            color: Color::TRANSPARENT,
                        })
                        .content_alignment(Alignment::Center);
                    if let Some(cb) = on_toggle {
                        chev = chev.on_click(move || cb.call());
                    }
                    chev.child(move || {
                        icon_vec(
                            if expanded {
                                icons::CHEVRON_DOWN
                            } else {
                                icons::CHEVRON_RIGHT
                            },
                            Dp(14.0),
                            p.text_muted,
                        );
                    });
                    spacer().modifier(Modifier::new().width(SPACE_4));
                }
                if let Some(em) = emoji.clone()
                    && !em.trim().is_empty()
                {
                    txt(em, 17.0, 400, p.text, None, Some(true), scale);
                } else {
                    icon_vec(icons::FILE_TEXT, ICON_SIZE, p.text_muted);
                }
                spacer().modifier(Modifier::new().width(SPACE_12));
                txt(
                    title.clone(),
                    FS_BODY,
                    400,
                    p.text,
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            });
    });
}

pub fn grouped_list(p: Palette, children: impl Fn() + Send + Sync + 'static) {
    let slot = RenderSlot::new(children);
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .child(move || {
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || slot.render());
        });
}

pub fn recent_card(
    title: String,
    emoji: Option<String>,
    cover_color: Color,
    p: Palette,
    scale: f32,
    on_click: Option<Callback>,
) {
    let mut s = surface()
        .modifier(Modifier::new().size(RECENT_CARD_SIZE, RECENT_CARD_SIZE))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12));
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    s.child(move || {
        let title = title.clone();
        let emoji = emoji.clone();
        column()
            .modifier(Modifier::new().fill_max_size())
            .children(move || {
                let title = title.clone();
                let emoji = emoji.clone();
                surface()
                    .modifier(Modifier::new().fill_max_width().height(Dp(56.0)))
                    .style(SurfaceStyle::Filled { color: cover_color });
                column()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .weight(1.0)
                            .padding_all(SPACE_12),
                    )
                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .children(move || {
                        if let Some(em) = emoji.clone()
                            && !em.trim().is_empty()
                        {
                            txt(em, 22.0, 400, p.text, None, Some(true), scale);
                        } else {
                            icon_vec(icons::FILE_TEXT, ICON_SIZE, p.text_muted);
                        }
                        txt(
                            title.clone(),
                            FS_SECTION,
                            500,
                            p.text,
                            Some("Inter"),
                            Some(true),
                            scale,
                        );
                    });
            });
    });
}
