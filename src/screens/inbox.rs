//! S43 Inbox: All caught up empty state, reminders grouped by date, filter popover.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    md3::lazy_list::lazy_column,
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Callback, Dp, Modifier, State, tessera};

#[tessera]
pub fn inbox_screen(app: State<AppState>, p: Palette, scale: f32) {
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let _ = lazy_column()
                .modifier(Modifier::new().fill_max_size())
                .content_padding(EDGE)
                .item_spacing(SPACE_12)
                .item(move || {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            txt(
                                "Inbox".into(),
                                FS_TITLE,
                                700,
                                p.text,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                            row()
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    ghost_icon(
                                        icons::FILTER,
                                        p.text_muted,
                                        "Filter".into(),
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.inbox_filter_open = !s.inbox_filter_open
                                            })
                                        })),
                                    );
                                    text_action(
                                        "Mark all read".into(),
                                        p.accent,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                for n in &mut s.notifications {
                                                    n.read = true;
                                                }
                                                s.persist_workspace();
                                            });
                                        })),
                                    );
                                });
                        });
                })
                .item(move || {
                    let items = app.with(|s| {
                        s.notifications
                            .iter()
                            .filter(|n| match s.inbox_filter {
                                1 => !n.read && !n.archived,
                                2 => n.archived,
                                _ => !n.archived,
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                    });
                    if items.is_empty() {
                        empty_state(
                            icons::INBOX,
                            "All caught up".into(),
                            "Local reminders and task notifications appear here.".into(),
                            p,
                            scale,
                        );
                    } else {
                        grouped_list(p, move || {
                            let items = app.with(|s| {
                                s.notifications
                                    .iter()
                                    .filter(|n| match s.inbox_filter {
                                        1 => !n.read && !n.archived,
                                        2 => n.archived,
                                        _ => !n.archived,
                                    })
                                    .cloned()
                                    .collect::<Vec<_>>()
                            });
                            let len = items.len();
                            for (idx, n) in items.into_iter().enumerate() {
                                let nid = n.id.clone();
                                list_row(
                                    n.title,
                                    Some(n.body),
                                    Some(if n.read { icons::BELL_OFF } else { icons::BELL }),
                                    None,
                                    if n.read { None } else { Some("New".into()) },
                                    false,
                                    false,
                                    idx + 1 < len,
                                    p,
                                    scale,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| {
                                            if let Some(item) =
                                                s.notifications.iter_mut().find(|x| x.id == nid)
                                            {
                                                item.read = true;
                                            }
                                            s.persist_workspace();
                                        });
                                    })),
                                );
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });

            if app.with(|s| s.inbox_filter_open) {
                popover_card(
                    Alignment::TopEnd,
                    Dp(56.0),
                    Dp(0.0),
                    Dp(190.0),
                    p,
                    Some(Callback::new(move || {
                        app.with_mut(|s| s.inbox_filter_open = false)
                    })),
                    move || {
                        let mode = app.with(|s| s.inbox_filter);
                        for (idx, lbl) in [(0, "All"), (1, "Unread"), (2, "Archived")] {
                            list_row(
                                lbl.into(),
                                None,
                                Some(if mode == idx {
                                    icons::CHECK
                                } else {
                                    icons::INBOX
                                }),
                                None,
                                None,
                                false,
                                false,
                                idx < 2,
                                p,
                                scale,
                                Some(Callback::new(move || {
                                    app.with_mut(|s| {
                                        s.inbox_filter = idx;
                                        s.inbox_filter_open = false;
                                    })
                                })),
                            );
                        }
                    },
                );
            }
        });
}
