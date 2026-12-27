//! S20 Page actions (Ag font card + groups), S21 Icon/Emoji, S22 Cover, S23 Move,
//! S24 Export, S25 History, S26 Comments, S28 Templates.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    ReadingFont,
    templates::{TemplateCategory, builtin_templates},
};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::lazy_column,
        scrollable::ScrollBarBehavior,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Color, Dp, Modifier, State, tessera};

#[tessera]
pub fn page_sheets(app: State<AppState>, page_id: String, p: Palette, scale: f32) {
    if app.with(|s| s.page_actions_open) {
        let pid = page_id.clone();
        bottom_sheet(p, scale)
            .title("Actions".into())
            .on_dismiss(move || app.with_mut(|s| s.page_actions_open = false))
            .children(move || {
                let p_grp1 = pid.clone();
                let p_grp2 = pid.clone();
                let p_u = pid.clone();
                let p_r = pid.clone();
                let p_wc = pid.clone();

                let p_grp1_font = p_grp1.clone();
                grouped_list(p).children(move || {
                    let p_font = p_grp1_font.clone();
                    let font = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_font)
                            .and_then(|m| m.font)
                            .unwrap_or(s.prefs.font)
                    });
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(SPACE_8, SPACE_12),
                        )
                        .main_axis_alignment(MainAxisAlignment::SpaceAround)
                        .children(move || {
                            for (rf, lbl, fam) in [
                                (ReadingFont::Sans, "Default", "Inter"),
                                (ReadingFont::Serif, "Serif", "Source Serif 4"),
                                (ReadingFont::Mono, "Mono", "JetBrains Mono"),
                            ] {
                                let sel = font == rf;
                                surface()
                                    .modifier(Modifier::new().width(Dp(92.0)).height(Dp(60.0)))
                                    .style(SurfaceStyle::Filled {
                                        color: if sel {
                                            p.accent_soft
                                        } else {
                                            Color::TRANSPARENT
                                        },
                                    })
                                    .shape(Shape::rounded_rectangle(RADIUS_8))
                                    .content_alignment(Alignment::Center)
                                    .on_click({
                                        let p_f = p_font.clone();
                                        move || {
                                            app.with_mut(|s| {
                                                s.set_page_options_cmd(
                                                    &p_f,
                                                    None,
                                                    None,
                                                    Some(Some(rf)),
                                                );
                                            })
                                        }
                                    })
                                    .child(move || {
                                        column()
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                txt(
                                                    "Ag".into(),
                                                    22.0,
                                                    600,
                                                    if sel { p.accent } else { p.text },
                                                    scale,
                                                )
                                                .family(fam)
                                                .single_line(true);
                                                txt(
                                                    lbl.into(),
                                                    FS_CAPTION,
                                                    500,
                                                    if sel { p.accent } else { p.text_muted },
                                                    scale,
                                                )
                                                .family("Inter")
                                                .single_line(true);
                                            });
                                    });
                            }
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_12));

                grouped_list(p).children(move || {
                    let fav = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_grp1)
                            .is_some_and(|m| m.favorite)
                    });
                    let p_fav = p_grp1.clone();
                    let p_dup = p_grp1.clone();
                    let p_tr = p_grp1.clone();
                    list_row(
                        if fav {
                            "Remove from Favorites".into()
                        } else {
                            "Add to Favorites".into()
                        },
                        false,
                        false,
                        true,
                        p,
                        scale,
                    )
                    .leading_svg(icons::STAR)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.toggle_page_favorite_cmd(&p_fav);
                            s.page_actions_open = false;
                        })
                    });
                    list_row("Duplicate".into(), false, false, true, p, scale)
                        .leading_svg(icons::COPY)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.duplicate_page(&p_dup);
                                s.page_actions_open = false;
                            })
                        });
                    list_row("Move to".into(), true, false, true, p, scale)
                        .leading_svg(icons::ARROW_UP_RIGHT)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.move_sheet_open = true;
                            })
                        });
                    list_row("Move to Trash".into(), false, true, false, p, scale)
                        .leading_svg(icons::TRASH_2)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.trash_page_cmd(&p_tr);
                            })
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_12));

                grouped_list(p).children(move || {
                    let locked = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_grp2)
                            .is_some_and(|m| m.locked)
                    });
                    let (small_text, full_width) = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_grp2)
                            .map(|m| (m.small_text, m.full_width))
                            .unwrap_or((false, false))
                    });
                    let p_st = p_grp2.clone();
                    let p_fw = p_grp2.clone();
                    let p_lk = p_grp2.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .height(TOUCH_MIN)
                                .padding_symmetric(EDGE, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_st = p_st.clone();
                            icon_vec(icons::TYPE_ICON, ICON_SIZE, p.text_muted);
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                            txt("Small text".into(), FS_BODY, 400, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            toggle_switch(small_text, p).on_toggle(move |val: bool| {
                                app.with_mut(|s| {
                                    s.set_page_options_cmd(&p_st, Some(val), None, None);
                                })
                            });
                        });
                    hline_inset(p.divider, EDGE);
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .height(TOUCH_MIN)
                                .padding_symmetric(EDGE, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_fw = p_fw.clone();
                            icon_vec(icons::MAXIMIZE_2, ICON_SIZE, p.text_muted);
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                            txt("Full width".into(), FS_BODY, 400, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            toggle_switch(full_width, p).on_toggle(move |val: bool| {
                                app.with_mut(|s| {
                                    s.set_page_options_cmd(&p_fw, None, Some(val), None);
                                })
                            });
                        });
                    hline_inset(p.divider, EDGE);
                    list_row("Add icon".into(), false, false, true, p, scale)
                        .leading_svg(icons::SMILE)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.icon_picker_open = true;
                            })
                        });
                    list_row("Add cover".into(), false, false, true, p, scale)
                        .leading_svg(icons::IMAGE)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.cover_picker_open = true;
                            })
                        });
                    list_row("Comments".into(), false, false, true, p, scale)
                        .leading_svg(icons::MESSAGE_CIRCLE)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.comments_sheet_open = true;
                            })
                        });
                    list_row("Version history".into(), false, false, true, p, scale)
                        .leading_svg(icons::CLOCK)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.history_sheet_open = true;
                            })
                        });
                    list_row("Export".into(), false, false, true, p, scale)
                        .leading_svg(icons::DOWNLOAD)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.export_sheet_open = true;
                            })
                        });
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .height(TOUCH_MIN)
                                .padding_symmetric(EDGE, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_lk = p_lk.clone();
                            icon_vec(icons::LOCK, ICON_SIZE, p.text_muted);
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                            txt("Lock page".into(), FS_BODY, 400, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            toggle_switch(locked, p).on_toggle(move |val: bool| {
                                app.with_mut(|s| {
                                    s.set_page_locked_cmd(&p_lk, val);
                                })
                            });
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_8));
                let wc: usize = app.with(|s| {
                    s.docs
                        .get(&p_wc)
                        .map(|d| {
                            d.blocks
                                .iter()
                                .map(|b| b.text.split_whitespace().count())
                                .sum()
                        })
                        .unwrap_or(0)
                });
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .children(move || {
                        let p_u = p_u.clone();
                        let p_r = p_r.clone();
                        text_action("Undo".into(), p.accent, scale)
                            .on_click(move || app.with_mut(|s| s.undo_page(&p_u)));
                        txt(format!("{wc} words"), FS_CAPTION, 400, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                        text_action("Redo".into(), p.accent, scale)
                            .on_click(move || app.with_mut(|s| s.redo_page(&p_r)));
                    });
            });
    }

    if app.with(|s| s.icon_picker_open) {
        let pid = page_id.clone();
        bottom_sheet(p, scale)
            .title("Choose icon".into())
            .on_dismiss(move || app.with_mut(|s| s.icon_picker_open = false))
            .children(move || {
                let pid = pid.clone();
                emoji_picker_grid(p, scale).on_pick(move |em: String| {
                    app.with_mut(|s| {
                        s.set_page_icon_cmd(&pid, Some(em));
                        s.icon_picker_open = false;
                    })
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }

    if app.with(|s| s.cover_picker_open) {
        let pid = page_id.clone();
        bottom_sheet(p, scale)
            .title("Choose cover".into())
            .on_dismiss(move || app.with_mut(|s| s.cover_picker_open = false))
            .children(move || {
                let pid = pid.clone();
                cover_swatches(p).on_pick(move |cov: String| {
                    app.with_mut(|s| {
                        s.set_page_cover_cmd(&pid, Some(cov));
                        s.cover_picker_open = false;
                    })
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }

    if app.with(|s| s.move_sheet_open) {
        let pid = page_id.clone();
        bottom_sheet(p, scale)
            .title("Move to".into())
            .on_dismiss(move || app.with_mut(|s| s.move_sheet_open = false))
            .children(move || {
                let pid = pid.clone();
                let mq = app.with(|s| s.move_search_query.clone());
                clean_input(
                    mq,
                    "Search destination…".into(),
                    false,
                    true,
                    false,
                    FS_BODY,
                    p,
                    scale,
                )
                .family("Inter")
                .on_change(move |v: String| {
                    app.with_mut(|s| s.move_search_query = v.clone());
                    v
                });
                spacer().modifier(Modifier::new().height(SPACE_12));
                grouped_list(p).children(move || {
                    let p_root = pid.clone();
                    let targets: Vec<_> = app.with(|s| {
                        meteon_core::commands::valid_move_targets(
                            &s.pages,
                            &pid,
                            &s.move_search_query,
                        )
                        .into_iter()
                        .map(|x| (x.id.clone(), x.display_title().to_string()))
                        .collect()
                    });
                    let len = targets.len();
                    list_row(
                        "Top level (Private)".into(),
                        false,
                        false,
                        len > 0,
                        p,
                        scale,
                    )
                    .leading_svg(icons::HOME)
                    .on_click(move || app.with_mut(|s| s.move_page_cmd(&p_root, None)));
                    for (idx, (tid, tt)) in targets.into_iter().enumerate() {
                        let p_mv = pid.clone();
                        list_row(tt, false, false, idx + 1 < len, p, scale)
                            .leading_svg(icons::FILE_TEXT)
                            .on_click(move || app.with_mut(|s| s.move_page_cmd(&p_mv, Some(&tid))));
                    }
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }

    if app.with(|s| s.export_sheet_open) {
        let p_exp_html = page_id.clone();
        bottom_sheet(p, scale)
            .title("Export page".into())
            .on_dismiss(move || app.with_mut(|s| s.export_sheet_open = false))
            .children(move || {
                let p_exp_html = p_exp_html.clone();
                grouped_list(p).children(move || {
                    list_row("Markdown (.md)".into(), true, false, true, p, scale)
                        .leading_svg(icons::FILE_TEXT)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.export_sheet_open = false;
                                s.export_backup_to_disk();
                            })
                        });
                    let p_exp_html = p_exp_html.clone();
                    list_row("HTML (.html)".into(), true, false, false, p, scale)
                        .leading_svg(icons::CODE_2)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.export_sheet_open = false;
                                s.export_page_html_to_disk(&p_exp_html);
                            })
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }

    if app.with(|s| s.history_sheet_open) {
        let pid = page_id.clone();
        bottom_sheet(p, scale)
            .title("Version history".into())
            .on_dismiss(move || {
                app.with_mut(|s| {
                    s.history_sheet_open = false;
                    s.preview_snapshot_id = None;
                })
            })
            .children(move || {
                let p_save = pid.clone();
                let p_list = pid.clone();
                primary_button("Save snapshot now".into(), true, p, scale)
                    .on_click(move || app.with_mut(|s| s.save_page_snapshot(&p_save)));
                spacer().modifier(Modifier::new().height(SPACE_12));
                let (snaps, preview_id) = app.with(|s| {
                    (
                        s.snapshots.get(&p_list).cloned().unwrap_or_default(),
                        s.preview_snapshot_id.clone(),
                    )
                });
                if snaps.is_empty() {
                    empty_state(
                        icons::CLOCK,
                        "No snapshots yet".into(),
                        "Auto-saves every 5 min while editing.".into(),
                        p,
                        scale,
                    );
                } else {
                    for sn in snaps.into_iter().rev().take(6) {
                        let p_res = p_list.clone();
                        let sid = sn.id.clone();
                        let sid_prev = sn.id.clone();
                        let is_prev = preview_id.as_deref() == Some(sid.as_str());
                        let label = if sn.title.trim().is_empty() {
                            "Untitled".into()
                        } else {
                            sn.title.clone()
                        };
                        let preview_txt: String = sn.markdown.chars().take(180).collect();
                        list_row(label, false, false, true, p, scale)
                            .subtitle("Tap to preview".into())
                            .leading_svg(icons::CLOCK)
                            .trailing_text(if is_prev {
                                "Hide".into()
                            } else {
                                "Preview".into()
                            })
                            .on_click(move || {
                                app.with_mut(|s| {
                                    s.preview_snapshot_id = if is_prev {
                                        None
                                    } else {
                                        Some(sid_prev.clone())
                                    };
                                })
                            });
                        if is_prev {
                            hairline_card(p).children(move || {
                                let p_res = p_res.clone();
                                let sid = sid.clone();
                                let preview_txt = preview_txt.clone();
                                column()
                                    .modifier(
                                        Modifier::new().fill_max_width().padding_all(SPACE_12),
                                    )
                                    .children(move || {
                                        let p_res = p_res.clone();
                                        let sid = sid.clone();
                                        txt(
                                            if preview_txt.trim().is_empty() {
                                                "(Empty page)".into()
                                            } else {
                                                preview_txt.clone()
                                            },
                                            FS_CAPTION,
                                            400,
                                            p.text_muted,
                                            scale,
                                        )
                                        .family("JetBrains Mono")
                                        .single_line(false);
                                        spacer().modifier(Modifier::new().height(SPACE_8));
                                        compact_pill_button(
                                            "Restore this version".into(),
                                            true,
                                            p,
                                            scale,
                                        )
                                        .on_click(
                                            move || {
                                                app.with_mut(|s| {
                                                    s.restore_page_snapshot(&p_res, &sid);
                                                    s.preview_snapshot_id = None;
                                                    s.history_sheet_open = false;
                                                })
                                            },
                                        );
                                    });
                            });
                            spacer().modifier(Modifier::new().height(SPACE_8));
                        }
                    }
                }
            });
    }

    if app.with(|s| s.comments_sheet_open) {
        let pid = page_id.clone();
        let (count, cfilter, reply_to) = app.with(|s| {
            let n = s
                .pages
                .iter()
                .find(|x| x.id == pid)
                .map(|m| m.comments.len())
                .unwrap_or(0);
            (n, s.comment_filter, s.comment_reply_to.clone())
        });
        bottom_sheet(p, scale)
            .title(format!("Comments ({count})"))
            .on_dismiss(move || {
                app.with_mut(|s| {
                    s.comments_sheet_open = false;
                    s.comment_reply_to = None;
                })
            })
            .children(move || {
                let p_c = pid.clone();
                let p_post = pid.clone();
                let reply_to = reply_to.clone();
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        for (idx, lbl) in ["Open", "Resolved", "All"].iter().enumerate() {
                            chip((*lbl).into(), cfilter == idx, p, scale)
                                .on_click(move || app.with_mut(|s| s.comment_filter = idx));
                            spacer().modifier(Modifier::new().width(SPACE_6));
                        }
                    });
                spacer().modifier(Modifier::new().height(SPACE_8));
                let comments: Vec<_> = app.with(|s| {
                    s.pages
                        .iter()
                        .find(|x| x.id == p_c)
                        .map(|m| {
                            m.comments
                                .iter()
                                .filter(|c| match cfilter {
                                    0 => !c.resolved,
                                    1 => c.resolved,
                                    _ => true,
                                })
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default()
                });
                for c in comments.into_iter().rev().take(6) {
                    let cid_res = c.id.clone();
                    let cid_rep = c.id.clone();
                    let cid_del = c.id.clone();
                    let cid_sub = c.id.clone();
                    let p_r = p_c.clone();
                    let p_d = p_c.clone();
                    let p_rep = p_c.clone();
                    let is_rep = reply_to.as_deref() == Some(c.id.as_str());
                    let resolved = c.resolved;
                    let replies = c.replies.clone();
                    let body = c.body.clone();
                    let author = c.author.clone();
                    hairline_card(p).children(move || {
                        let cid_res = cid_res.clone();
                        let cid_rep = cid_rep.clone();
                        let cid_del = cid_del.clone();
                        let cid_sub = cid_sub.clone();
                        let p_r = p_r.clone();
                        let p_d = p_d.clone();
                        let p_rep = p_rep.clone();
                        let body = body.clone();
                        let author = author.clone();
                        let replies = replies.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                            .children(move || {
                                let cid_res = cid_res.clone();
                                let cid_rep = cid_rep.clone();
                                let cid_del = cid_del.clone();
                                let cid_sub = cid_sub.clone();
                                let p_r = p_r.clone();
                                let p_d = p_d.clone();
                                let p_rep = p_rep.clone();
                                txt(author.clone(), FS_CAPTION, 600, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                                spacer().modifier(Modifier::new().height(SPACE_2));
                                txt(body.clone(), FS_BODY, 400, p.text, scale)
                                    .family("Inter")
                                    .single_line(false);
                                for r in replies.clone() {
                                    spacer().modifier(Modifier::new().height(SPACE_4));
                                    txt(
                                        format!("↳ {}: {}", r.author, r.body),
                                        FS_CAPTION,
                                        400,
                                        p.text_muted,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(false);
                                }
                                spacer().modifier(Modifier::new().height(SPACE_6));
                                row().children(move || {
                                    let cid_res = cid_res.clone();
                                    let cid_rep = cid_rep.clone();
                                    let cid_del = cid_del.clone();
                                    let p_r = p_r.clone();
                                    let p_d = p_d.clone();
                                    text_action("Reply".into(), p.accent, scale).on_click(
                                        move || {
                                            app.with_mut(|s| {
                                                s.comment_reply_to = Some(cid_rep.clone());
                                            })
                                        },
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_12));
                                    text_action(
                                        if resolved {
                                            "Reopen".into()
                                        } else {
                                            "Resolve".into()
                                        },
                                        p.text_muted,
                                        scale,
                                    )
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.toggle_comment_resolved_cmd(&p_r, &cid_res, !resolved)
                                        })
                                    });
                                    spacer().modifier(Modifier::new().width(SPACE_12));
                                    text_action("Delete".into(), p.danger, scale).on_click(
                                        move || {
                                            app.with_mut(|s| s.delete_comment_cmd(&p_d, &cid_del))
                                        },
                                    );
                                });
                                if is_rep {
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    let rd = app.with(|s| s.comment_reply_draft.clone());
                                    clean_input(
                                        rd,
                                        "Write a reply…".into(),
                                        false,
                                        true,
                                        false,
                                        FS_SECTION,
                                        p,
                                        scale,
                                    )
                                    .family("Inter")
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| s.comment_reply_draft = v.clone());
                                            v
                                        },
                                    );
                                    spacer().modifier(Modifier::new().height(SPACE_4));
                                    compact_pill_button("Send reply".into(), true, p, scale)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                let txt = s.comment_reply_draft.clone();
                                                s.reply_comment_cmd(&p_rep, &cid_sub, &txt);
                                            })
                                        });
                                }
                            });
                    });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                }
                let draft = app.with(|s| s.new_page_comment.clone());
                clean_input(
                    draft,
                    "Add a local comment…".into(),
                    false,
                    true,
                    false,
                    FS_BODY,
                    p,
                    scale,
                )
                .family("Inter")
                .on_change(move |v: String| {
                    app.with_mut(|s| s.new_page_comment = v.clone());
                    v
                });
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button("Post comment".into(), true, p, scale).on_click(move || {
                    app.with_mut(|s| {
                        let body = s.new_page_comment.clone();
                        s.add_comment_cmd(&p_post, &body);
                    })
                });
            });
    }
}

#[tessera]
pub fn templates_screen(app: State<AppState>, p: Palette, scale: f32) {
    let tpl_count = app.with(|s| {
        let q = s.template_query.to_lowercase();
        let cat = s.template_category;
        builtin_templates()
            .iter()
            .filter(|t| {
                cat.is_none_or(|c| t.category == c)
                    && (q.trim().is_empty()
                        || t.title.to_lowercase().contains(&q)
                        || t.description.to_lowercase().contains(&q))
            })
            .count()
    });
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                        app.with_mut(|s| {
                            s.go_back();
                        });
                    });
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt("Templates".into(), FS_H1, 700, p.text, scale)
                        .family("Inter")
                        .single_line(true);
                });
        })
        .item(move || {
            let q = app.with(|s| s.template_query.clone());
            clean_input(
                q,
                "Search offline templates…".into(),
                false,
                true,
                false,
                FS_BODY,
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.template_query = v.clone());
                v
            });
        })
        .item(move || {
            let cat = app.with(|s| s.template_category);
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    chip("All".into(), cat.is_none(), p, scale)
                        .on_click(move || app.with_mut(|s| s.template_category = None));
                    for c in TemplateCategory::ALL {
                        chip(c.label().into(), cat == Some(*c), p, scale)
                            .on_click(move || app.with_mut(|s| s.template_category = Some(*c)));
                    }
                });
        })
        .items(tpl_count, move |i| {
            let opt = app.with(|s| {
                let q = s.template_query.to_lowercase();
                let cat = s.template_category;
                builtin_templates()
                    .iter()
                    .filter(|t| {
                        cat.is_none_or(|c| t.category == c)
                            && (q.trim().is_empty() || t.title.to_lowercase().contains(&q) || t.description.to_lowercase().contains(&q))
                    })
                    .nth(i)
                    .cloned()
            });
            if let Some(tpl) = opt {
                grouped_list(p).children(move || {
                    let t = tpl.clone();
                    list_row(t.title.into(), false, false, false, p, scale)
                        .subtitle(t.description.into())
                        .leading_emoji(t.icon.into())
                        .trailing_text("Use".into())
                        .on_click(move || {
                            app.with_mut(|s| {
                                let doc = t.build_doc();
                                s.create_page(t.title, Some(t.icon), doc);
                            })
                        });
                });
            }
        })
        .item(move || {
            let custom = app.with(|s| s.custom_templates.clone());
            column().modifier(Modifier::new().fill_max_width()).children(move || {
                let custom = custom.clone();
                if tpl_count == 0 && custom.is_empty() {
                    empty_state(
                        icons::FILE_TEXT,
                        "No matching templates".into(),
                        "Try clearing search or picking All.".into(),
                        p,
                        scale,
                    );
                }
                if !custom.is_empty() {
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    txt("Your templates".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(4.0)));
                    grouped_list(p).children(move || {
                        let len = custom.len();
                        for (idx, ct) in custom.iter().cloned().enumerate() {
                            let c_use = ct.clone();
                            let c_del = ct.id.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_symmetric(SPACE_12, SPACE_8))
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    let c_use = c_use.clone();
                                    let c_del = c_del.clone();
                                    let c_lbl_t = c_use.title.clone();
                                    let c_lbl_d = c_use.description.clone();
                                    column().modifier(Modifier::new().weight(1.0)).children(move || {
                                        txt(c_lbl_t.clone(), FS_SECTION, 500, p.text, scale).family("Inter").single_line(true);
                                        txt(c_lbl_d.clone(), FS_CAPTION, 400, p.text_muted, scale).family("Inter").single_line(true);
                                    });
                                    text_action("Use".into(), p.accent, scale).on_click(move || {
                                        app.with_mut(|s| {
                                            let doc = meteon_core::markdown::parse_markdown_blocks(&c_use.markdown);
                                            s.create_page(&c_use.title, None, doc);
                                        });
                                    });
                                    ghost_icon(icons::TRASH_2, p.danger, "Delete".into()).on_click(move || {
                                        app.with_mut(|s| {
                                            s.custom_templates.retain(|x| x.id != c_del);
                                            s.persist_meta();
                                        });
                                    });
                                });
                            if idx + 1 < len { hline(p.divider); }
                        }
                    });
                }
                spacer().modifier(Modifier::new().height(Dp(80.0)));
            });
        });
}
