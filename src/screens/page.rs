//! S11 Page (flowing document with all block kinds, backlinks, and live triggers),
//! S12 KeyboardToolbar, S13 BlockMenuGrid (all categories), S14 Format & Color sheet,
//! and Block actions sheet (turn into, duplicate, move, indent, color, copy link, delete).

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use crate::screens::page_sheets::page_sheets;
use meteon_core::{
    Route,
    clock::today_iso,
    commands::{
        EditorTrigger, backlinks_for_page, numbered_list_ordinals, page_ancestors, page_toc,
        resolve_page_link, synced_source_exists,
    },
    editor::{Block, BlockDoc, BlockKind},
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

fn color_from_name(name: Option<&str>, p: Palette) -> Color {
    match name {
        Some("gray") => p.text_muted,
        Some("blue") => p.accent,
        Some("green") => p.success,
        Some("amber") => p.warning,
        Some("red") => p.danger,
        _ => p.text,
    }
}

fn block_tint_bg(name: Option<&str>, p: Palette) -> Color {
    match name {
        Some("gray") => p.pill,
        Some("blue") => p.accent_soft,
        Some("green") => Color::new(p.success.r, p.success.g, p.success.b, 0.14),
        Some("amber") => Color::new(p.warning.r, p.warning.g, p.warning.b, 0.14),
        Some("red") => Color::new(p.danger.r, p.danger.g, p.danger.b, 0.14),
        _ => p.pill,
    }
}

fn color_name_for_idx(idx: usize) -> Option<String> {
    match idx {
        1 => Some("gray".into()),
        2 => Some("blue".into()),
        3 => Some("green".into()),
        4 => Some("amber".into()),
        5 => Some("red".into()),
        _ => None,
    }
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

fn make_cell_change(
    app: State<AppState>,
    p_e: String,
    b_e: String,
    r: usize,
    c: usize,
) -> impl Fn(String) -> String + 'static {
    move |v: String| {
        app.with_mut(|s| s.table_set_cell_cmd(&p_e, &b_e, r, c, v.clone()));
        v
    }
}

fn all_block_defs() -> Vec<(BlockKind, &'static str, &'static [u8])> {
    vec![
        (BlockKind::Paragraph, "Text", icons::TYPE_ICON),
        (BlockKind::Heading1, "Heading 1", icons::HEADING_1),
        (BlockKind::Heading2, "Heading 2", icons::HEADING_2),
        (BlockKind::Heading3, "Heading 3", icons::HEADING_3),
        (BlockKind::Heading4, "Heading 4", icons::HEADING_4),
        (BlockKind::BulletList, "Bulleted list", icons::LIST),
        (
            BlockKind::NumberedList,
            "Numbered list",
            icons::LIST_ORDERED,
        ),
        (BlockKind::Todo, "To-do list", icons::LIST_TODO),
        (BlockKind::Toggle, "Toggle list", icons::LIST_TREE),
        (
            BlockKind::ToggleHeading,
            "Toggle heading",
            icons::CHEVRON_DOWN,
        ),
        (BlockKind::Callout, "Callout", icons::INFO),
        (BlockKind::Quote, "Quote", icons::TEXT_QUOTE),
        (BlockKind::Divider, "Divider", icons::MINUS_CIRCLE),
        (BlockKind::Code, "Code", icons::CODE_2),
        (BlockKind::Equation, "Equation", icons::SIGMA),
        (BlockKind::Diagram, "Diagram", icons::GIT_BRANCH),
        (BlockKind::Contents, "Contents", icons::LIST),
        (BlockKind::Breadcrumb, "Breadcrumb", icons::CHEVRON_RIGHT),
        (BlockKind::Table, "Table", icons::TABLE),
        (BlockKind::Columns, "Columns", icons::COLUMNS_2),
        (BlockKind::Tabs, "Tabs", icons::TABLE_2),
        (BlockKind::Image, "Image", icons::IMAGE),
        (BlockKind::Video, "Video", icons::VIDEO),
        (BlockKind::Audio, "Audio", icons::VOLUME_2),
        (BlockKind::Pdf, "PDF", icons::FILE_TEXT),
        (BlockKind::File, "File", icons::PAPERCLIP),
        (BlockKind::Bookmark, "Bookmark", icons::BOOKMARK),
        (BlockKind::PageLink, "Page link", icons::EXTERNAL_LINK),
        (BlockKind::EmbeddedPage, "Embed page", icons::FILE),
        (BlockKind::EmbeddedDatabase, "Database", icons::DATABASE),
        (BlockKind::CanvasEmbed, "Canvas", icons::LAYOUT_GRID),
        (BlockKind::SyncedBlock, "Synced block", icons::REPEAT),
        (BlockKind::Button, "Button", icons::ZAP),
        (BlockKind::DateMention, "Date", icons::CALENDAR),
    ]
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
                    let p_act = pid.clone();
                    let p_sh = pid.clone();

                    column()
                        .modifier(Modifier::new().fill_max_size())
                        .children(move || {
                            let (
                                locked,
                                trashed,
                                block_count,
                                kb_open,
                                bm_open,
                                family,
                                crumb,
                                page_scale,
                                margin_x,
                                trigger,
                                backlinks,
                            ) = app.with(|s| {
                                let meta = s.pages.iter().find(|pg| pg.id == p_col);
                                let bc = s.docs.get(&p_col).map(|d| d.blocks.len()).unwrap_or(0);
                                let eff_font = meta.and_then(|m| m.font).unwrap_or(s.prefs.font);
                                let small = meta.is_some_and(|m| m.small_text);
                                let full = meta.is_some_and(|m| m.full_width);
                                let anc = page_ancestors(&s.pages, &p_col);
                                let crumb = if anc.is_empty() {
                                    "Private".to_string()
                                } else {
                                    anc.iter()
                                        .map(|(_, t)| t.as_str())
                                        .collect::<Vec<_>>()
                                        .join(" / ")
                                };
                                let bl = backlinks_for_page(&s.pages, &s.docs, &p_col);
                                (
                                    meta.is_some_and(|m| m.locked),
                                    meta.is_some_and(|m| m.trashed_at.is_some()),
                                    bc,
                                    s.page_toolbar_open,
                                    s.block_menu_open,
                                    Some(font_family_name(eff_font)),
                                    crumb,
                                    if small { scale * 0.875 } else { scale },
                                    if full { SPACE_12 } else { PAGE_MARGIN },
                                    s.editor_trigger.clone(),
                                    bl,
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
                                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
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
                                                text_action("Restore".into(), p.accent, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| s.restore_page_cmd(&p_res))
                                                    });
                                            });
                                    });
                            }

                            let p_cov = p_col.clone();
                            let p_tit = p_col.clone();
                            let p_blk = p_col.clone();
                            let p_bl = p_col.clone();

                            let _ = lazy_column()
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                                .modifier(Modifier::new().weight(1.0).fill_max_width())
                                .item(move || {
                                    let (cover, icon_em) = app.with(|s| {
                                        s.pages
                                            .iter()
                                            .find(|pg| pg.id == p_cov)
                                            .map(|m| (m.cover.clone(), m.icon.clone()))
                                            .unwrap_or((None, None))
                                    });
                                    if let Some(cov) = cover {
                                        surface()
                                            .modifier(
                                                Modifier::new().fill_max_width().height(Dp(120.0)),
                                            )
                                            .style(SurfaceStyle::Filled {
                                                color: cover_color_for(&cov),
                                            })
                                            .on_click(move || {
                                                if !locked {
                                                    app.with_mut(|s| s.cover_picker_open = true);
                                                }
                                            });
                                    }
                                    if let Some(em) = icon_em {
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(margin_x, SPACE_8),
                                            )
                                            .children(move || {
                                                let em = em.clone();
                                                surface()
                                                    .modifier(
                                                        Modifier::new().size(Dp(48.0), Dp(48.0)),
                                                    )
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
                                                .padding_symmetric(margin_x, SPACE_4),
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
                                                page_scale,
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
                                        let active_tab = s
                                            .active_tab_by_block
                                            .get(&blk.id)
                                            .copied()
                                            .unwrap_or(0);
                                        let sync_alive = if blk.kind == BlockKind::SyncedBlock {
                                            let sid = blk.target_id.as_deref().unwrap_or(&blk.id);
                                            synced_source_exists(&s.docs, sid)
                                        } else {
                                            true
                                        };
                                        let resolved_link = if matches!(
                                            blk.kind,
                                            BlockKind::PageLink | BlockKind::EmbeddedPage
                                        ) {
                                            resolve_page_link(&s.pages, &blk).map(|m| {
                                                (m.id.clone(), m.display_title().to_string())
                                            })
                                        } else {
                                            None
                                        };
                                        let toc = if blk.kind == BlockKind::Contents {
                                            page_toc(doc)
                                        } else {
                                            Vec::new()
                                        };
                                        let anc = if blk.kind == BlockKind::Breadcrumb {
                                            page_ancestors(&s.pages, &p_blk)
                                        } else {
                                            Vec::new()
                                        };
                                        Some((
                                            blk,
                                            ord,
                                            rev,
                                            should_focus,
                                            active_tab,
                                            sync_alive,
                                            resolved_link,
                                            toc,
                                            anc,
                                        ))
                                    });
                                    if let Some((
                                        blk,
                                        ordinal,
                                        blk_rev,
                                        should_focus,
                                        active_tab,
                                        sync_alive,
                                        resolved_link,
                                        toc,
                                        anc,
                                    )) = info
                                    {
                                        if should_focus {
                                            app.with_mut(|s| s.pending_focus_block_id = None);
                                        }
                                        render_block(
                                            app,
                                            p_ed,
                                            blk,
                                            ordinal,
                                            blk_rev,
                                            should_focus,
                                            active_tab,
                                            sync_alive,
                                            toc,
                                            anc,
                                            locked,
                                            margin_x,
                                            p,
                                            page_scale,
                                        )
                                        .resolved_link_optional(resolved_link)
                                        .family_optional(family);
                                    }
                                })
                                .item(move || {
                                    if !backlinks.is_empty() {
                                        let bl_list = backlinks.clone();
                                        let _ = p_bl;
                                        column()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(margin_x, SPACE_16),
                                            )
                                            .children(move || {
                                                hline(p.divider);
                                                spacer().modifier(Modifier::new().height(SPACE_12));
                                                txt(
                                                    "Backlinks".into(),
                                                    FS_SECTION,
                                                    600,
                                                    p.text_muted,
                                                    scale,
                                                )
                                                .family("Inter")
                                                .single_line(true);
                                                spacer().modifier(Modifier::new().height(SPACE_8));
                                                for (bid, title) in bl_list.clone() {
                                                    let bid_c = bid.clone();
                                                    list_row(
                                                        title.clone(),
                                                        true,
                                                        false,
                                                        false,
                                                        p,
                                                        scale,
                                                    )
                                                    .leading_svg(icons::EXTERNAL_LINK)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.navigate(Route::Page(bid_c.clone()))
                                                        })
                                                    });
                                                }
                                            });
                                    }
                                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                                });

                            // Inline trigger strip for /, @, [[
                            if !locked
                                && !trashed
                                && let Some(trig) = trigger
                            {
                                render_trigger_bar(app, p_col.clone(), trig, p, scale);
                            }

                            if kb_open && !locked && !trashed {
                                let p_col = p_col.clone();
                                keyboard_toolbar(bm_open, p)
                                    .on_action(move |code: usize| {
                                        app.with_mut(|s| match code {
                                            0 => s.assistant_open = true,
                                            1 => s.block_menu_open = !s.block_menu_open,
                                            2 => s.page_format_open = !s.page_format_open,
                                            15 => s.block_actions_open = !s.block_actions_open,
                                            3 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.indent_block_by_id(&p_col, &bid, -1);
                                                }
                                            }
                                            4 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.indent_block_by_id(&p_col, &bid, 1);
                                                }
                                            }
                                            5 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.move_block_by_id(&p_col, &bid, -1);
                                                }
                                            }
                                            6 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.move_block_by_id(&p_col, &bid, 1);
                                                }
                                            }
                                            8 => {
                                                let today = today_iso();
                                                s.insert_block(
                                                    &p_col,
                                                    Block::new(BlockKind::DateMention, today),
                                                );
                                            }
                                            9 => s.comments_sheet_open = true,
                                            10 => s.undo_page(&p_col),
                                            11 => s.redo_page(&p_col),
                                            12 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    let len = s
                                                        .docs
                                                        .get(&p_col)
                                                        .and_then(|d| {
                                                            d.blocks.iter().find(|b| b.id == bid)
                                                        })
                                                        .map(|b| b.text.len())
                                                        .unwrap_or(0);
                                                    s.split_block_by_id(&p_col, &bid, len);
                                                } else {
                                                    s.insert_block(
                                                        &p_col,
                                                        Block::new(BlockKind::Paragraph, ""),
                                                    );
                                                }
                                            }
                                            13 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.backspace_block_by_id(&p_col, &bid);
                                                }
                                            }
                                            14 => {
                                                if let Some(bid) = s.active_block_id(&p_col) {
                                                    s.delete_block_by_id(&p_col, &bid);
                                                }
                                            }
                                            _ => {}
                                        })
                                    })
                                    .on_hide(move || {
                                        app.with_mut(|s| {
                                            s.page_toolbar_open = false;
                                            s.block_menu_open = false;
                                            s.block_actions_open = false;
                                            s.page_format_open = false;
                                        })
                                    });
                            }
                        });

                    if app.with(|s| s.block_menu_open) {
                        bottom_sheet(p, scale)
                            .title("Insert block".into())
                            .on_dismiss(move || app.with_mut(|s| s.block_menu_open = false))
                            .children(move || {
                                let p_bm = p_bm.clone();
                                let defs = all_block_defs();
                                let _ = lazy_column()
                                    .scrollbar_behavior(ScrollBarBehavior::Hidden)
                                    .cross_axis_alignment(CrossAxisAlignment::Start)
                                    .modifier(Modifier::new().fill_max_width().height(Dp(340.0)))
                                    .item(move || {
                                        let p_bm = p_bm.clone();
                                        let defs = defs.clone();
                                        flow_row()
                                            .modifier(Modifier::new().fill_max_width())
                                            .item_spacing(SPACE_8)
                                            .line_spacing(SPACE_8)
                                            .children(move || {
                                                for (k, lbl, svg) in defs.clone() {
                                                    let p_ins = p_bm.clone();
                                                    block_tile(lbl.into(), svg, p, scale).on_click(
                                                        move || {
                                                            app.with_mut(|s| {
                                                                let mut blk = Block::new(k, "");
                                                                if k == BlockKind::SyncedBlock {
                                                                    blk.target_id =
                                                                        Some(blk.id.clone());
                                                                } else if k == BlockKind::Button {
                                                                    blk.text =
                                                                        "New sub-page".into();
                                                                    blk.target_id =
                                                                        Some("add_page".into());
                                                                } else if k == BlockKind::Diagram {
                                                                    blk.language =
                                                                        Some("mermaid".into());
                                                                } else if k
                                                                    == BlockKind::DateMention
                                                                {
                                                                    blk.text = today_iso();
                                                                }
                                                                s.insert_block(&p_ins, blk);
                                                                s.block_menu_open = false;
                                                            })
                                                        },
                                                    );
                                                }
                                            });
                                        spacer().modifier(Modifier::new().height(SPACE_16));
                                    });
                            });
                    }

                    if app.with(|s| s.page_format_open) {
                        bottom_sheet(p, scale)
                            .title("Format & Color".into())
                            .on_dismiss(move || app.with_mut(|s| s.page_format_open = false))
                            .children(move || {
                                let p_fmt = p_fmt.clone();
                                let p_col = p_fmt.clone();
                                row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                    .children(move || {
                                        let styles: [(&str, &str); 5] = [
                                            ("B", "**"),
                                            ("I", "*"),
                                            ("U", "__"),
                                            ("S", "~~"),
                                            ("`", "`"),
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
                                color_grid(p, scale).on_pick(move |idx: usize| {
                                    app.with_mut(|s| {
                                        if let Some(bid) = s.active_block_id(&p_col) {
                                            s.set_block_color_cmd(
                                                &p_col,
                                                &bid,
                                                color_name_for_idx(idx),
                                            );
                                        }
                                        s.page_format_open = false;
                                    })
                                });
                                spacer().modifier(Modifier::new().height(SPACE_16));
                            });
                    }

                    if app.with(|s| s.block_actions_open) {
                        bottom_sheet(p, scale)
                            .title("Block actions".into())
                            .on_dismiss(move || app.with_mut(|s| s.block_actions_open = false))
                            .children(move || {
                                let p_dup = p_act.clone();
                                let p_cp = p_act.clone();
                                let p_cm = p_act.clone();
                                let p_dl = p_act.clone();
                                let p_turn = p_act.clone();
                                grouped_list(p).children(move || {
                                    let p_dup = p_dup.clone();
                                    let p_cp = p_cp.clone();
                                    let p_cm = p_cm.clone();
                                    let p_dl = p_dl.clone();
                                    list_row(
                                        "Duplicate block".into(),
                                        false,
                                        false,
                                        true,
                                        p,
                                        scale,
                                    )
                                    .leading_svg(icons::COPY)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            if let Some(bid) = s.active_block_id(&p_dup) {
                                                s.duplicate_block_cmd(&p_dup, &bid);
                                            }
                                            s.block_actions_open = false;
                                        })
                                    });
                                    list_row(
                                        "Copy block link".into(),
                                        false,
                                        false,
                                        true,
                                        p,
                                        scale,
                                    )
                                    .leading_svg(icons::EXTERNAL_LINK)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            if let Some(bid) = s.active_block_id(&p_cp) {
                                                s.copy_text_cmd(&format!(
                                                    "meteon://page/{p_cp}#{bid}"
                                                ));
                                            }
                                            s.block_actions_open = false;
                                        })
                                    });
                                    list_row("Comment".into(), false, false, true, p, scale)
                                        .leading_svg(icons::MESSAGE_CIRCLE)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.block_actions_open = false;
                                                let _ = &p_cm;
                                                s.comments_sheet_open = true;
                                            })
                                        });
                                    list_row("Delete block".into(), false, true, false, p, scale)
                                        .leading_svg(icons::TRASH_2)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                if let Some(bid) = s.active_block_id(&p_dl) {
                                                    s.delete_block_by_id(&p_dl, &bid);
                                                }
                                                s.block_actions_open = false;
                                            })
                                        });
                                });
                                spacer().modifier(Modifier::new().height(SPACE_12));
                                txt("Turn into".into(), FS_SECTION, 600, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                flow_row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .item_spacing(SPACE_8)
                                    .line_spacing(SPACE_8)
                                    .children(move || {
                                        let targets: [(BlockKind, &str); 8] = [
                                            (BlockKind::Paragraph, "Text"),
                                            (BlockKind::Heading1, "H1"),
                                            (BlockKind::Heading2, "H2"),
                                            (BlockKind::BulletList, "Bullet"),
                                            (BlockKind::NumberedList, "Numbered"),
                                            (BlockKind::Todo, "To-do"),
                                            (BlockKind::Quote, "Quote"),
                                            (BlockKind::Callout, "Callout"),
                                        ];
                                        for (tk, lbl) in targets {
                                            let p_t = p_turn.clone();
                                            compact_pill_button(lbl.into(), false, p, scale)
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        if let Some(bid) = s.active_block_id(&p_t) {
                                                            s.convert_block_kind_cmd(
                                                                &p_t, &bid, tk,
                                                            );
                                                        }
                                                        s.block_actions_open = false;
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

#[tessera]
fn render_trigger_bar(
    app: State<AppState>,
    page_id: String,
    trigger: EditorTrigger,
    p: Palette,
    scale: f32,
) {
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .child(move || {
            let p_id = page_id.clone();
            let trig = trigger.clone();
            flow_row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .padding_symmetric(EDGE, SPACE_8),
                )
                .item_spacing(SPACE_8)
                .line_spacing(SPACE_8)
                .children(move || match trig.clone() {
                    EditorTrigger::Slash(q) => {
                        let ql = q.to_lowercase();
                        for (k, lbl, _) in all_block_defs()
                            .into_iter()
                            .filter(|(_, l, _)| ql.is_empty() || l.to_lowercase().contains(&ql))
                            .take(6)
                        {
                            let p_c = p_id.clone();
                            compact_pill_button(lbl.into(), false, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    if let Some(bid) = s.active_block_id(&p_c) {
                                        s.convert_block_kind_cmd(&p_c, &bid, k);
                                        s.update_block_text_by_id(&p_c, &bid, String::new());
                                        s.bump_block_rev(&bid);
                                    }
                                    s.editor_trigger = None;
                                })
                            });
                        }
                    }
                    EditorTrigger::Mention(_) => {
                        let today = today_iso();
                        let p_c = p_id.clone();
                        compact_pill_button(format!("@{today}"), true, p, scale).on_click(
                            move || {
                                app.with_mut(|s| {
                                    if let Some(bid) = s.active_block_id(&p_c) {
                                        s.apply_trigger_date(&p_c, &bid, &today);
                                    }
                                })
                            },
                        );
                    }
                    EditorTrigger::WikiLink(q) => {
                        let ql = q.to_lowercase();
                        let matches: Vec<(String, String)> = app.with(|s| {
                            s.pages
                                .iter()
                                .filter(|pg| {
                                    pg.trashed_at.is_none()
                                        && (ql.is_empty()
                                            || pg.display_title().to_lowercase().contains(&ql))
                                })
                                .take(5)
                                .map(|pg| (pg.id.clone(), pg.display_title().to_string()))
                                .collect()
                        });
                        for (tid, tname) in matches {
                            let p_c = p_id.clone();
                            let t_c = tname.clone();
                            compact_pill_button(tname, false, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    if let Some(bid) = s.active_block_id(&p_c) {
                                        s.apply_trigger_page_link(&p_c, &bid, &tid, &t_c);
                                    }
                                })
                            });
                        }
                    }
                });
        });
}

#[allow(clippy::too_many_arguments)]
#[tessera]
fn render_block(
    app: State<AppState>,
    p_ed: String,
    blk: Block,
    ordinal: usize,
    blk_rev: u64,
    should_focus: bool,
    active_tab: usize,
    sync_alive: bool,
    resolved_link: Option<(String, String)>,
    toc: Vec<(String, u8, String)>,
    anc: Vec<(String, String)>,
    locked: bool,
    family: Option<&'static str>,
    margin_x: Dp,
    p: Palette,
    scale: f32,
) {
    let kind = blk.kind;
    let bid = blk.id;
    let text_val = blk.text;
    let checked = blk.checked;
    let expanded = blk.expanded;
    let lang = blk.language.unwrap_or_else(|| "text".into());
    let wrap = blk.wrap;
    let header_row = blk.header_row;
    let target_id = blk.target_id.unwrap_or_default();
    let caption = blk.caption.unwrap_or_default();
    let table_rows = blk.table_rows;
    let color_name = blk.style.color;
    let fg = color_from_name(color_name.as_deref(), p);
    let tint_bg = block_tint_bg(color_name.as_deref(), p);
    let indent_pad = Dp(margin_x.0 + (blk.indent as f64) * 20.0);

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
            let lang = lang.clone();
            let target_id = target_id.clone();
            let caption = caption.clone();
            let table_rows = table_rows.clone();
            let resolved_link = resolved_link.clone();
            let toc = toc.clone();
            let anc = anc.clone();

            match kind {
                BlockKind::Heading1 => {
                    bare_input(tv, "Heading 1".into(), locked, FS_H1, 700, p, scale)
                        .family_optional(family)
                        .sync_key(bid_key)
                        .sync_rev(blk_rev)
                        .auto_focus(should_focus)
                        .on_enter_split(make_split(app, p_sp, bid_sp))
                        .on_change(make_change(app, p_ed, bid_ed));
                }
                BlockKind::Heading2 => {
                    bare_input(tv, "Heading 2".into(), locked, FS_H2, 700, p, scale)
                        .family_optional(family)
                        .sync_key(bid_key)
                        .sync_rev(blk_rev)
                        .auto_focus(should_focus)
                        .on_enter_split(make_split(app, p_sp, bid_sp))
                        .on_change(make_change(app, p_ed, bid_ed));
                }
                BlockKind::Heading3 => {
                    bare_input(tv, "Heading 3".into(), locked, FS_H3, 600, p, scale)
                        .family_optional(family)
                        .sync_key(bid_key)
                        .sync_rev(blk_rev)
                        .auto_focus(should_focus)
                        .on_enter_split(make_split(app, p_sp, bid_sp))
                        .on_change(make_change(app, p_ed, bid_ed));
                }
                BlockKind::Heading4 => {
                    bare_input(tv, "Heading 4".into(), locked, FS_BODY, 700, p, scale)
                        .family_optional(family)
                        .sync_key(bid_key)
                        .sync_rev(blk_rev)
                        .auto_focus(should_focus)
                        .on_enter_split(make_split(app, p_sp, bid_sp))
                        .on_change(make_change(app, p_ed, bid_ed));
                }
                BlockKind::Todo => {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_chk_c = p_chk.clone();
                            let bid_chk_c = bid_chk.clone();
                            check_box(checked, p).on_click(move || {
                                app.with_mut(|s| s.toggle_todo_by_id(&p_chk_c, &bid_chk_c))
                            });
                            spacer().modifier(Modifier::new().width(SPACE_12));
                            let p_sp = p_sp.clone();
                            let bid_sp = bid_sp.clone();
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            bare_input(tv.clone(), "To-do".into(), locked, FS_BODY, 400, p, scale)
                                .family_optional(family)
                                .sync_key(bid_key.clone())
                                .sync_rev(blk_rev)
                                .auto_focus(should_focus)
                                .on_enter_split(make_split(app, p_sp, bid_sp))
                                .on_change(make_change(app, p_ed, bid_ed));
                        });
                }
                BlockKind::BulletList => {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            txt("•".into(), FS_H3, 700, fg, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().width(SPACE_12));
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
                            .on_enter_split(make_split(app, p_sp, bid_sp))
                            .on_change(make_change(app, p_ed, bid_ed));
                        });
                }
                BlockKind::NumberedList => {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            txt(format!("{ordinal}."), FS_BODY, 500, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().width(SPACE_8));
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
                            .on_enter_split(make_split(app, p_sp, bid_sp))
                            .on_change(make_change(app, p_ed, bid_ed));
                        });
                }
                BlockKind::Toggle | BlockKind::ToggleHeading => {
                    let is_h = kind == BlockKind::ToggleHeading;
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Start)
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
                                app.with_mut(|s| s.toggle_expanded_by_id(&p_tog_c, &bid_tog_c))
                            });
                            spacer().modifier(Modifier::new().width(SPACE_4));
                            let p_sp = p_sp.clone();
                            let bid_sp = bid_sp.clone();
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            bare_input(
                                tv.clone(),
                                if is_h {
                                    "Toggle heading".into()
                                } else {
                                    "Toggle".into()
                                },
                                locked,
                                if is_h { FS_H2 } else { FS_BODY },
                                if is_h { 700 } else { 400 },
                                p,
                                scale,
                            )
                            .family_optional(family)
                            .sync_key(bid_key.clone())
                            .sync_rev(blk_rev)
                            .auto_focus(should_focus)
                            .on_enter_split(make_split(app, p_sp, bid_sp))
                            .on_change(make_change(app, p_ed, bid_ed));
                        });
                }
                BlockKind::Quote => {
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(Dp(0.0), SPACE_4),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .children(move || {
                            surface()
                                .modifier(Modifier::new().width(Dp(3.0)).height(Dp(24.0)))
                                .style(SurfaceStyle::Filled { color: fg });
                            spacer().modifier(Modifier::new().width(SPACE_12));
                            let p_sp = p_sp.clone();
                            let bid_sp = bid_sp.clone();
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            bare_input(tv.clone(), "Quote".into(), locked, FS_BODY, 400, p, scale)
                                .family_optional(family)
                                .sync_key(bid_key.clone())
                                .sync_rev(blk_rev)
                                .auto_focus(should_focus)
                                .on_enter_split(make_split(app, p_sp, bid_sp))
                                .on_change(make_change(app, p_ed, bid_ed));
                        });
                }
                BlockKind::Callout => {
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::Filled { color: tint_bg })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let p_ed = p_ed.clone();
                            let p_sp = p_sp.clone();
                            let bid_ed = bid_ed.clone();
                            let bid_sp = bid_sp.clone();
                            let bid_key = bid_key.clone();
                            let tv = tv.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .cross_axis_alignment(CrossAxisAlignment::Start)
                                .children(move || {
                                    icon_vec(icons::INFO, Dp(18.0), fg);
                                    spacer().modifier(Modifier::new().width(SPACE_12));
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
                                    .on_enter_split(make_split(app, p_sp, bid_sp))
                                    .on_change(make_change(app, p_ed, bid_ed));
                                });
                        });
                }
                BlockKind::Code | BlockKind::Diagram => {
                    let is_diag = kind == BlockKind::Diagram;
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::Filled { color: p.pill })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            let bid_key = bid_key.clone();
                            let tv = tv.clone();
                            let lang = lang.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .children(move || {
                                    let p_lg = p_ed.clone();
                                    let b_lg = bid_ed.clone();
                                    let p_wr = p_ed.clone();
                                    let b_wr = bid_ed.clone();
                                    let cp_txt = tv.clone();
                                    let lang_lbl = lang.clone();
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let p_lg = p_lg.clone();
                                            let b_lg = b_lg.clone();
                                            let p_wr = p_wr.clone();
                                            let b_wr = b_wr.clone();
                                            let cp_txt = cp_txt.clone();
                                            text_action(
                                                if is_diag {
                                                    format!("Diagram · {lang_lbl}")
                                                } else {
                                                    lang_lbl.clone()
                                                },
                                                p.text_muted,
                                                scale,
                                            )
                                            .on_click(
                                                move || {
                                                    if !locked && !is_diag {
                                                        app.with_mut(|s| {
                                                            s.cycle_code_language_cmd(&p_lg, &b_lg)
                                                        })
                                                    }
                                                },
                                            );
                                            row()
                                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                                .children(move || {
                                                    let p_wr = p_wr.clone();
                                                    let b_wr = b_wr.clone();
                                                    let cp_txt = cp_txt.clone();
                                                    text_action(
                                                        if wrap {
                                                            "Wrap on".into()
                                                        } else {
                                                            "Wrap".into()
                                                        },
                                                        if wrap { p.accent } else { p.text_muted },
                                                        scale,
                                                    )
                                                    .on_click(move || {
                                                        if !locked {
                                                            app.with_mut(|s| {
                                                                s.toggle_code_wrap_cmd(&p_wr, &b_wr)
                                                            })
                                                        }
                                                    });
                                                    spacer()
                                                        .modifier(Modifier::new().width(SPACE_12));
                                                    text_action("Copy".into(), p.accent, scale)
                                                        .on_click(move || {
                                                            app.with_mut(|s| {
                                                                s.copy_text_cmd(&cp_txt)
                                                            })
                                                        });
                                                });
                                        });
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    let p_ed = p_ed.clone();
                                    let bid_ed = bid_ed.clone();
                                    bare_input(
                                        tv.clone(),
                                        if is_diag {
                                            "graph LR\n  A --> B".into()
                                        } else {
                                            "// Write code…".into()
                                        },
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
                                    .single_line(false)
                                    .on_change(make_change(app, p_ed, bid_ed));
                                });
                        });
                }
                BlockKind::Equation => {
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            let bid_key = bid_key.clone();
                            let tv = tv.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    icon_vec(icons::SIGMA, Dp(18.0), p.text_muted);
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                    let p_ed = p_ed.clone();
                                    let bid_ed = bid_ed.clone();
                                    bare_input(
                                        tv.clone(),
                                        "LaTeX equation…".into(),
                                        locked,
                                        FS_BODY,
                                        400,
                                        p,
                                        scale,
                                    )
                                    .family("JetBrains Mono")
                                    .sync_key(bid_key.clone())
                                    .sync_rev(blk_rev)
                                    .auto_focus(should_focus)
                                    .on_change(make_change(app, p_ed, bid_ed));
                                });
                        });
                }
                BlockKind::Contents => {
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::Filled { color: p.pill })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let toc = toc.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .children(move || {
                                    txt(
                                        "Table of contents".into(),
                                        FS_CAPTION,
                                        600,
                                        p.text_muted,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    if toc.is_empty() {
                                        muted_txt(
                                            "Add headings to populate contents".into(),
                                            FS_CAPTION,
                                            p,
                                            scale,
                                        );
                                    } else {
                                        for (_, lvl, title) in toc.clone() {
                                            let pad = Dp(((lvl - 1) as f64) * 12.0);
                                            row()
                                                .modifier(
                                                    Modifier::new()
                                                        .fill_max_width()
                                                        .padding_symmetric(pad, SPACE_2),
                                                )
                                                .children(move || {
                                                    txt(
                                                        title.clone(),
                                                        FS_SECTION,
                                                        400,
                                                        p.text,
                                                        scale,
                                                    )
                                                    .family("Inter")
                                                    .single_line(true);
                                                });
                                        }
                                    }
                                });
                        });
                }
                BlockKind::Breadcrumb => {
                    flow_row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(Dp(0.0), SPACE_4),
                        )
                        .item_spacing(SPACE_6)
                        .children(move || {
                            if anc.is_empty() {
                                muted_txt("Private".into(), FS_CAPTION, p, scale);
                            } else {
                                for (aid, name) in anc.clone() {
                                    text_action(format!("{name} /"), p.text_muted, scale).on_click(
                                        move || {
                                            app.with_mut(|s| s.navigate(Route::Page(aid.clone())))
                                        },
                                    );
                                }
                            }
                        });
                }
                BlockKind::Table => {
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let rows_c = table_rows.clone();
                            let p_tb = p_ed.clone();
                            let b_tb = bid_ed.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    for (ri, rvec) in rows_c.iter().cloned().enumerate() {
                                        let is_hdr = header_row && ri == 0;
                                        let p_r = p_tb.clone();
                                        let b_r = b_tb.clone();
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(SPACE_8, SPACE_4),
                                            )
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                for (ci, cell_val) in
                                                    rvec.iter().cloned().enumerate()
                                                {
                                                    let p_c = p_r.clone();
                                                    let b_c = b_r.clone();
                                                    surface()
                                                        .modifier(
                                                            Modifier::new()
                                                                .weight(1.0)
                                                                .padding_all(SPACE_4),
                                                        )
                                                        .style(SurfaceStyle::Filled {
                                                            color: if is_hdr {
                                                                p.pill
                                                            } else {
                                                                Color::TRANSPARENT
                                                            },
                                                        })
                                                        .child(move || {
                                                            bare_input(
                                                                cell_val.clone(),
                                                                "…".into(),
                                                                locked,
                                                                FS_SECTION,
                                                                if is_hdr { 600 } else { 400 },
                                                                p,
                                                                scale,
                                                            )
                                                            .family("Inter")
                                                            .sync_key(format!("{b_c}:{ri}:{ci}"))
                                                            .sync_rev(blk_rev)
                                                            .on_change(make_cell_change(
                                                                app,
                                                                p_c.clone(),
                                                                b_c.clone(),
                                                                ri,
                                                                ci,
                                                            ));
                                                        });
                                                }
                                            });
                                        hline(p.divider);
                                    }
                                    if !locked {
                                        let p_ar = p_tb.clone();
                                        let b_ar = b_tb.clone();
                                        let p_ac = p_tb.clone();
                                        let b_ac = b_tb.clone();
                                        let p_hd = p_tb.clone();
                                        let b_hd = b_tb.clone();
                                        let p_rr = p_tb.clone();
                                        let b_rr = b_tb.clone();
                                        let last_r = rows_c.len().saturating_sub(1);
                                        row()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_symmetric(SPACE_8, SPACE_6),
                                            )
                                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                            .children(move || {
                                                let p_ar = p_ar.clone();
                                                let b_ar = b_ar.clone();
                                                let p_ac = p_ac.clone();
                                                let b_ac = b_ac.clone();
                                                let p_hd = p_hd.clone();
                                                let b_hd = b_hd.clone();
                                                let p_rr = p_rr.clone();
                                                let b_rr = b_rr.clone();
                                                text_action("+ Row".into(), p.accent, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.table_op_cmd(
                                                                &p_ar, &b_ar, "add_row", 0,
                                                            )
                                                        })
                                                    });
                                                text_action("+ Col".into(), p.accent, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.table_op_cmd(
                                                                &p_ac, &b_ac, "add_col", 0,
                                                            )
                                                        })
                                                    });
                                                text_action("− Row".into(), p.text_muted, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.table_op_cmd(
                                                                &p_rr, &b_rr, "rem_row", last_r,
                                                            )
                                                        })
                                                    });
                                                text_action(
                                                    if header_row {
                                                        "Header ✓".into()
                                                    } else {
                                                        "Header".into()
                                                    },
                                                    p.text_muted,
                                                    scale,
                                                )
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.table_op_cmd(&p_hd, &b_hd, "header", 0)
                                                    })
                                                });
                                            });
                                    }
                                });
                        });
                }
                BlockKind::Columns => {
                    let cols = table_rows
                        .first()
                        .cloned()
                        .unwrap_or_else(|| vec![String::new(), String::new()]);
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (ci, cv) in cols.iter().cloned().enumerate() {
                                let p_c = p_ed.clone();
                                let b_c = bid_ed.clone();
                                surface()
                                    .modifier(Modifier::new().weight(1.0).padding_all(SPACE_8))
                                    .style(SurfaceStyle::FilledOutlined {
                                        fill_color: p.card,
                                        border_color: p.divider,
                                        border_width: Dp(1.0),
                                    })
                                    .shape(Shape::rounded_rectangle(RADIUS_8))
                                    .child(move || {
                                        bare_input(
                                            cv.clone(),
                                            format!("Column {}", ci + 1),
                                            locked,
                                            FS_BODY,
                                            400,
                                            p,
                                            scale,
                                        )
                                        .family_optional(family)
                                        .sync_key(format!("{b_c}:col:{ci}"))
                                        .sync_rev(blk_rev)
                                        .on_change(
                                            make_cell_change(app, p_c.clone(), b_c.clone(), 0, ci),
                                        );
                                    });
                                if ci + 1 < cols.len() {
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                }
                            }
                        });
                }
                BlockKind::Tabs => {
                    let tabs = if table_rows.is_empty() {
                        vec![vec!["Tab 1".into(), String::new()]]
                    } else {
                        table_rows.clone()
                    };
                    let sel = active_tab.min(tabs.len().saturating_sub(1));
                    let sel_body = tabs
                        .get(sel)
                        .and_then(|r| r.get(1))
                        .cloned()
                        .unwrap_or_default();
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let tabs_h = tabs.clone();
                            let p_tb = p_ed.clone();
                            let b_tb = bid_ed.clone();
                            let sel_body = sel_body.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .children(move || {
                                    let tabs_h = tabs_h.clone();
                                    let p_at = p_tb.clone();
                                    let b_at = b_tb.clone();
                                    flow_row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .item_spacing(SPACE_6)
                                        .children(move || {
                                            for (ti, tvec) in tabs_h.iter().cloned().enumerate() {
                                                let lbl = tvec
                                                    .first()
                                                    .cloned()
                                                    .unwrap_or_else(|| format!("Tab {}", ti + 1));
                                                let b_sel = b_at.clone();
                                                compact_pill_button(lbl, ti == sel, p, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.active_tab_by_block
                                                                .insert(b_sel.clone(), ti);
                                                        })
                                                    });
                                            }
                                            if !locked {
                                                let p_a = p_at.clone();
                                                let b_a = b_at.clone();
                                                compact_pill_button("+".into(), false, p, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.table_op_cmd(&p_a, &b_a, "add_tab", 0)
                                                        })
                                                    });
                                            }
                                        });
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    bare_input(
                                        sel_body.clone(),
                                        "Tab content…".into(),
                                        locked,
                                        FS_BODY,
                                        400,
                                        p,
                                        scale,
                                    )
                                    .family_optional(family)
                                    .sync_key(format!("{b_tb}:tab:{sel}"))
                                    .sync_rev(blk_rev)
                                    .on_change(
                                        make_cell_change(app, p_tb.clone(), b_tb.clone(), sel, 1),
                                    );
                                });
                        });
                }
                BlockKind::SyncedBlock => {
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: if sync_alive { p.accent } else { p.danger },
                            border_width: Dp(1.5),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let p_ed = p_ed.clone();
                            let bid_ed = bid_ed.clone();
                            let bid_key = bid_key.clone();
                            let tv = tv.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .children(move || {
                                    let p_us = p_ed.clone();
                                    let b_us = bid_ed.clone();
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                        .children(move || {
                                            let p_us = p_us.clone();
                                            let b_us = b_us.clone();
                                            txt(
                                                if sync_alive {
                                                    "Synced block".into()
                                                } else {
                                                    "Source deleted".into()
                                                },
                                                FS_CAPTION,
                                                600,
                                                if sync_alive { p.accent } else { p.danger },
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(true);
                                            if !locked {
                                                text_action("Unsync".into(), p.text_muted, scale)
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.unsync_block_cmd(&p_us, &b_us)
                                                        })
                                                    });
                                            }
                                        });
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    let p_ed = p_ed.clone();
                                    let bid_ed = bid_ed.clone();
                                    bare_input(
                                        tv.clone(),
                                        "Synced content…".into(),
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
                                    .on_change(make_change(app, p_ed, bid_ed));
                                });
                        });
                }
                BlockKind::Button => {
                    let lbl = if tv.trim().is_empty() {
                        "New sub-page".into()
                    } else {
                        tv.clone()
                    };
                    let act_tid = target_id.clone();
                    primary_button(lbl, !locked, p, scale).on_click(move || {
                        app.with_mut(|s| {
                            if act_tid == "add_page" || act_tid.is_empty() {
                                s.create_page("Untitled", None, BlockDoc::with_empty_paragraph());
                            } else {
                                s.navigate(Route::Page(act_tid.clone()));
                            }
                        })
                    });
                }
                BlockKind::PageLink | BlockKind::EmbeddedPage => {
                    let (label, alive, dest_id) = match resolved_link {
                        Some((id, title)) => (title, true, Some(id)),
                        None if !target_id.is_empty() => ("Page deleted".into(), false, None),
                        None => (
                            if tv.trim().is_empty() {
                                "Unlinked page".into()
                            } else {
                                tv.clone()
                            },
                            true,
                            None,
                        ),
                    };
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: if alive { p.divider } else { p.danger },
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .on_click(move || {
                            if let Some(id) = dest_id.clone() {
                                app.with_mut(|s| s.navigate(Route::Page(id)));
                            }
                        })
                        .child(move || {
                            let label = label.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    icon_vec(
                                        icons::FILE_TEXT,
                                        Dp(18.0),
                                        if alive { p.accent } else { p.danger },
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                    txt(
                                        label.clone(),
                                        FS_BODY,
                                        500,
                                        if alive { p.text } else { p.danger },
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                });
                        });
                }
                BlockKind::EmbeddedDatabase | BlockKind::CanvasEmbed => {
                    let is_db = kind == BlockKind::EmbeddedDatabase;
                    let tid = target_id.clone();
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .on_click(move || {
                            app.with_mut(|s| {
                                if is_db {
                                    let id = if tid.is_empty() {
                                        s.ensure_default_database()
                                    } else {
                                        tid.clone()
                                    };
                                    s.navigate(Route::Database(id));
                                } else {
                                    s.navigate(Route::Canvas(if tid.is_empty() {
                                        "default".into()
                                    } else {
                                        tid.clone()
                                    }));
                                }
                            })
                        })
                        .child(move || {
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    icon_vec(
                                        if is_db {
                                            icons::DATABASE
                                        } else {
                                            icons::LAYOUT_GRID
                                        },
                                        Dp(18.0),
                                        p.accent,
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_8));
                                    txt(
                                        if is_db {
                                            "Open database".into()
                                        } else {
                                            "Open canvas".into()
                                        },
                                        FS_BODY,
                                        500,
                                        p.text,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                });
                        });
                }
                BlockKind::DateMention => {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            status_pill(
                                format!(
                                    "@{}",
                                    if tv.is_empty() {
                                        today_iso()
                                    } else {
                                        tv.clone()
                                    }
                                ),
                                p,
                                scale,
                            );
                        });
                }
                BlockKind::Image
                | BlockKind::Video
                | BlockKind::Audio
                | BlockKind::Pdf
                | BlockKind::File
                | BlockKind::Bookmark => {
                    let (icon_svg, title_lbl, is_bm) = match kind {
                        BlockKind::Image => (icons::IMAGE, "Image", false),
                        BlockKind::Video => (icons::VIDEO, "Video", false),
                        BlockKind::Audio => (icons::VOLUME_2, "Audio", false),
                        BlockKind::Pdf => (icons::FILE_TEXT, "PDF", false),
                        BlockKind::Bookmark => (icons::BOOKMARK, "Bookmark", true),
                        _ => (icons::PAPERCLIP, "File", false),
                    };
                    surface()
                        .modifier(Modifier::new().fill_max_width())
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            let p_cap = p_ed.clone();
                            let b_cap = bid_ed.clone();
                            let p_tg = p_ed.clone();
                            let b_tg = bid_ed.clone();
                            let cap_v = caption.clone();
                            let tg_v = target_id.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                                .children(move || {
                                    let p_cap = p_cap.clone();
                                    let b_cap = b_cap.clone();
                                    let p_tg = p_tg.clone();
                                    let b_tg = b_tg.clone();
                                    let cap_v = cap_v.clone();
                                    let tg_v = tg_v.clone();
                                    row()
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            icon_vec(icon_svg, Dp(18.0), p.text_muted);
                                            spacer().modifier(Modifier::new().width(SPACE_8));
                                            txt(title_lbl.into(), FS_SECTION, 600, p.text, scale)
                                                .family("Inter")
                                                .single_line(true);
                                        });
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    bare_input(
                                        tg_v.clone(),
                                        if is_bm {
                                            "Reference URL or path…".into()
                                        } else {
                                            "Vault path (Android SAF picker pending)".into()
                                        },
                                        locked,
                                        FS_CAPTION,
                                        400,
                                        p,
                                        scale,
                                    )
                                    .family("JetBrains Mono")
                                    .sync_key(format!("{b_tg}:tg"))
                                    .sync_rev(blk_rev)
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| {
                                                s.set_block_target_cmd(&p_tg, &b_tg, v.clone());
                                            });
                                            v
                                        },
                                    );
                                    spacer().modifier(Modifier::new().height(SPACE_4));
                                    bare_input(
                                        cap_v.clone(),
                                        "Add caption / alt text…".into(),
                                        locked,
                                        FS_CAPTION,
                                        400,
                                        p,
                                        scale,
                                    )
                                    .family("Inter")
                                    .sync_key(format!("{b_cap}:cap"))
                                    .sync_rev(blk_rev)
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| {
                                                s.set_block_caption_cmd(&p_cap, &b_cap, v.clone());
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
                                .padding_symmetric(Dp(0.0), SPACE_8),
                        )
                        .style(SurfaceStyle::Filled {
                            color: Color::TRANSPARENT,
                        })
                        .child(move || hline(p.divider));
                }
                BlockKind::Paragraph => {
                    bare_input(
                        tv,
                        "Type /, @, [[ or text…".into(),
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
