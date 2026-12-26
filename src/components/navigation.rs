//! TopPills (avatar + expanded Home + Chats + Inbox), FloatingDock, PageTopBar.

use crate::components::buttons::ghost_icon;
use crate::components::controls::avatar;
use crate::components::primitives::{icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::Route;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    md3::surface::{SurfaceStyle, surface},
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Dp, Modifier, tessera};

#[tessera]
pub fn top_pills(
    initial: String,
    route: Route,
    unread_count: usize,
    p: Palette,
    scale: f32,
    on_avatar: Option<Callback>,
    on_home: Option<Callback>,
    on_chats: Option<Callback>,
    on_inbox: Option<Callback>,
) {
    let is_home = matches!(route, Route::Home);
    let is_inbox = matches!(route, Route::Inbox);

    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, SPACE_8),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            avatar(initial.clone(), TOP_PILL_H, p, scale).on_click_optional(on_avatar);
            spacer().modifier(Modifier::new().width(TOP_PILL_GAP));

            // Expanded Home pill (or round when inactive)
            let mut home_pill = surface()
                .modifier(Modifier::new().height(TOP_PILL_H))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: if is_home { p.pill_active } else { p.pill },
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(Dp(20.0)))
                .content_alignment(Alignment::Center)
                .accessibility_label("Home");
            if let Some(cb) = on_home {
                home_pill = home_pill.on_click(move || cb.call());
            }
            home_pill.child(move || {
                row()
                    .modifier(Modifier::new().padding_symmetric(SPACE_16, Dp(0.0)))
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        icon_vec(
                            icons::HOME,
                            Dp(18.0),
                            if is_home { p.text } else { p.text_muted },
                        );
                        if is_home {
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            txt("Home".into(), FS_SECTION, 600, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                        }
                    });
            });

            spacer().modifier(Modifier::new().width(TOP_PILL_GAP));

            // Round Chats pill
            let mut chats = surface()
                .modifier(Modifier::new().size(Dp(52.0), TOP_PILL_H))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.pill,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(Dp(20.0)))
                .content_alignment(Alignment::Center)
                .accessibility_label("Chats");
            if let Some(cb) = on_chats {
                chats = chats.on_click(move || cb.call());
            }
            chats.child(move || {
                icon_vec(icons::MESSAGE_CIRCLE, Dp(18.0), p.text_muted);
            });

            spacer().modifier(Modifier::new().width(TOP_PILL_GAP));

            // Round Inbox pill (with tiny red unread dot if unread > 0)
            let mut inbox = surface()
                .modifier(Modifier::new().size(Dp(52.0), TOP_PILL_H))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: if is_inbox { p.pill_active } else { p.pill },
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(Dp(20.0)))
                .content_alignment(Alignment::Center)
                .accessibility_label("Inbox");
            if let Some(cb) = on_inbox {
                inbox = inbox.on_click(move || cb.call());
            }
            inbox.child(move || {
                boxed().children(move || {
                    icon_vec(
                        icons::INBOX,
                        Dp(18.0),
                        if is_inbox { p.text } else { p.text_muted },
                    );
                    if unread_count > 0 {
                        surface()
                            .modifier(
                                Modifier::new()
                                    .size(Dp(7.0), Dp(7.0))
                                    .align(Alignment::TopEnd),
                            )
                            .style(SurfaceStyle::Filled { color: p.danger })
                            .shape(Shape::Ellipse);
                    }
                });
            });
        });
}

#[tessera]
pub fn floating_dock(
    p: Palette,
    scale: f32,
    on_search: Option<Callback>,
    on_ask: Option<Callback>,
    on_new: Option<Callback>,
) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, SPACE_12),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let mut s_btn = surface()
                .modifier(Modifier::new().size(DOCK_SIZE, DOCK_SIZE))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::Ellipse)
                .content_alignment(Alignment::Center)
                .accessibility_label("Search");
            if let Some(cb) = on_search {
                s_btn = s_btn.on_click(move || cb.call());
            }
            s_btn.child(move || {
                icon_vec(icons::SEARCH, ICON_SIZE, p.text);
            });

            spacer().modifier(Modifier::new().width(SPACE_12));

            let mut ask_btn = surface()
                .modifier(Modifier::new().weight(1.0).height(DOCK_SIZE))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(Dp(24.0)))
                .accessibility_label("Ask Assistant");
            if let Some(cb) = on_ask {
                ask_btn = ask_btn.on_click(move || cb.call());
            }
            ask_btn.child(move || {
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_size()
                            .padding_symmetric(SPACE_16, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        icon_vec(icons::SPARKLES, Dp(18.0), p.text_muted);
                        spacer().modifier(Modifier::new().width(SPACE_8));
                        txt("Ask".into(), FS_BODY, 400, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        icon_vec(icons::MIC, Dp(18.0), p.text_muted);
                    });
            });

            spacer().modifier(Modifier::new().width(SPACE_12));

            let mut new_btn = surface()
                .modifier(Modifier::new().size(DOCK_SIZE, DOCK_SIZE))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::Ellipse)
                .content_alignment(Alignment::Center)
                .accessibility_label("New");
            if let Some(cb) = on_new {
                new_btn = new_btn.on_click(move || cb.call());
            }
            new_btn.child(move || {
                icon_vec(icons::SQUARE_PEN, ICON_SIZE, p.text);
            });
        });
}

#[tessera]
pub fn page_top_bar(
    location_label: String,
    locked: bool,
    p: Palette,
    scale: f32,
    on_back: Option<Callback>,
    on_location: Option<Callback>,
    on_share: Option<Callback>,
    on_more: Option<Callback>,
) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(Dp(52.0))
                .padding_symmetric(SPACE_8, Dp(0.0)),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click_optional(on_back);

            let mut loc = surface()
                .modifier(Modifier::new().height(Dp(32.0)))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.pill,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(Dp(20.0)))
                .content_alignment(Alignment::Center);
            if let Some(cb) = on_location {
                loc = loc.on_click(move || cb.call());
            }
            let location_label = location_label.clone();
            loc.child(move || {
                let location_label = location_label.clone();
                row()
                    .modifier(Modifier::new().padding_symmetric(SPACE_12, Dp(0.0)))
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let location_label = location_label.clone();
                        if locked {
                            icon_vec(icons::LOCK, Dp(13.0), p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_4));
                        }
                        txt(location_label.clone(), FS_SECTION, 500, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().width(SPACE_4));
                        icon_vec(icons::CHEVRON_RIGHT, Dp(13.0), p.text_muted);
                    });
            });

            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(icons::SHARE, p.text, "Share".into()).on_click_optional(on_share);
                    ghost_icon(icons::MORE_HORIZONTAL, p.text, "Actions".into())
                        .on_click_optional(on_more);
                });
        });
}
