//! S43 Inbox: OS notification permission status, + Reminder quick sheet (AlarmManager),
//! All / Unread / Archived filters, read / archive / restore / delete / open page.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{Route, model::NotificationItem};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    flow_row::flow_row,
    md3::{lazy_list::lazy_column, scrollable::ScrollBarBehavior},
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
fn inbox_row(
    app: State<AppState>,
    item: NotificationItem,
    show_divider: bool,
    p: Palette,
    scale: f32,
) {
    let nid_read = item.id.clone();
    let nid_arch = item.id.clone();
    let nid_del = item.id.clone();
    let page_opt = item.page_id.clone();
    let is_read = item.read;
    let is_arch = item.archived;
    let title = item.title.clone();
    let body = item.body.clone();

    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let nid_read = nid_read.clone();
            let nid_arch = nid_arch.clone();
            let nid_del = nid_del.clone();
            let page_opt = page_opt.clone();
            let title = title.clone();
            let body = body.clone();
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .padding_symmetric(SPACE_12, SPACE_8),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let nid_read = nid_read.clone();
                    let nid_arch = nid_arch.clone();
                    let nid_del = nid_del.clone();
                    let page_opt = page_opt.clone();
                    let page_opt_btn = page_opt.clone();
                    let title = title.clone();
                    let body = body.clone();
                    icon_vec(
                        if is_read {
                            icons::BELL_OFF
                        } else {
                            icons::BELL
                        },
                        ICON_SIZE,
                        if is_read { p.text_muted } else { p.accent },
                    );
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .children(move || {
                            let title = title.clone();
                            let body = body.clone();

                            txt(
                                title,
                                FS_SECTION,
                                if is_read { 400 } else { 600 },
                                p.text,
                                scale,
                            )
                            .family("Inter")
                            .single_line(true);
                            if !body.trim().is_empty() {
                                spacer().modifier(Modifier::new().height(Dp(2.0)));
                                txt(body, FS_CAPTION, 400, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                            }
                        });
                    if let Some(pid) = page_opt_btn.clone() {
                        ghost_icon(icons::EXTERNAL_LINK, p.accent, "Open".into()).on_click(
                            move || {
                                app.with_mut(|s| {
                                    s.mark_notification_read(&nid_read);
                                    s.navigate(Route::Page(pid.clone()));
                                });
                            },
                        );
                    } else if !is_read {
                        text_action("Read".into(), p.accent, scale).on_click(move || {
                            app.with_mut(|s| s.mark_notification_read(&nid_read));
                        });
                    }
                    ghost_icon(
                        icons::ARCHIVE,
                        p.text_muted,
                        if is_arch { "Restore" } else { "Archive" }.into(),
                    )
                    .on_click(move || {
                        app.with_mut(|s| s.toggle_notification_archived(&nid_arch));
                    });
                    ghost_icon(icons::TRASH_2, p.danger, "Delete".into()).on_click(move || {
                        app.with_mut(|s| s.delete_notification(&nid_del));
                    });
                });
            if show_divider {
                hline_inset(p.divider, Dp(44.0));
            }
        });
}

#[tessera]
pub fn inbox_screen(app: State<AppState>, p: Palette, scale: f32) {
    let has_os_perm = crate::platform::android::has_notification_permission();
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let _ = lazy_column()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_size())
                .content_padding(EDGE)
                .item_spacing(SPACE_12)
                .item(move || {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            txt("Inbox".into(), FS_TITLE, 700, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            row()
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    ghost_icon(icons::PLUS, p.accent, "New reminder".into())
                                        .on_click(move || {
                                            app.with_mut(|s| s.inbox_new_reminder_open = true);
                                        });
                                    ghost_icon(icons::FILTER, p.text_muted, "Filter".into())
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.inbox_filter_open = !s.inbox_filter_open;
                                            });
                                        });
                                    text_action("Read all".into(), p.accent, scale).on_click(
                                        move || {
                                            app.with_mut(|s| s.mark_all_notifications_read());
                                        },
                                    );
                                });
                        });
                })
                .item(move || {
                    if !has_os_perm {
                        grouped_list(p).children(move || {
                            row()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(SPACE_12, SPACE_12),
                                )
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    icon_vec(icons::BELL, ICON_SIZE, p.accent);
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                    column()
                                        .modifier(Modifier::new().weight(1.0))
                                        .children(move || {
                                            txt(
                                                "Enable reminder notifications".into(),
                                                FS_SECTION,
                                                600,
                                                p.text,
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(true);
                                            txt(
                                                "Required on Android 13+ for local alerts".into(),
                                                FS_CAPTION,
                                                400,
                                                p.text_muted,
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(true);
                                        });
                                    compact_pill_button("Allow".into(), true, p, scale).on_click(
                                        move || {
                                            crate::platform::android::request_notification_permission();
                                        },
                                    );
                                });
                        });
                    }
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
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let items = items.clone();
                            if items.is_empty() {
                                empty_state(
                                    icons::INBOX,
                                    "All caught up".into(),
                                    "Local reminders and due tasks appear here.".into(),
                                    p,
                                    scale,
                                );
                            } else {
                                grouped_list(p).children(move || {
                                    let len = items.len();
                                    for (idx, n) in items.iter().cloned().enumerate() {
                                        inbox_row(app, n, idx + 1 < len, p, scale);
                                    }
                                });
                            }
                            spacer().modifier(Modifier::new().height(Dp(96.0)));
                        });
                });

            if app.with(|s| s.inbox_filter_open) {
                popover_card(Alignment::TopEnd, Dp(56.0), Dp(0.0), Dp(190.0), p)
                    .on_dismiss(move || app.with_mut(|s| s.inbox_filter_open = false))
                    .children(move || {
                        let mode = app.with(|s| s.inbox_filter);
                        for (idx, lbl) in [(0, "All"), (1, "Unread"), (2, "Archived")] {
                            list_row(lbl.into(), false, false, idx < 2, p, scale)
                                .leading_svg(if mode == idx {
                                    icons::CHECK
                                } else {
                                    icons::INBOX
                                })
                                .on_click(move || {
                                    app.with_mut(|s| {
                                        s.inbox_filter = idx;
                                        s.inbox_filter_open = false;
                                    });
                                });
                        }
                    });
            }


        });
}

#[tessera]
fn new_reminder_sheet(app: State<AppState>, p: Palette, scale: f32) {
    let (title, body, delay_idx) = app.with(|s| {
        (
            s.reminder_draft_title.clone(),
            s.reminder_draft_body.clone(),
            s.reminder_delay_idx,
        )
    });
    bottom_sheet(p, scale)
        .title("New local reminder".into())
        .on_dismiss(move || app.with_mut(|s| s.inbox_new_reminder_open = false))
        .children(move || {
            let title = title.clone();
            let body = body.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let title = title.clone();
                    let body = body.clone();
                    bare_input(
                        title,
                        "Reminder title…".into(),
                        false,
                        FS_BODY,
                        500,
                        p,
                        scale,
                    )
                    .family("Inter")
                    .sync_key("inbox-rem-title".into())
                    .single_line(true)
                    .on_change(move |v: String| {
                        app.with_mut(|s| s.reminder_draft_title = v.clone());
                        v
                    });
                    hline(p.divider);
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    bare_input(
                        body,
                        "Optional note…".into(),
                        false,
                        FS_SECTION,
                        400,
                        p,
                        scale,
                    )
                    .family("Inter")
                    .sync_key("inbox-rem-body".into())
                    .single_line(true)
                    .on_change(move |v: String| {
                        app.with_mut(|s| s.reminder_draft_body = v.clone());
                        v
                    });
                    hline(p.divider);
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt("Schedule".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_6));
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            for (i, lbl) in [
                                (0, "In 1 min"),
                                (1, "In 15 min"),
                                (2, "In 1 hour"),
                                (3, "In 1 day"),
                            ] {
                                chip(lbl.into(), delay_idx == i, p, scale)
                                    .on_click(move || app.with_mut(|s| s.reminder_delay_idx = i));
                            }
                        });
                    spacer().modifier(Modifier::new().height(SPACE_16));
                    primary_button("Schedule reminder".into(), true, p, scale).on_click(
                        move || {
                            app.with_mut(|s| s.create_inbox_reminder());
                        },
                    );
                    spacer().modifier(Modifier::new().height(SPACE_12));
                });
        });
}

#[tessera]
pub fn inbox_overlays(app: State<AppState>, p: Palette, scale: f32) {
    if app.with(|s| s.inbox_new_reminder_open) {
        new_reminder_sheet(app, p, scale);
    }
}
