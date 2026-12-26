use std::collections::BTreeMap;

use crate::{app_state::AppState, design::tokens::*, ui::*};
use meteon_core::{
    Route, markdown::serialize_blocks_markdown, portability::export_page_html,
    storage::atomic_write_bytes,
};
use tessera_components::{
    column::column,
    md3::lazy_list::lazy_column,
    md3::{
        button::{ButtonVariant, button},
        text::text,
        text_field::text_field,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn tags_screen(app: State<AppState>, palette: Palette) {
    let tags: Vec<(String, usize)> = app.with(|s| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for p in s.pages.iter().filter(|p| p.is_live()) {
            for t in &p.tags {
                *counts.entry(t.clone()).or_insert(0) += 1;
            }
        }
        counts.into_iter().collect()
    });
    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            text("Tags").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let tags = tags.clone();
            if tags.is_empty() {
                empty_state(
                    "No tags yet".to_string(),
                    "Add tags to pages to organize your workspace.".to_string(),
                    palette,
                );
            } else {
                let count = tags.len();
                card_container(palette).child(move || {
                    let tags = tags.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, (tag, n)) in tags.iter().cloned().enumerate() {
                                let t_nav = tag.clone();
                                grouped_row(format!("#{tag}"), palette)
                                    .subtitle(format!("{n} pages"))
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::TagView(t_nav.clone())))
                                    });
                            }
                        });
                });
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}

#[tessera]
pub fn tag_view_screen(app: State<AppState>, tag: String, palette: Palette) {
    let pages: Vec<(String, String)> = app.with(|s| {
        s.pages
            .iter()
            .filter(|p| p.is_live() && p.tags.iter().any(|t| t == &tag))
            .map(|p| (p.id.clone(), p.display_title().to_string()))
            .collect()
    });
    let hdr = format!("#{tag}");
    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            text(hdr.clone()).size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let pages = pages.clone();
            if pages.is_empty() {
                empty_state(
                    "No pages with this tag".to_string(),
                    "Assign this tag to any note to see it here.".to_string(),
                    palette,
                );
            } else {
                let count = pages.len();
                card_container(palette).child(move || {
                    let pages = pages.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, (id, title)) in pages.iter().cloned().enumerate() {
                                grouped_row(title, palette)
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                                    });
                            }
                        });
                });
            }
        });
}

#[tessera]
pub fn mindmap_screen(app: State<AppState>, palette: Palette) {
    let (nodes, draft) = app.with(|s| {
        let nodes: Vec<(String, String, usize, bool)> = s
            .mindmaps
            .first()
            .map(|mm| {
                mm.visible_nodes()
                    .into_iter()
                    .map(|n| {
                        let depth = ((n.x - 40.0).max(0.0) / 220.0) as usize;
                        (n.id.clone(), n.text.clone(), depth, n.collapsed)
                    })
                    .collect()
            })
            .unwrap_or_default();
        (nodes, s.mindmap_new_text.clone())
    });

    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    text("Mind map")
                        .size(TEXT_TITLE)
                        .color(palette.text)
                        .modifier(Modifier::new().weight(1.0));
                    action_pill("To Canvas".to_string(), false, palette).on_click(move || {
                        app.with_mut(|s| {
                            if let Some(mm) = s.mindmaps.first() {
                                s.canvas_doc = mm.to_canvas_doc();
                                s.persist_workspace();
                                s.toast = Some("Exported mind map to Canvas".into());
                                s.navigate(Route::Canvas("default".into()));
                            }
                        })
                    });
                });
        })
        .item(move || {
            let draft = draft.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().weight(1.0))
                        .initial_text(draft.clone())
                        .placeholder("New branch idea...")
                        .text_color(palette.text)
                        .on_change(move |val: String| {
                            app.with_mut(|s| s.mindmap_new_text = val.clone());
                            val
                        });
                    spacer().modifier(Modifier::new().width(SPACE_SM));
                    action_pill("Add branch".to_string(), true, palette).on_click(move || {
                        app.with_mut(|s| {
                            let txt = s.mindmap_new_text.trim().to_string();
                            if txt.is_empty() {
                                return;
                            }
                            if let Some(mm) = s.mindmaps.first_mut() {
                                let id = format!("mm-{}", uuid::Uuid::new_v4());
                                mm.add_child("root", id, txt, "#529CCA".into());
                            }
                            s.mindmap_new_text.clear();
                            s.persist_workspace();
                        });
                    });
                });
        })
        .item(move || {
            let nodes = nodes.clone();
            card_container(palette).child(move || {
                let nodes = nodes.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                    .children(move || {
                        for (id, label, depth, collapsed) in nodes.iter().cloned() {
                            let id_tog = id.clone();
                            let id_del = id.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_XS))
                                .children(move || {
                                    spacer()
                                        .modifier(Modifier::new().width(Dp(depth as f64 * 18.0)));
                                    text(format!("{}{label}", if collapsed { "▸ " } else { "▾ " }))
                                        .size(TEXT_UI)
                                        .color(palette.text)
                                        .modifier(Modifier::new().weight(1.0));
                                    action_pill(
                                        if collapsed { "Expand" } else { "Fold" }.to_string(),
                                        false,
                                        palette,
                                    )
                                    .on_click({
                                        let id_tog = id_tog.clone();
                                        move || {
                                            app.with_mut(|s| {
                                                if let Some(mm) = s.mindmaps.first_mut() {
                                                    mm.toggle_collapsed(&id_tog);
                                                }
                                                s.persist_workspace();
                                            });
                                        }
                                    });
                                    if id_del != "root" {
                                        let id_del = id_del.clone();
                                        spacer().modifier(Modifier::new().width(SPACE_XS));
                                        action_pill("Del".to_string(), false, palette).on_click(
                                            move || {
                                                app.with_mut(|s| {
                                                    if let Some(mm) = s.mindmaps.first_mut() {
                                                        mm.remove_subtree(&id_del);
                                                    }
                                                    s.persist_workspace();
                                                });
                                            },
                                        );
                                    }
                                });
                        }
                    });
            });
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}

#[tessera]
pub fn quick_capture_screen(app: State<AppState>, palette: Palette) {
    let (draft, to_journal) =
        app.with(|s| (s.quick_capture_text.clone(), s.quick_capture_to_journal));
    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Quick capture").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let draft_c = draft.clone();
            card_container(palette).child(move || {
                let draft = draft_c.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                    .children(move || {
                        text("Save a note or URL offline (no web fetching).")
                            .size(TEXT_SMALL)
                            .color(palette.text_muted);
                        spacer().modifier(Modifier::new().height(SPACE_SM));
                        text_field()
                            .outlined()
                            .modifier(Modifier::new().fill_max_width().height(Dp(120.0)))
                            .initial_text(draft.clone())
                            .placeholder("Write a quick thought or paste a link...")
                            .text_color(palette.text)
                            .on_change(move |val: String| {
                                app.with_mut(|s| s.quick_capture_text = val.clone());
                                val
                            });
                        spacer().modifier(Modifier::new().height(SPACE_MD));
                        row().children(move || {
                            action_pill("Today's journal".to_string(), to_journal, palette)
                                .on_click(move || {
                                    app.with_mut(|s| s.quick_capture_to_journal = true)
                                });
                            spacer().modifier(Modifier::new().width(SPACE_SM));
                            action_pill("New page".to_string(), !to_journal, palette).on_click(
                                move || app.with_mut(|s| s.quick_capture_to_journal = false),
                            );
                        });
                        spacer().modifier(Modifier::new().height(SPACE_MD));
                        button()
                            .variant(ButtonVariant::Filled)
                            .color(palette.accent)
                            .content_color(palette.bg)
                            .on_click(move || app.with_mut(|s| s.save_quick_capture()))
                            .child(move || {
                                text("Save offline").size(TEXT_UI).color(palette.bg);
                            });
                    });
            });
        });
}

#[tessera]
pub fn vault_manager_screen(app: State<AppState>, palette: Palette) {
    let (active, recents, discovered, draft) = app.with(|s| {
        (
            s.vault_dir.to_string_lossy().to_string(),
            s.registry.recent_vaults.clone(),
            s.discovered_vaults.clone(),
            s.vault_new_name.clone(),
        )
    });
    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            text("Local vaults").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let active_c = active.clone();
            card_container(palette).child(move || {
                let active_i = active_c.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                    .children(move || {
                        text("Active vault").size(TEXT_META).color(palette.accent);
                        text(active_i.clone()).size(TEXT_SMALL).color(palette.text);
                    });
            });
        })
        .item(move || {
            let draft = draft.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().weight(1.0))
                        .initial_text(draft.clone())
                        .placeholder("New vault name...")
                        .text_color(palette.text)
                        .on_change(move |val: String| {
                            app.with_mut(|s| s.vault_new_name = val.clone());
                            val
                        });
                    spacer().modifier(Modifier::new().width(SPACE_SM));
                    action_pill("Create".to_string(), true, palette).on_click(move || {
                        app.with_mut(|s| {
                            let name = s.vault_new_name.clone();
                            s.create_and_switch_vault(&name);
                        });
                    });
                });
        })
        .item(move || {
            let recents = recents.clone();
            if !recents.is_empty() {
                section_label("Recent vaults".to_string(), palette);
                card_container(palette).child(move || {
                    let recents = recents.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, path) in recents.iter().cloned().enumerate() {
                                let label = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "Vault".into());
                                let sub = path.to_string_lossy().to_string();
                                grouped_row(label, palette)
                                    .subtitle(sub)
                                    .show_divider(i + 1 < recents.len())
                                    .on_click(move || {
                                        app.with_mut(|s| s.switch_vault(path.clone()))
                                    });
                            }
                        });
                });
            }
        })
        .item(move || {
            let discovered = discovered.clone();
            if !discovered.is_empty() {
                section_label("Discovered for safe migration".to_string(), palette);
                card_container(palette).child(move || {
                    let discovered = discovered.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for dv in discovered.iter().cloned() {
                                let p = dv.path.clone();
                                grouped_row(dv.name, palette)
                                    .subtitle(format!(
                                        "{} md · {} canvas (source preserved)",
                                        dv.markdown_count, dv.canvas_count
                                    ))
                                    .on_click(move || {
                                        app.with_mut(|s| s.migrate_discovered_vault(p.clone()))
                                    });
                            }
                        });
                });
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}

#[tessera]
pub fn import_export_screen(app: State<AppState>, palette: Palette) {
    let page_count = app.with(|s| s.pages.len());
    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            text("Import & export").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            card_container(palette).child(move || {
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                    .children(move || {
                        text(format!("{page_count} pages ready for local export"))
                            .size(TEXT_SMALL)
                            .color(palette.text_muted);
                        spacer().modifier(Modifier::new().height(SPACE_MD));
                        action_pill("Export tasks (.ics)".to_string(), false, palette).on_click(
                            move || {
                                app.with_mut(|s| {
                                    let ics =
                                        meteon_core::import_export::export_tasks_ics(&s.tasks);
                                    let target =
                                        s.vault_dir.join(".meteon").join("tasks-export.ics");
                                    let _ = atomic_write_bytes(&target, ics.as_bytes());
                                    s.toast = Some("Exported personal tasks (.ics) locally".into());
                                });
                            },
                        );
                        spacer().modifier(Modifier::new().height(SPACE_SM));
                        action_pill("Export JSON backup".to_string(), true, palette)
                            .on_click(move || app.with_mut(|s| s.export_backup_to_disk()));
                        spacer().modifier(Modifier::new().height(SPACE_SM));
                        action_pill("Export pages as HTML".to_string(), false, palette).on_click(
                            move || {
                                app.with_mut(|s| {
                                    let out_dir = s.vault_dir.join(".meteon").join("html-export");
                                    let _ = std::fs::create_dir_all(&out_dir);
                                    let mut n = 0;
                                    for p in &s.pages {
                                        if let Some(doc) = s.docs.get(&p.id) {
                                            let md = serialize_blocks_markdown(doc);
                                            let html = export_page_html(p.display_title(), &md);
                                            let _ = atomic_write_bytes(
                                                &out_dir.join(format!("{}.html", p.id)),
                                                html.as_bytes(),
                                            );
                                            n += 1;
                                        }
                                    }
                                    s.toast = Some(format!("Exported {n} HTML files locally"));
                                });
                            },
                        );
                    });
            });
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}
