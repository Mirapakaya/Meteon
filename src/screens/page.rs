//! S11 Page (clean flowing document, NO per-block buttons!), S12 KeyboardToolbar,
//! S13 BlockMenuGrid, S14 Inline Format & Color sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use crate::screens::page_sheets::page_sheets;
use meteon_core::{
    editor::{Block, BlockKind},
    rich_text::{MarkKind, RichBlock},
};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::lazy_column,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier, State, tessera};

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
            boxed().modifier(Modifier::new().fill_max_size()).children(move || {
                let p_col = pid.clone();
                let p_bm = pid.clone();
                let p_fmt = pid.clone();
                let p_sh = pid.clone();

                column().modifier(Modifier::new().fill_max_size()).children(move || {
                    let (locked, trashed, block_count, kb_open, bm_open, family) = app.with(|s| {
                        let meta = s.pages.iter().find(|pg| pg.id == p_col);
                        let bc = s.docs.get(&p_col).map(|d| d.blocks.len()).unwrap_or(0);
                        (
                            meta.is_some_and(|m| m.locked),
                            meta.is_some_and(|m| m.trashed_at.is_some()),
                            bc,
                            s.page_toolbar_open,
                            s.block_menu_open,
                            Some(font_family_name(s.prefs.font)),
                        )
                    });

                    page_top_bar(
                        "Private".into(),
                        locked,
                        p,
                        scale,
                        Some(Callback::new(move || { app.with_mut(|s| { s.go_back(); }); })),
                        Some(Callback::new(move || app.with_mut(|s| s.move_sheet_open = true))),
                        Some(Callback::new(move || app.with_mut(|s| s.export_sheet_open = true))),
                        Some(Callback::new(move || app.with_mut(|s| s.page_actions_open = true))),
                    );

                    if trashed {
                        let p_res = p_col.clone();
                        surface().modifier(Modifier::new().fill_max_width()).style(SurfaceStyle::Filled { color: p.highlight }).child(move || {
                            let p_res = p_res.clone();
                            row().modifier(Modifier::new().fill_max_width().padding_symmetric(EDGE, SPACE_8)).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                let p_res = p_res.clone();
                                txt("This page is in Trash".into(), FS_SECTION, 500, p.text, Some("Inter"), Some(true), scale);
                                spacer().modifier(Modifier::new().weight(1.0));
                                text_action("Restore".into(), p.accent, scale, Some(Callback::new(move || app.with_mut(|s| {
                                    if let Some(pg) = s.pages.iter_mut().find(|x| x.id == p_res) { pg.trashed_at = None; }
                                    s.persist_workspace();
                                }))));
                            });
                        });
                    }

                    let p_cov = p_col.clone();
                    let p_tit = p_col.clone();
                    let p_blk = p_col.clone();
                    let p_tb = p_col.clone();

                    let _ = lazy_column()
                        .modifier(Modifier::new().fill_max_width().weight(1.0))
                        .item_spacing(SPACE_8)
                        .item(move || {
                            let (cover, icon) = app.with(|s| {
                                let m = s.pages.iter().find(|pg| pg.id == p_cov);
                                (m.and_then(|x| x.cover.clone()), m.and_then(|x| x.icon.clone()))
                            });
                            if let Some(cov) = cover {
                                surface().modifier(Modifier::new().fill_max_width().height(Dp(132.0))).style(SurfaceStyle::Filled { color: cover_color_for(&cov) });
                            }
                            if let Some(em) = icon {
                                row().modifier(Modifier::new().fill_max_width().padding_symmetric(PAGE_MARGIN, SPACE_8)).children(move || {
                                    let em = em.clone();
                                    surface().style(SurfaceStyle::Filled { color: Color::TRANSPARENT })
                                        .on_click(move || app.with_mut(|s| s.icon_picker_open = true))
                                        .child(move || txt(em.clone(), 42.0, 400, p.text, None, Some(true), scale));
                                });
                            }
                        })
                        .item(move || {
                            let p_t = p_tit.clone();
                            column().modifier(Modifier::new().fill_max_width().padding_symmetric(PAGE_MARGIN, SPACE_4)).children(move || {
                                let p_t2 = p_t.clone();
                                let title = app.with(|s| s.pages.iter().find(|pg| pg.id == p_t).map(|m| m.title.clone()).unwrap_or_default());
                                bare_input(title, "New page".into(), locked, FS_TITLE, 700, family, p, scale, Some(CallbackWith::new(move |val: String| {
                                    app.with_mut(|s| {
                                        if let Some(m) = s.pages.iter_mut().find(|pg| pg.id == p_t2) { m.title = val.clone(); }
                                        s.persist_page(&p_t2);
                                    });
                                    val
                                })));
                            });
                        })
                        .items(block_count, move |i| {
                            let p_ed = p_blk.clone();
                            if let Some(blk) = app.with(|s| s.docs.get(&p_blk).and_then(|d| d.blocks.get(i).cloned())) {
                                let kind = blk.kind;
                                let text_val = blk.text;
                                let checked = blk.checked;
                                column().modifier(Modifier::new().fill_max_width().padding_symmetric(PAGE_MARGIN, SPACE_2)).children(move || {
                                    let p_ed = p_ed.clone();
                                    let p_chk = p_ed.clone();
                                    let tv = text_val.clone();
                                    match kind {
                                        BlockKind::Heading1 => bare_input(tv, "Heading 1".into(), locked, FS_H1, 700, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v }))),
                                        BlockKind::Heading2 => bare_input(tv, "Heading 2".into(), locked, FS_H2, 600, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v }))),
                                        BlockKind::Heading3 => bare_input(tv, "Heading 3".into(), locked, FS_H3, 600, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v }))),
                                        BlockKind::Todo => {
                                            row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                                let p_ed = p_ed.clone();
                                                let p_chk = p_chk.clone();
                                                let tv = tv.clone();
                                                check_box(checked, p, Some(Callback::new(move || app.with_mut(|s| s.toggle_todo_block(&p_chk, i)))));
                                                spacer().modifier(Modifier::new().width(SPACE_12));
                                                bare_input(tv, "To-do".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                            });
                                        }
                                        BlockKind::BulletList => {
                                            row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Start).children(move || {
                                                let p_ed = p_ed.clone();
                                                let tv = tv.clone();
                                                txt("•".into(), FS_BODY, 700, p.text, None, Some(true), scale);
                                                spacer().modifier(Modifier::new().width(SPACE_12));
                                                bare_input(tv, "List item".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                            });
                                        }
                                        BlockKind::NumberedList => {
                                            row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Start).children(move || {
                                                let p_ed = p_ed.clone();
                                                let tv = tv.clone();
                                                txt(format!("{}.", i + 1), FS_BODY, 500, p.text_muted, Some("Inter"), Some(true), scale);
                                                spacer().modifier(Modifier::new().width(SPACE_8));
                                                bare_input(tv, "List item".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                            });
                                        }
                                        BlockKind::Quote => {
                                            row().modifier(Modifier::new().fill_max_width()).children(move || {
                                                let p_ed = p_ed.clone();
                                                let tv = tv.clone();
                                                surface().modifier(Modifier::new().width(Dp(3.0)).height(Dp(28.0))).style(SurfaceStyle::Filled { color: p.text });
                                                spacer().modifier(Modifier::new().width(SPACE_12));
                                                bare_input(tv, "Quote".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                            });
                                        }
                                        BlockKind::Callout => {
                                            surface().modifier(Modifier::new().fill_max_width()).style(SurfaceStyle::Filled { color: p.pill }).shape(Shape::rounded_rectangle(RADIUS_8)).child(move || {
                                                let p_ed = p_ed.clone();
                                                let tv = tv.clone();
                                                row().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                                    let p_ed = p_ed.clone();
                                                    let tv = tv.clone();
                                                    icon_vec(icons::INFO, Dp(18.0), p.text_muted);
                                                    spacer().modifier(Modifier::new().width(SPACE_12));
                                                    bare_input(tv, "Callout…".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                                });
                                            });
                                        }
                                        BlockKind::Code => {
                                            surface().modifier(Modifier::new().fill_max_width()).style(SurfaceStyle::Filled { color: p.pill }).shape(Shape::rounded_rectangle(RADIUS_8)).child(move || {
                                                let p_ed = p_ed.clone();
                                                let tv = tv.clone();
                                                column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).children(move || {
                                                    let p_ed = p_ed.clone();
                                                    let tv = tv.clone();
                                                    txt("plain text".into(), FS_CAPTION, 500, p.text_muted, Some("JetBrains Mono"), Some(true), scale);
                                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                                    bare_input(tv, "Code…".into(), locked, FS_SECTION, 400, Some("JetBrains Mono"), p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v })));
                                                });
                                            });
                                        }
                                        BlockKind::Divider => {
                                            surface().modifier(Modifier::new().fill_max_width().padding_symmetric(Dp(0.0), SPACE_8)).style(SurfaceStyle::Filled { color: Color::TRANSPARENT }).child(move || hline(p.divider));
                                        }
                                        _ => bare_input(tv, "Type something…".into(), locked, FS_BODY, 400, family, p, scale, Some(CallbackWith::new(move |v: String| { app.with_mut(|s| { s.focused_block_index = Some(i); s.update_block_text(&p_ed, i, v.clone()); }); v }))),
                                    }
                                });
                            }
                        })
                        .item(move || spacer().modifier(Modifier::new().height(Dp(160.0))));

                    if kb_open && !locked {
                        keyboard_toolbar(
                            bm_open,
                            p,
                            Some(CallbackWith::new(move |code: usize| {
                                app.with_mut(|s| match code {
                                    0 => s.assistant_open = true,
                                    1 => s.block_menu_open = !s.block_menu_open,
                                    2 => s.page_format_open = !s.page_format_open,
                                    3 | 4 => s.toast = Some("Updated indent".into()),
                                    5 => { let idx = s.focused_block_index.unwrap_or(0); s.move_block(&p_tb, idx, -1); }
                                    6 => { let idx = s.focused_block_index.unwrap_or(0); s.move_block(&p_tb, idx, 1); }
                                    7 => s.toast = Some("Photo picker pending JNI".into()),
                                    8 => s.toast = Some("Mention @Today inserted".into()),
                                    9 => s.comments_sheet_open = true,
                                    10 => s.undo_page(&p_tb),
                                    11 => s.redo_page(&p_tb),
                                    _ => {}
                                });
                            })),
                            Some(Callback::new(move || app.with_mut(|s| { s.page_toolbar_open = false; s.block_menu_open = false; s.page_format_open = false; }))),
                        );
                    }
                });

                if app.with(|s| s.block_menu_open) {
                    bottom_sheet(Some("Basic blocks".into()), p, scale, Some(Callback::new(move || app.with_mut(|s| s.block_menu_open = false))), move || {
                        let p_bm = p_bm.clone();
                        let defs: [(BlockKind, &'static str, &'static [u8]); 12] = [
                            (BlockKind::Paragraph, "Text", icons::TYPE_ICON),
                            (BlockKind::Heading1, "Heading 1", icons::HEADING_1),
                            (BlockKind::Heading2, "Heading 2", icons::HEADING_2),
                            (BlockKind::Heading3, "Heading 3", icons::HEADING_3),
                            (BlockKind::BulletList, "Bulleted list", icons::LIST),
                            (BlockKind::NumberedList, "Numbered list", icons::LIST_ORDERED),
                            (BlockKind::Todo, "To-do list", icons::LIST_TODO),
                            (BlockKind::Toggle, "Toggle list", icons::LIST_TREE),
                            (BlockKind::Callout, "Callout", icons::INFO),
                            (BlockKind::Quote, "Quote", icons::TEXT_QUOTE),
                            (BlockKind::Code, "Code", icons::CODE_2),
                            (BlockKind::Divider, "Divider", icons::MINUS_CIRCLE),
                        ];
                        flow_row().modifier(Modifier::new().fill_max_width()).item_spacing(SPACE_8).line_spacing(SPACE_8).children(move || {
                            for (k, lbl, svg) in defs {
                                let p_ins = p_bm.clone();
                                block_tile(lbl.into(), svg, p, scale, Some(Callback::new(move || app.with_mut(|s| { s.insert_block(&p_ins, Block::new(k, "")); s.block_menu_open = false; }))));
                            }
                        });
                        spacer().modifier(Modifier::new().height(SPACE_16));
                    });
                }

                if app.with(|s| s.page_format_open) {
                    bottom_sheet(Some("Format".into()), p, scale, Some(Callback::new(move || app.with_mut(|s| s.page_format_open = false))), move || {
                        let p_f = p_fmt.clone();
                        row().modifier(Modifier::new().fill_max_width()).main_axis_alignment(MainAxisAlignment::SpaceBetween).children(move || {
                            for (lbl, mk) in [("B", MarkKind::Bold), ("I", MarkKind::Italic), ("U", MarkKind::Underline), ("S", MarkKind::Strikethrough), ("</>", MarkKind::Code)] {
                                let p_mk = p_f.clone();
                                compact_pill_button(lbl.into(), false, p, scale, Some(Callback::new(move || app.with_mut(|s| {
                                    let idx = s.focused_block_index.unwrap_or(0);
                                    if let Some(doc) = s.docs.get_mut(&p_mk) && let Some(blk) = doc.blocks.get_mut(idx) {
                                        let mut rb = RichBlock::new(blk.kind, blk.text.clone());
                                        let len = rb.char_len();
                                        rb.toggle_mark_in_range(0, len, mk);
                                        blk.text = rb.to_markdown_inline();
                                    }
                                    s.persist_page(&p_mk);
                                }))));
                            }
                        });
                        spacer().modifier(Modifier::new().height(SPACE_16));
                        txt("Color".into(), FS_SECTION, 500, p.text_muted, Some("Inter"), Some(true), scale);
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        color_grid(p, scale, None);
                        spacer().modifier(Modifier::new().height(SPACE_16));
                    });
                }

                page_sheets(app, p_sh, p, scale);
            });
        });
}
