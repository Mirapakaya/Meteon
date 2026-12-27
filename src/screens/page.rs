//! S11 Page (clean flowing document, NO per-block clutter!), S12 KeyboardToolbar,
//! S13 BlockMenuGrid, S14 Inline Format & Color sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use crate::screens::page_sheets::page_sheets;
use meteon_core::{
    clock::today_iso,
    commands::numbered_list_ordinals,
    editor::{Block, BlockKind},
};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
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

fn cover_color_for(name: &str) -> Color {
    match name {
        "ocean" => Color::new(0.04, 0.24, 0.56, 1.0),
        "forest" => Color::new(0.05, 0.24, 0.14, 1.0),
        "sand" => Color::new(0.75, 0.65, 0.52, 1.0),
        "berry" => Color::new(0.40, 0.10, 0.24, 1.0),
        "amber" => Color::new(0.76, 0.36, 0.05, 1.0),
        _ => Color::new(0.08, 0.10, 0.14, 1.0),
    }
}

#[tessera]
pub fn page_screen(app: State<AppState>, page_id: String, p: Palette, scale: f32) {
    let pid_root = page_id.clone();
    surface()
        .modifier(Modifier::new().fill_max_size())
        .style(SurfaceStyle::Filled { color: p.page })
        .child(move || {
            let pid = pid_root.clone();
            boxed()
                .modifier(Modifier::new().fill_max_size())
                .children(move || {
                    let p_col = pid.clone();
                    let p_bm = pid.clone();
                    let p_fmt = pid.clone();
                    let p_sh = pid.clone();

                    column()
                        .modifier(Modifier::new().fill_max_size())
                        .children(move || {
                            let (locked, trashed, block_count, kb_open, bm_open, family, crumb) =
                                app.with(|s| {
                                    let meta = s.pages.iter().find(|pg| pg.id == p_col);
                                    let bc =
                                        s.docs.get(&p_col).map(|d| d.blocks.len()).unwrap_or(0);
                                    (
                                        meta.is_some_and(|m| m.locked),
                                        meta.is_some_and(|m| m.trashed_at.is_some()),
                                        bc,
                                        s.page_toolbar_open,
                                        s.block_menu_open,
                                        Some(font_family_name(s.prefs.font)),
                                        s.parent_breadcrumb(&p_col),
                                    )
                                });

                            page_top_bar(crumb, locked, p, scale)
                                .on_back(move || {
                                    app.with_mut(|s| {
                                        s.go_back();
                                    });
                                })
                                .on_location(move || {
                                    app.with_mut(|s| {
                                        s.move_search_query.clear();
                                        s.move_sheet_open = true;
                                    })
                                })
                                .on_share(move || app.with_mut(|s| s.export_sheet_open = true))
                                .on_more(move || app.with_mut(|s| s.page_actions_open = true));

                            if trashed {
                                let p_res = p_col.clone();
                                surface()
                                    .modifier(Modifier::new().fill_max_width())
                                    .style(SurfaceStyle::Filled { color: p.highlight })
                                    .child(move || {
                                        let p_res = p_res.clone();
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(EDGE, SPACE_8),
                                            )
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                let p_res = p_res.clone();
                                                txt(
                                                    "This page is in Trash".into(),
                                                    FS_SECTION,
                                                    500,
                                                    p.text,
                                                    scale,
                                                )
                                                .family("Inter")
                                                .single_line(true);
                                                spacer().modifier(Modifier::new().weight(1.0));
                                                text_action("Restore".into(), p.accent, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.restore_page_cmd(&p_res);
                                                        })
                                                    });
                                            });
                                    });
                            }

                            let p_cov = p_col.clone();
                            let p_tit = p_col.clone();
                            let p_blk = p_col.clone();
                            let p_tb = p_col.clone();

                            let _ = lazy_column()
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                                .modifier(Modifier::new().fill_max_width().weight(1.0))
                                .item_spacing(SPACE_8)
                                .item(move || {
                                    let (cover, icon) = app.with(|s| {
                                        let m = s.pages.iter().find(|pg| pg.id == p_cov);
                                        (
                                            m.and_then(|x| x.cover.clone()),
                                            m.and_then(|x| x.icon.clone()),
                                        )
                                    });
                                    if let Some(cov) = cover {
                                        surface()
                                            .modifier(
                                                Modifier::new().fill_max_width().height(Dp(132.0)),
                                            )
                                            .style(SurfaceStyle::Filled {
                                                color: cover_color_for(&cov),
                                            });
                                    }
                                    if let Some(em) = icon {
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(PAGE_MARGIN, SPACE_8),
                                            )
                                            .children(move || {
                                                let em = em.clone();
                                                surface()
                                                    .style(SurfaceStyle::Filled {
                                                        color: Color::TRANSPARENT,
                                                    })
                                                    .on_click(move || {
                                                        if !locked {
                                                            app.with_mut(|s| {
                                                                s.icon_picker_open = true
                                                            });
                                                        }
                                                    })
                                                    .child(move || {
                                                        icon_vec(
                                                            icons::icon_for_emoji(&em),
                                                            Dp(36.0),
                                                            p.text,
                                                        );
                                                    });
                                            });
                                    }
                                })
                                .item(move || {
                                    let p_t = p_tit.clone();
                                    column()
                                        .modifier(
                                            Modifier::new()
                                                .fill_max_width()
                                                .padding_symmetric(PAGE_MARGIN, SPACE_4),
                                        )
                                        .children(move || {
                                            let p_t2 = p_t.clone();
                                            let p_sub = p_t.clone();
                                            let (title, trev, focus_title) = app.with(|s| {
                                                let t = s
                                                    .pages
                                                    .iter()
                                                    .find(|pg| pg.id == p_t)
                                                    .map(|m| m.title.clone())
                                                    .unwrap_or_default();
                                                let r = s
                                                    .title_revisions
                                                    .get(&p_t)
                                                    .copied()
                                                    .unwrap_or(0);
                                                (t, r, s.pending_focus_title)
                                            });
                                            if focus_title {
                                                app.with_mut(|s| s.pending_focus_title = false);
                                            }
                                            bare_input(
                                                title,
                                                "New page".into(),
                                                locked,
                                                FS_TITLE,
                                                700,
                                                p,
                                                scale,
                                            )
                                            .family_optional(family)
                                            .sync_key(format!("title:{p_t}"))
                                            .sync_rev(trev)
                                            .auto_focus(focus_title)
                                            .single_line(true)
                                            .on_submit(move || {
                                                app.with_mut(|s| s.focus_first_block(&p_sub));
                                            })
                                            .on_change(move |val: String| {
                                                app.with_mut(|s| {
                                                    s.rename_page_cmd(&p_t2, val.clone());
                                                });
                                                val
                                            });
                                        });
                                })
                                .items(block_count, move |i| {
                                    let p_ed = p_blk.clone();
                                    let info = app.with(|s| {
                                        let doc = s.docs.get(&p_blk)?;
                                        let blk = doc.blocks.get(i)?.clone();
                                        let ordinals = numbered_list_ordinals(doc);
                                        let ord = ordinals.get(i).copied().flatten().unwrap_or(1);
                                        let rev =
                                            s.block_revisions.get(&blk.id).copied().unwrap_or(0);
                                        let should_focus =
                                            s.pending_focus_block_id.as_deref() == Some(&blk.id);
                                        Some((blk, ord, rev, should_focus))
                                    });
                                    if let Some((blk, ordinal, blk_rev, should_focus)) = info {
                                        if should_focus {
                                            app.with_mut(|s| s.pending_focus_block_id = None);
                                        }
                                        let kind = blk.kind;
                                        let bid = blk.id;
                                        let text_val = blk.text;
                                        let checked = blk.checked;
                                        let expanded = blk.expanded;
                                        let indent_pad =
                                            Dp(PAGE_MARGIN.0 + (blk.indent as f64) * 20.0);

                                        column()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(indent_pad, SPACE_2),
                                            )
                                            .children(move || {
                                                let p_ed = p_ed.clone();
                                                let p_sp = p_ed.clone();
                                                let p_chk = p_ed.clone();
                                                let p_tog = p_ed.clone();
                                                let bid_ed = bid.clone();
                                                let bid_sp = bid.clone();
                                                let bid_chk = bid.clone();
                                                let bid_tog = bid.clone();
                                                let bid_key = bid.clone();
                                                let tv = text_val.clone();



                                                match kind {
                                                    BlockKind::Heading1 => {
                                                        bare_input(
                                                            tv,
                                                            "Heading 1".into(),
                                                            locked,
                                                            FS_H1,
                                                            700,
                                                            p,
                                                            scale,
                                                        )
                                                        .family_optional(family)
                                                        .sync_key(bid_key)
                                                        .sync_rev(blk_rev)
                                                        .auto_focus(should_focus)
                                                        .on_enter_split(make_split(app, p_sp, bid_sp))
                                                        .on_change(make_change(app, p_ed, bid_ed));
                                                    }
                                                    BlockKind::Heading2 => {
                                                        bare_input(
                                                            tv,
                                                            "Heading 2".into(),
                                                            locked,
                                                            FS_H2,
                                                            600,
                                                            p,
                                                            scale,
                                                        )
                                                        .family_optional(family)
                                                        .sync_key(bid_key)
                                                        .sync_rev(blk_rev)
                                                        .auto_focus(should_focus)
                                                        .on_enter_split(make_split(app, p_sp, bid_sp))
                                                        .on_change(make_change(app, p_ed, bid_ed));
                                                    }
                                                    BlockKind::Heading3 => {
                                                        bare_input(
                                                            tv,
                                                            "Heading 3".into(),
                                                            locked,
                                                            FS_H3,
                                                            600,
                                                            p,
                                                            scale,
                                                        )
                                                        .family_optional(family)
                                                        .sync_key(bid_key)
                                                        .sync_rev(blk_rev)
                                                        .auto_focus(should_focus)
                                                        .on_enter_split(make_split(app, p_sp, bid_sp))
                                                        .on_change(make_change(app, p_ed, bid_ed));
                                                    }
                                                    BlockKind::Todo => {
                                                        row()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .cross_axis_alignment(
                                                                CrossAxisAlignment::Center,
                                                            )
                                                            .children(move || {
                                                                let p_chk_c = p_chk.clone();
                                                                let bid_chk_c = bid_chk.clone();
                                                                check_box(checked, p).on_click(
                                                                    move || {
                                                                        app.with_mut(|s| {
                                                                            s.toggle_todo_by_id(
                                                                                &p_chk_c,
                                                                                &bid_chk_c,
                                                                            )
                                                                        })
                                                                    },
                                                                );
                                                                spacer().modifier(
                                                                    Modifier::new().width(SPACE_12),
                                                                );
                                                                let p_sp = p_sp.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                bare_input(
                                                                    tv.clone(),
                                                                    "To-do".into(),
                                                                    locked,
                                                                    FS_BODY,
                                                                    400,
                                                                    p,
                                                                    scale,
                                                                )
                                                                .family_optional(family)
                                                                .sync_key(bid_key.clone())
                                                                .sync_rev(blk_rev)
                                                                .auto_focus(should_focus)
                                                                .on_enter_split(make_split(app,
                                                                    p_sp.clone(),
                                                                    bid_sp.clone(),
                                                                ))
                                                                .on_change(make_change(app,
                                                                    p_ed.clone(),
                                                                    bid_ed.clone(),
                                                                ));
                                                            });
                                                    }
                                                    BlockKind::BulletList => {
                                                        row()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .cross_axis_alignment(
                                                                CrossAxisAlignment::Start,
                                                            )
                                                            .children(move || {
                                                                txt(
                                                                    "•".into(),
                                                                    FS_BODY,
                                                                    700,
                                                                    p.text,
                                                                    scale,
                                                                )
                                                                .single_line(true);
                                                                spacer().modifier(
                                                                    Modifier::new().width(SPACE_12),
                                                                );
                                                                let p_sp = p_sp.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                bare_input(
                                                                    tv.clone(),
                                                                    "List item".into(),
                                                                    locked,
                                                                    FS_BODY,
                                                                    400,
                                                                    p,
                                                                    scale,
                                                                )
                                                                .family_optional(family)
                                                                .sync_key(bid_key.clone())
                                                                .sync_rev(blk_rev)
                                                                .auto_focus(should_focus)
                                                                .on_enter_split(make_split(app,
                                                                    p_sp.clone(),
                                                                    bid_sp.clone(),
                                                                ))
                                                                .on_change(make_change(app,
                                                                    p_ed.clone(),
                                                                    bid_ed.clone(),
                                                                ));
                                                            });
                                                    }
                                                    BlockKind::NumberedList => {
                                                        row()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .cross_axis_alignment(
                                                                CrossAxisAlignment::Start,
                                                            )
                                                            .children(move || {
                                                                txt(
                                                                    format!("{ordinal}."),
                                                                    FS_BODY,
                                                                    500,
                                                                    p.text_muted,
                                                                    scale,
                                                                )
                                                                .family("Inter")
                                                                .single_line(true);
                                                                spacer().modifier(
                                                                    Modifier::new().width(SPACE_8),
                                                                );
                                                                let p_sp = p_sp.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                bare_input(
                                                                    tv.clone(),
                                                                    "List item".into(),
                                                                    locked,
                                                                    FS_BODY,
                                                                    400,
                                                                    p,
                                                                    scale,
                                                                )
                                                                .family_optional(family)
                                                                .sync_key(bid_key.clone())
                                                                .sync_rev(blk_rev)
                                                                .auto_focus(should_focus)
                                                                .on_enter_split(make_split(app,
                                                                    p_sp.clone(),
                                                                    bid_sp.clone(),
                                                                ))
                                                                .on_change(make_change(app,
                                                                    p_ed.clone(),
                                                                    bid_ed.clone(),
                                                                ));
                                                            });
                                                    }
                                                    BlockKind::Toggle => {
                                                        row()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .cross_axis_alignment(
                                                                CrossAxisAlignment::Start,
                                                            )
                                                            .children(move || {
                                                                let p_tog_c = p_tog.clone();
                                                                let bid_tog_c = bid_tog.clone();
                                                                ghost_icon(
                                                                    if expanded {
                                                                        icons::CHEVRON_DOWN
                                                                    } else {
                                                                        icons::CHEVRON_RIGHT
                                                                    },
                                                                    p.text_muted,
                                                                    "Toggle section".into(),
                                                                )
                                                                .on_click(move || {
                                                                    app.with_mut(|s| {
                                                                        s.toggle_expanded_by_id(
                                                                            &p_tog_c,
                                                                            &bid_tog_c,
                                                                        )
                                                                    })
                                                                });
                                                                spacer().modifier(
                                                                    Modifier::new().width(SPACE_4),
                                                                );
                                                                let p_sp = p_sp.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                bare_input(
                                                                    tv.clone(),
                                                                    "Toggle".into(),
                                                                    locked,
                                                                    FS_BODY,
                                                                    500,
                                                                    p,
                                                                    scale,
                                                                )
                                                                .family_optional(family)
                                                                .sync_key(bid_key.clone())
                                                                .sync_rev(blk_rev)
                                                                .auto_focus(should_focus)
                                                                .on_enter_split(make_split(app,
                                                                    p_sp.clone(),
                                                                    bid_sp.clone(),
                                                                ))
                                                                .on_change(make_change(app,
                                                                    p_ed.clone(),
                                                                    bid_ed.clone(),
                                                                ));
                                                            });
                                                    }
                                                    BlockKind::Quote => {
                                                        row()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .children(move || {
                                                                surface()
                                                                    .modifier(
                                                                        Modifier::new()
                                                                            .width(Dp(3.0))
                                                                            .height(Dp(28.0)),
                                                                    )
                                                                    .style(SurfaceStyle::Filled {
                                                                        color: p.text,
                                                                    });
                                                                spacer().modifier(
                                                                    Modifier::new().width(SPACE_12),
                                                                );
                                                                let p_sp = p_sp.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                bare_input(
                                                                    tv.clone(),
                                                                    "Quote".into(),
                                                                    locked,
                                                                    FS_BODY,
                                                                    400,
                                                                    p,
                                                                    scale,
                                                                )
                                                                .family_optional(family)
                                                                .sync_key(bid_key.clone())
                                                                .sync_rev(blk_rev)
                                                                .auto_focus(should_focus)
                                                                .on_enter_split(make_split(app,
                                                                    p_sp.clone(),
                                                                    bid_sp.clone(),
                                                                ))
                                                                .on_change(make_change(app,
                                                                    p_ed.clone(),
                                                                    bid_ed.clone(),
                                                                ));
                                                            });
                                                    }
                                                    BlockKind::Callout => {
                                                        surface()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .style(SurfaceStyle::Filled {
                                                                color: p.pill,
                                                            })
                                                            .shape(Shape::rounded_rectangle(
                                                                RADIUS_8,
                                                            ))
                                                            .child(move || {
                                                                let p_ed = p_ed.clone();
                                                                let p_sp = p_sp.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                let bid_sp = bid_sp.clone();
                                                                let bid_key = bid_key.clone();
                                                                let tv = tv.clone();
                                                                row()
                                                                    .modifier(
                                                                        Modifier::new()
                                                                            .fill_max_width()
                                                                            .padding_all(SPACE_12),
                                                                    )
                                                                    .cross_axis_alignment(
                                                                        CrossAxisAlignment::Start,
                                                                    )
                                                                    .children(move || {
                                                                        icon_vec(
                                                                            icons::INFO,
                                                                            Dp(18.0),
                                                                            p.text_muted,
                                                                        );
                                                                        spacer().modifier(
                                                                            Modifier::new()
                                                                                .width(SPACE_12),
                                                                        );
                                                                        let p_sp = p_sp.clone();
                                                                        let bid_sp = bid_sp.clone();
                                                                        let p_ed = p_ed.clone();
                                                                        let bid_ed = bid_ed.clone();
                                                                        bare_input(
                                                                            tv.clone(),
                                                                            "Callout…".into(),
                                                                            locked,
                                                                            FS_BODY,
                                                                            400,
                                                                            p,
                                                                            scale,
                                                                        )
                                                                        .family_optional(family)
                                                                        .sync_key(bid_key.clone())
                                                                        .sync_rev(blk_rev)
                                                                        .auto_focus(should_focus)
                                                                        .on_enter_split(
                                                                            move |pos: usize| {
                                                                                app.with_mut(|s| {
                                                                                    s.split_block_by_id(
                                                                                        &p_sp,
                                                                                        &bid_sp,
                                                                                        pos,
                                                                                    )
                                                                                })
                                                                            },
                                                                        )
                                                                        .on_change(
                                                                            move |v: String| {
                                                                                app.with_mut(|s| {
                                                                                    s.update_block_text_by_id(
                                                                                        &p_ed,
                                                                                        &bid_ed,
                                                                                        v.clone(),
                                                                                    );
                                                                                });
                                                                                v
                                                                            },
                                                                        );
                                                                    });
                                                            });
                                                    }
                                                    BlockKind::Code => {
                                                        // Code blocks allow literal newlines on Enter (no split)
                                                        surface()
                                                            .modifier(
                                                                Modifier::new().fill_max_width(),
                                                            )
                                                            .style(SurfaceStyle::Filled {
                                                                color: p.pill,
                                                            })
                                                            .shape(Shape::rounded_rectangle(
                                                                RADIUS_8,
                                                            ))
                                                            .child(move || {
                                                                let p_ed = p_ed.clone();
                                                                let bid_ed = bid_ed.clone();
                                                                let bid_key = bid_key.clone();
                                                                let tv = tv.clone();
                                                                column()
                                                                    .modifier(
                                                                        Modifier::new()
                                                                            .fill_max_width()
                                                                            .padding_all(SPACE_12),
                                                                    )
                                                                    .children(move || {
                                                                        let p_ed = p_ed.clone();
                                                                        let bid_ed = bid_ed.clone();
                                                                        bare_input(
                                                                            tv.clone(),
                                                                            "Code…".into(),
                                                                            locked,
                                                                            FS_SECTION,
                                                                            400,
                                                                            p,
                                                                            scale,
                                                                        )
                                                                        .family("JetBrains Mono")
                                                                        .sync_key(bid_key.clone())
                                                                        .sync_rev(blk_rev)
                                                                        .auto_focus(should_focus)
                                                                        .on_change(
                                                                            move |v: String| {
                                                                                app.with_mut(|s| {
                                                                                    s.update_block_text_by_id(
                                                                                        &p_ed,
                                                                                        &bid_ed,
                                                                                        v.clone(),
                                                                                    );
                                                                                });
                                                                                v
                                                                            },
                                                                        );
                                                                    });
                                                            });
                                                    }
                                                    BlockKind::Divider => {
                                                        surface()
                                                            .modifier(
                                                                Modifier::new()
                                                                    .fill_max_width()
                                                                    .padding_symmetric(
                                                                        Dp(0.0),
                                                                        SPACE_8,
                                                                    ),
                                                            )
                                                            .style(SurfaceStyle::Filled {
                                                                color: Color::TRANSPARENT,
                                                            })
                                                            .child(move || hline(p.divider));
                                                    }
                                                    _ => {
                                                        bare_input(
                                                            tv,
                                                            "Type something…".into(),
                                                            locked,
                                                            FS_BODY,
                                                            400,
                                                            p,
                                                            scale,
                                                        )
                                                        .family_optional(family)
                                                        .sync_key(bid_key)
                                                        .sync_rev(blk_rev)
                                                        .auto_focus(should_focus)
                                                        .on_enter_split(make_split(app, p_sp, bid_sp))
                                                        .on_change(make_change(app, p_ed, bid_ed));
                                                    }
                                                }
                                            });
                                    }
                                })
                                .item(move || {
                                    spacer().modifier(Modifier::new().height(Dp(80.0)));
                                });

                            if kb_open && !locked && !trashed {
                                keyboard_toolbar(bm_open, p)
                                    .on_action(move |action: usize| {
                                        app.with_mut(|s| match action {
                                            0 => s.assistant_open = true,
                                            1 => s.block_menu_open = !s.block_menu_open,
                                            2 => s.page_format_open = !s.page_format_open,
                                            3 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.indent_block_by_id(&p_tb, &bid, -1);
                                                }
                                            }
                                            4 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.indent_block_by_id(&p_tb, &bid, 1);
                                                }
                                            }
                                            5 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.move_block_by_id(&p_tb, &bid, -1);
                                                }
                                            }
                                            6 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.move_block_by_id(&p_tb, &bid, 1);
                                                }
                                            }
                                            8 => {
                                                let today = today_iso();
                                                s.insert_block(
                                                    &p_tb,
                                                    Block::new(BlockKind::DateMention, today),
                                                );
                                            }
                                            9 => s.comments_sheet_open = true,
                                            10 => s.undo_page(&p_tb),
                                            11 => s.redo_page(&p_tb),
                                            12 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    let len = s
                                                        .docs
                                                        .get(&p_tb)
                                                        .and_then(|d| {
                                                            d.blocks.iter().find(|b| b.id == bid)
                                                        })
                                                        .map(|b| b.text.len())
                                                        .unwrap_or(0);
                                                    s.split_block_by_id(&p_tb, &bid, len);
                                                } else {
                                                    s.insert_block(
                                                        &p_tb,
                                                        Block::new(BlockKind::Paragraph, ""),
                                                    );
                                                }
                                            }
                                            13 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.backspace_block_by_id(&p_tb, &bid);
                                                }
                                            }
                                            14 => {
                                                if let Some(bid) = s.active_block_id(&p_tb) {
                                                    s.delete_block_by_id(&p_tb, &bid);
                                                }
                                            }
                                            _ => {}
                                        });
                                    })
                                    .on_hide(move || {
                                        app.with_mut(|s| {
                                            s.page_toolbar_open = false;
                                            s.block_menu_open = false;
                                            s.page_format_open = false;
                                        })
                                    });
                            }
                        });

                    if app.with(|s| s.block_menu_open) {
                        bottom_sheet(p, scale)
                            .title("Basic blocks".into())
                            .on_dismiss(move || app.with_mut(|s| s.block_menu_open = false))
                            .children(move || {
                                let p_bm = p_bm.clone();
                                let defs: [(BlockKind, &'static str, &'static [u8]); 14] = [
                                    (BlockKind::Paragraph, "Text", icons::TYPE_ICON),
                                    (BlockKind::Heading1, "Heading 1", icons::HEADING_1),
                                    (BlockKind::Heading2, "Heading 2", icons::HEADING_2),
                                    (BlockKind::Heading3, "Heading 3", icons::HEADING_3),
                                    (BlockKind::BulletList, "Bulleted list", icons::LIST),
                                    (
                                        BlockKind::NumberedList,
                                        "Numbered list",
                                        icons::LIST_ORDERED,
                                    ),
                                    (BlockKind::Todo, "To-do list", icons::LIST_TODO),
                                    (BlockKind::Toggle, "Toggle list", icons::LIST_TREE),
                                    (BlockKind::Callout, "Callout", icons::INFO),
                                    (BlockKind::Quote, "Quote", icons::TEXT_QUOTE),
                                    (BlockKind::Code, "Code", icons::CODE_2),
                                    (BlockKind::Equation, "Equation", icons::SIGMA),
                                    (BlockKind::Table, "Table", icons::TABLE),
                                    (BlockKind::Divider, "Divider", icons::MINUS_CIRCLE),
                                ];
                                flow_row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .item_spacing(SPACE_8)
                                    .line_spacing(SPACE_8)
                                    .children(move || {
                                        for (k, lbl, svg) in defs {
                                            let p_ins = p_bm.clone();
                                            block_tile(lbl.into(), svg, p, scale).on_click(
                                                move || {
                                                    app.with_mut(|s| {
                                                        s.insert_block(&p_ins, Block::new(k, ""));
                                                        s.block_menu_open = false;
                                                    })
                                                },
                                            );
                                        }
                                    });
                                spacer().modifier(Modifier::new().height(SPACE_16));
                            });
                    }

                    if app.with(|s| s.page_format_open) {
                        bottom_sheet(p, scale)
                            .title("Format".into())
                            .on_dismiss(move || app.with_mut(|s| s.page_format_open = false))
                            .children(move || {
                                let p_fmt = p_fmt.clone();
                                row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                    .children(move || {
                                        let styles: [(&str, &str); 4] = [
                                            ("B", "**"),
                                            ("I", "*"),
                                            ("U", "__"),
                                            ("S", "~~"),
                                        ];
                                        for (lbl, marker) in styles {
                                            let p_f = p_fmt.clone();
                                            compact_pill_button(lbl.into(), false, p, scale)
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        if let Some(bid) = s.active_block_id(&p_f) {
                                                            s.toggle_block_mark_cmd(
                                                                &p_f, &bid, marker,
                                                            );
                                                        }
                                                        s.page_format_open = false;
                                                    })
                                                });
                                        }
                                    });
                                spacer().modifier(Modifier::new().height(SPACE_16));
                            });
                    }

                    page_sheets(app, p_sh, p, scale);
                });
        });
}

fn make_change(
    app: State<AppState>,
    p_e: String,
    b_e: String,
) -> impl Fn(String) -> String + 'static {
    move |v: String| {
        app.with_mut(|s| {
            s.update_block_text_by_id(&p_e, &b_e, v.clone());
        });
        v
    }
}

fn make_split(
    app: State<AppState>,
    p_s: String,
    b_s: String,
) -> impl Fn(usize) -> String + 'static {
    move |pos: usize| app.with_mut(|s| s.split_block_by_id(&p_s, &b_s, pos))
}
