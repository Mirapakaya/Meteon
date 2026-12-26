//! BottomSheet (r16 top, 36x4 handle), PopoverMenu, Dialog, Toast (with Undo).

use crate::components::primitives::{hline, txt};
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::surface::{SurfaceStyle, surface},
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Color, Dp, Modifier, RenderSlot};

pub fn bottom_sheet(
    title: Option<String>,
    p: Palette,
    scale: f32,
    on_dismiss: Option<Callback>,
    children: impl Fn() + Send + Sync + 'static,
) {
    let slot = RenderSlot::new(children);
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let title = title.clone();
            let mut scrim = surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: p.scrim });
            if let Some(cb) = on_dismiss {
                scrim = scrim.on_click(move || cb.call());
            }
            let _ = scrim;
            surface()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .align(Alignment::BottomCenter),
                )
                .style(SurfaceStyle::Filled { color: p.bg })
                .shape(Shape::rounded_rectangle(RADIUS_16))
                .child(move || {
                    let title = title.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let title = title.clone();
                            row()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(Dp(0.0), SPACE_8),
                                )
                                .main_axis_alignment(MainAxisAlignment::Center)
                                .children(move || {
                                    surface()
                                        .modifier(Modifier::new().size(HANDLE_W, HANDLE_H))
                                        .style(SurfaceStyle::Filled { color: p.divider })
                                        .shape(Shape::rounded_rectangle(RADIUS_PILL));
                                });
                            if let Some(t) = title.clone() {
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .padding_symmetric(EDGE, SPACE_8),
                                    )
                                    .main_axis_alignment(MainAxisAlignment::Center)
                                    .children(move || {
                                        txt(
                                            t.clone(),
                                            FS_SHEET_TITLE,
                                            600,
                                            p.text,
                                            Some("Inter"),
                                            Some(true),
                                            scale,
                                        );
                                    });
                            }
                            column()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(EDGE, SPACE_12),
                                )
                                .children(move || slot.render());
                        });
                });
        });
}

pub fn popover_card(
    align: Alignment,
    pad_top: Dp,
    pad_bottom: Dp,
    width: Dp,
    p: Palette,
    on_dismiss: Option<Callback>,
    children: impl Fn() + Send + Sync + 'static,
) {
    let slot = RenderSlot::new(children);
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let mut scrim =
                surface()
                    .modifier(Modifier::new().fill_max_size())
                    .style(SurfaceStyle::Filled {
                        color: Color::new(0.0, 0.0, 0.0, 0.14),
                    });
            if let Some(cb) = on_dismiss {
                scrim = scrim.on_click(move || cb.call());
            }
            let _ = scrim;
            column()
                .modifier(
                    Modifier::new()
                        .align(align)
                        .padding_symmetric(EDGE, Dp(0.0)),
                )
                .children(move || {
                    if pad_top.0 > 0.0 {
                        spacer().modifier(Modifier::new().height(pad_top));
                    }
                    surface()
                        .modifier(Modifier::new().width(width))
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_12))
                        .child(move || {
                            column()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(Dp(0.0), SPACE_4),
                                )
                                .children(move || slot.render());
                        });
                    if pad_bottom.0 > 0.0 {
                        spacer().modifier(Modifier::new().height(pad_bottom));
                    }
                });
        });
}

#[allow(clippy::too_many_arguments)]
pub fn modal_dialog(
    title: String,
    message: String,
    confirm_label: String,
    danger: bool,
    p: Palette,
    scale: f32,
    on_confirm: Option<Callback>,
    on_cancel: Option<Callback>,
) {
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let title = title.clone();
            let message = message.clone();
            let confirm_label = confirm_label.clone();
            let mut scrim = surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: p.scrim });
            if let Some(cb) = on_cancel {
                scrim = scrim.on_click(move || cb.call());
            }
            let _ = scrim;
            surface()
                .modifier(Modifier::new().width(Dp(310.0)).align(Alignment::Center))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_16))
                .child(move || {
                    let title = title.clone();
                    let message = message.clone();
                    let confirm_label = confirm_label.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_20))
                        .children(move || {
                            let confirm_label = confirm_label.clone();
                            txt(
                                title.clone(),
                                FS_H3,
                                600,
                                p.text,
                                Some("Inter"),
                                Some(false),
                                scale,
                            );
                            spacer().modifier(Modifier::new().height(SPACE_8));
                            txt(
                                message.clone(),
                                FS_SECTION,
                                400,
                                p.text_muted,
                                Some("Inter"),
                                Some(false),
                                scale,
                            );
                            spacer().modifier(Modifier::new().height(SPACE_16));
                            hline(p.divider);
                            spacer().modifier(Modifier::new().height(SPACE_12));
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .main_axis_alignment(MainAxisAlignment::End)
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    let confirm_label = confirm_label.clone();
                                    let mut cancel = surface()
                                        .modifier(Modifier::new().height(Dp(36.0)))
                                        .style(SurfaceStyle::Filled { color: p.pill })
                                        .shape(Shape::rounded_rectangle(RADIUS_8))
                                        .content_alignment(Alignment::Center);
                                    if let Some(cb) = on_cancel {
                                        cancel = cancel.on_click(move || cb.call());
                                    }
                                    cancel.child(move || {
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .padding_symmetric(SPACE_12, Dp(0.0)),
                                            )
                                            .children(move || {
                                                txt(
                                                    "Cancel".into(),
                                                    FS_SECTION,
                                                    500,
                                                    p.text,
                                                    Some("Inter"),
                                                    Some(true),
                                                    scale,
                                                );
                                            });
                                    });
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                    let mut ok = surface()
                                        .modifier(Modifier::new().height(Dp(36.0)))
                                        .style(SurfaceStyle::Filled {
                                            color: if danger { p.danger } else { p.accent },
                                        })
                                        .shape(Shape::rounded_rectangle(RADIUS_8))
                                        .content_alignment(Alignment::Center);
                                    if let Some(cb) = on_confirm {
                                        ok = ok.on_click(move || cb.call());
                                    }
                                    ok.child(move || {
                                        let confirm_label = confirm_label.clone();
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .padding_symmetric(SPACE_12, Dp(0.0)),
                                            )
                                            .children(move || {
                                                txt(
                                                    confirm_label.clone(),
                                                    FS_SECTION,
                                                    600,
                                                    p.on_accent,
                                                    Some("Inter"),
                                                    Some(true),
                                                    scale,
                                                );
                                            });
                                    });
                                });
                        });
                });
        });
}

pub fn toast_bar(
    message: String,
    p: Palette,
    scale: f32,
    on_undo: Option<Callback>,
    on_dismiss: Option<Callback>,
) {
    column()
        .modifier(Modifier::new().align(Alignment::BottomCenter))
        .children(move || {
            let message = message.clone();
            let mut bar = surface()
                .style(SurfaceStyle::Filled {
                    color: if p.is_dark { p.card } else { p.text },
                })
                .shape(Shape::rounded_rectangle(RADIUS_12));
            if let Some(cb) = on_dismiss {
                bar = bar.on_click(move || cb.call());
            }
            let fg = if p.is_dark { p.text } else { p.on_accent };
            bar.child(move || {
                let message = message.clone();
                row()
                    .modifier(Modifier::new().padding_symmetric(SPACE_16, SPACE_12))
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        txt(
                            message.clone(),
                            FS_SECTION,
                            500,
                            fg,
                            Some("Inter"),
                            Some(true),
                            scale,
                        );
                        if let Some(ucb) = on_undo {
                            spacer().modifier(Modifier::new().width(SPACE_16));
                            surface()
                                .style(SurfaceStyle::Filled {
                                    color: Color::TRANSPARENT,
                                })
                                .on_click(move || ucb.call())
                                .child(move || {
                                    txt(
                                        "Undo".into(),
                                        FS_SECTION,
                                        600,
                                        p.accent,
                                        Some("Inter"),
                                        Some(true),
                                        scale,
                                    );
                                });
                        }
                    });
            });
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}
