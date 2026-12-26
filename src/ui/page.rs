use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, back_button, card_container, section_label},
};
use meteon_core::{
    LocalComment,
    editor::{Block, BlockKind, filter_slash_commands},
    rich_text::{MarkKind, RichBlock},
};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::{
        button::{ButtonVariant, button},
        checkbox::checkbox,
        divider::horizontal_divider,
        icon_button::icon_button,
        lazy_list::lazy_column,
        material_icons::outlined,
        surface::{SurfaceStyle, surface},
        text::text,
        text_field::text_field,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn page_screen(app: State<AppState>, page_id: String, palette: Palette) {
    let pid_hdr = page_id.clone();
    let pid_body = page_id.clone();
    let pid_sheet = page_id.clone();
    let pid_item = page_id.clone();
    let pid_cmt = page_id.clone();
    let pid_ins = page_id.clone();

    let (title, locked, tags, blocks, comments, slash_open, slash_q, status, comment_draft) = app
        .with(|s| {
            let meta = s.pages.iter().find(|p| p.id == page_id);
            let blocks = s
                .docs
                .get(&page_id)
                .map(|d| d.blocks.clone())
                .unwrap_or_default();
            (
                meta.map(|m| m.title.clone())
                    .unwrap_or_else(|| "Untitled".into()),
                meta.is_some_and(|m| m.locked),
                meta.map(|m| m.tags.clone()).unwrap_or_default(),
                blocks,
                meta.map(|m| m.comments.clone()).unwrap_or_default(),
                s.slash_sheet_open,
                s.slash_query.clone(),
                s.status_message.clone(),
                s.new_page_comment.clone(),
            )
        });

    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let pid_hdr = pid_hdr.clone();
            let pid_fmt = pid_body.clone();
            let pid_body = pid_body.clone();
            let pid_sheet = pid_sheet.clone();
            let pid_item = pid_item.clone();
            let pid_cmt = pid_cmt.clone();
            let pid_ins = pid_ins.clone();
            let title = title.clone();
            let tags = tags.clone();
            let blocks = blocks.clone();
            let comments = comments.clone();
            let slash_q = slash_q.clone();
            let status = status.clone();
            let comment_draft = comment_draft.clone();

            let _ = lazy_column()
                .modifier(Modifier::new().fill_max_size())
                .content_padding(SPACE_LG)
                .item_spacing(SPACE_SM)
                .item(move || {
                    let p_undo = pid_hdr.clone();
                    let p_redo = pid_hdr.clone();
                    let p_fav = pid_hdr.clone();
                    let p_lock = pid_hdr.clone();
                    let status = status.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_undo = p_undo.clone();
                            let p_redo = p_redo.clone();
                            let p_fav = p_fav.clone();
                            let p_lock = p_lock.clone();
                            back_button().on_click(move || {
                                app.with_mut(|s| {
                                    s.go_back();
                                })
                            });
                            text(status.clone())
                                .size(TEXT_META)
                                .color(palette.text_muted);
                            spacer().modifier(Modifier::new().weight(1.0));
                            icon_button()
                                .icon(outlined::UNDO_SVG)
                                .accessibility_label("Undo")
                                .on_click(move || app.with_mut(|s| s.undo_page(&p_undo)));
                            icon_button()
                                .icon(outlined::REDO_SVG)
                                .accessibility_label("Redo")
                                .on_click(move || app.with_mut(|s| s.redo_page(&p_redo)));
                            icon_button()
                                .icon(outlined::STAR_SVG)
                                .accessibility_label("Favorite")
                                .on_click(move || {
                                    app.with_mut(|s| {
                                        if let Some(m) = s.pages.iter_mut().find(|p| p.id == p_fav)
                                        {
                                            m.favorite = !m.favorite;
                                        }
                                    });
                                });
                            icon_button()
                                .icon(outlined::LOCK_SVG)
                                .accessibility_label("Lock")
                                .on_click(move || {
                                    app.with_mut(|s| {
                                        if let Some(m) = s.pages.iter_mut().find(|p| p.id == p_lock)
                                        {
                                            m.locked = !m.locked;
                                        }
                                    });
                                });
                        });
                })
                .item(move || {
                    let p_fmt = pid_fmt.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (lbl, mk) in [
                                ("B", MarkKind::Bold),
                                ("I", MarkKind::Italic),
                                ("U", MarkKind::Underline),
                                ("S", MarkKind::Strikethrough),
                                ("</>", MarkKind::Code),
                            ] {
                                let p_mk = p_fmt.clone();
                                action_pill(lbl.to_string(), false, palette).on_click(move || {
                                    app.with_mut(|s| {
                                        let idx = s.focused_block_index.unwrap_or(0);
                                        if let Some(doc) = s.docs.get_mut(&p_mk)
                                            && let Some(blk) = doc.blocks.get_mut(idx)
                                        {
                                            let mut rb = RichBlock::new(blk.kind, blk.text.clone());
                                            let len = rb.char_len();
                                            rb.toggle_mark_in_range(0, len, mk);
                                            blk.text = rb.to_markdown_inline();
                                        }
                                        s.persist_page(&p_mk);
                                    });
                                });
                                spacer().modifier(Modifier::new().width(SPACE_XS));
                            }
                            let p_snap = p_fmt.clone();
                            action_pill("Snapshot".to_string(), false, palette).on_click(
                                move || {
                                    app.with_mut(|s| s.save_page_snapshot(&p_snap));
                                },
                            );
                        });
                })
                .item(move || {
                    let p_title = pid_body.clone();
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().fill_max_width())
                        .initial_text(title.clone())
                        .placeholder("Untitled")
                        .read_only(locked)
                        .text_color(palette.text)
                        .background_color(palette.bg)
                        .border_color(palette.bg)
                        .font_size(TEXT_TITLE)
                        .on_change(move |val: String| {
                            app.with_mut(|s| {
                                if let Some(m) = s.pages.iter_mut().find(|p| p.id == p_title) {
                                    m.title = val.clone();
                                }
                                s.persist_page(&p_title);
                            });
                            val
                        });
                })
                .item(move || {
                    if !tags.is_empty() {
                        let tags = tags.clone();
                        row()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                for t in &tags {
                                    text(format!("#{t}"))
                                        .size(TEXT_META)
                                        .color(palette.accent)
                                        .modifier(
                                            Modifier::new().padding_symmetric(Dp(4.0), Dp(0.0)),
                                        );
                                }
                            });
                    }
                })
                .item(move || {
                    let p_dup = pid_sheet.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let p_dup = p_dup.clone();
                            action_pill("+ Insert block".to_string(), slash_open, palette)
                                .on_click(move || {
                                    app.with_mut(|s| s.slash_sheet_open = !s.slash_sheet_open)
                                });
                            spacer().modifier(Modifier::new().width(SPACE_SM));
                            action_pill("Duplicate page".to_string(), false, palette).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        if let (Some(m), Some(d)) = (
                                            s.pages.iter().find(|p| p.id == p_dup).cloned(),
                                            s.docs.get(&p_dup).cloned(),
                                        ) {
                                            s.create_page(
                                                &format!("{} (Copy)", m.title),
                                                m.icon.as_deref(),
                                                d,
                                            );
                                        }
                                    });
                                },
                            );
                        });
                })
                .items(blocks.len(), {
                    let blocks = blocks.clone();
                    move |idx| {
                        if let Some(block) = blocks.get(idx).cloned() {
                            block_row(block, idx, locked, palette, pid_item.clone(), app);
                        }
                    }
                })
                .item(move || {
                    horizontal_divider()
                        .modifier(Modifier::new().fill_max_width())
                        .thickness(Dp(1.0))
                        .color(palette.border);
                })
                .item(move || {
                    let p_add = pid_cmt.clone();
                    let comments = comments.clone();
                    let comment_draft = comment_draft.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let p_add = p_add.clone();
                            let comment_draft = comment_draft.clone();
                            section_label(format!("Local comments ({})", comments.len()), palette);
                            for c in &comments {
                                let author = c.author.clone();
                                let body = c.body.clone();
                                card_container(palette).child(move || {
                                    let author = author.clone();
                                    let body = body.clone();
                                    column()
                                        .modifier(
                                            Modifier::new().fill_max_width().padding_all(SPACE_MD),
                                        )
                                        .children(move || {
                                            text(author.clone())
                                                .size(TEXT_META)
                                                .color(palette.text_muted);
                                            text(body.clone()).size(TEXT_SMALL).color(palette.text);
                                        });
                                });
                            }
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    let p_add = p_add.clone();
                                    text_field()
                                        .outlined()
                                        .modifier(Modifier::new().weight(1.0))
                                        .initial_text(comment_draft.clone())
                                        .placeholder("Add a local comment...")
                                        .text_color(palette.text)
                                        .on_change(move |val: String| {
                                            app.with_mut(|s| s.new_page_comment = val.clone());
                                            val
                                        });
                                    spacer().modifier(Modifier::new().width(SPACE_SM));
                                    button()
                                        .variant(ButtonVariant::Filled)
                                        .color(palette.accent)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                let body = s.new_page_comment.trim().to_string();
                                                if !body.is_empty() {
                                                    let author =
                                                        s.prefs.profile.display_name.clone();
                                                    if let Some(m) =
                                                        s.pages.iter_mut().find(|p| p.id == p_add)
                                                    {
                                                        m.comments.push(LocalComment {
                                                            id: uuid::Uuid::new_v4().to_string(),
                                                            author: if author.is_empty() {
                                                                "Local Note".into()
                                                            } else {
                                                                author
                                                            },
                                                            body,
                                                            quote: None,
                                                            created_at: 1_766_700_000,
                                                            resolved: false,
                                                        });
                                                    }
                                                    s.new_page_comment.clear();
                                                }
                                            });
                                        })
                                        .child(|| {
                                            text("Add").size(TEXT_SMALL);
                                        });
                                });
                        });
                })
                .item(move || {
                    spacer().modifier(Modifier::new().height(Dp(84.0)));
                });

            if slash_open {
                let items = filter_slash_commands(&slash_q);
                surface()
                    .modifier(Modifier::new().fill_max_size())
                    .style(SurfaceStyle::Filled {
                        color: tessera_ui::Color::from_rgba_u8(0, 0, 0, 140),
                    })
                    .on_click(move || app.with_mut(|s| s.slash_sheet_open = false))
                    .child(move || {
                        let items = items.clone();
                        let slash_q = slash_q.clone();
                        let pid_ins = pid_ins.clone();
                        surface()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .style(SurfaceStyle::Filled {
                                color: palette.elevated,
                            })
                            .shape(Shape::rounded_rectangle(RADIUS_SHEET))
                            .child(move || {
                                let items = items.clone();
                                let slash_q = slash_q.clone();
                                let pid_ins = pid_ins.clone();
                                column()
                                    .modifier(Modifier::new().fill_max_width())
                                    .children(move || {
                                        row()
                                            .modifier(Modifier::new().fill_max_width())
                                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                            .children(move || {
                                                text("Insert block (/)")
                                                    .size(TEXT_HEADING)
                                                    .color(palette.text);
                                                icon_button()
                                                    .icon(outlined::CLOSE_SVG)
                                                    .accessibility_label("Close")
                                                    .on_click(move || {
                                                        app.with_mut(|s| s.slash_sheet_open = false)
                                                    });
                                            });
                                        text_field()
                                            .outlined()
                                            .modifier(Modifier::new().fill_max_width())
                                            .initial_text(slash_q.clone())
                                            .placeholder("Filter blocks...")
                                            .text_color(palette.text)
                                            .on_change(move |val: String| {
                                                app.with_mut(|s| s.slash_query = val.clone());
                                                val
                                            });
                                        for item in items.iter().take(10) {
                                            let p_go = pid_ins.clone();
                                            let kind = item.kind;
                                            let lbl =
                                                format!("{} — {}", item.title, item.description);
                                            button()
                                                .variant(ButtonVariant::Text)
                                                .modifier(Modifier::new().fill_max_width())
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.push_editor_history(&p_go);
                                                        if let Some(d) = s.docs.get_mut(&p_go) {
                                                            d.insert_after(
                                                                s.focused_block_index,
                                                                Block::new(kind, ""),
                                                            );
                                                        }
                                                        s.slash_sheet_open = false;
                                                        s.slash_query.clear();
                                                        s.persist_page(&p_go);
                                                    });
                                                })
                                                .child(move || {
                                                    text(lbl.clone())
                                                        .size(TEXT_SMALL)
                                                        .color(palette.text);
                                                });
                                        }
                                    });
                            });
                    });
            }
        });
}

#[tessera]
fn block_row(
    block: Block,
    idx: usize,
    locked: bool,
    palette: Palette,
    page_id: String,
    app: State<AppState>,
) {
    if block.kind == BlockKind::Divider {
        horizontal_divider()
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(Dp(0.0), SPACE_SM),
            )
            .thickness(Dp(1.0))
            .color(palette.border);
        return;
    }
    let font_size = match block.kind {
        BlockKind::Heading1 => Dp(24.0),
        BlockKind::Heading2 => Dp(20.0),
        BlockKind::Heading3 => Dp(17.0),
        _ => TEXT_BODY,
    };
    let indent_dp = Dp((block.indent as f64) * 16.0);
    let pid_chk = page_id.clone();
    let pid_edit = page_id.clone();
    let pid_up = page_id.clone();
    let pid_del = page_id;

    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(indent_dp, Dp(2.0)),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let pid_chk = pid_chk.clone();
            let pid_edit = pid_edit.clone();
            let pid_up = pid_up.clone();
            let pid_del = pid_del.clone();
            let btext = block.text.clone();
            match block.kind {
                BlockKind::Todo => {
                    checkbox(block.checked)
                        .disabled(locked)
                        .on_toggle(move |val: bool| {
                            app.with_mut(|s| {
                                s.push_editor_history(&pid_chk);
                                if let Some(b) =
                                    s.docs.get_mut(&pid_chk).and_then(|d| d.blocks.get_mut(idx))
                                {
                                    b.checked = val;
                                }
                                s.persist_page(&pid_chk);
                            });
                        });
                }
                BlockKind::BulletList => {
                    text("• ").size(TEXT_BODY).color(palette.text_muted);
                }
                BlockKind::NumberedList => {
                    text(format!("{}. ", idx + 1))
                        .size(TEXT_SMALL)
                        .color(palette.text_muted);
                }
                BlockKind::Quote | BlockKind::Callout => {
                    text("│ ").size(TEXT_BODY).color(palette.accent);
                }
                _ => {}
            }
            text_field()
                .outlined()
                .modifier(Modifier::new().weight(1.0))
                .initial_text(btext)
                .placeholder(block.kind.label())
                .read_only(locked)
                .font_size(font_size)
                .text_color(palette.text)
                .background_color(
                    if matches!(block.kind, BlockKind::Code | BlockKind::Callout) {
                        palette.surface
                    } else {
                        palette.bg
                    },
                )
                .border_color(
                    if matches!(block.kind, BlockKind::Code | BlockKind::Callout) {
                        palette.border
                    } else {
                        palette.bg
                    },
                )
                .on_change(move |val: String| {
                    app.with_mut(|s| {
                        if let Some(b) = s
                            .docs
                            .get_mut(&pid_edit)
                            .and_then(|d| d.blocks.get_mut(idx))
                        {
                            b.text = val.clone();
                        }
                        s.focused_block_index = Some(idx);
                        s.persist_page(&pid_edit);
                    });
                    val
                });
            if !locked {
                icon_button()
                    .icon(outlined::EDIT_SVG)
                    .accessibility_label("Move up")
                    .on_click(move || {
                        app.with_mut(|s| {
                            if idx > 0 {
                                s.push_editor_history(&pid_up);
                                if let Some(d) = s.docs.get_mut(&pid_up) {
                                    d.move_block(idx, idx - 1);
                                }
                                s.persist_page(&pid_up);
                            }
                        });
                    });
                icon_button()
                    .icon(outlined::DELETE_OUTLINE_SVG)
                    .accessibility_label("Delete block")
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.push_editor_history(&pid_del);
                            if let Some(d) = s.docs.get_mut(&pid_del) {
                                d.remove(idx);
                            }
                            s.persist_page(&pid_del);
                        });
                    });
            }
        });
}
