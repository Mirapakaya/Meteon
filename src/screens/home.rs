//! S06 Home (Recents, Favorites, Private tree, Tools), S07 New popover, S08 Workspace menu & sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    Route, SettingsTab,
    commands::{flatten_page_tree, recent_pages},
    editor::BlockDoc,
};
use tessera_components::md3::scrollable::ScrollBarBehavior;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment},
    column::column,
    md3::lazy_list::{lazy_column, lazy_row},
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Color, Dp, Modifier, State, tessera};

type PageRow = (String, String, Option<String>, Option<String>, bool);

fn sorted_live_pages(s: &AppState) -> Vec<PageRow> {
    recent_pages(&s.pages, 12)
        .into_iter()
        .map(|pg| {
            (
                pg.id.clone(),
                pg.display_title().to_string(),
                pg.icon.clone(),
                pg.parent_id.clone(),
                pg.favorite,
            )
        })
        .collect()
}

fn sorted_favorites(s: &AppState) -> Vec<(String, String, Option<String>)> {
    let mut favs: Vec<_> = s
        .pages
        .iter()
        .filter(|pg| pg.is_live() && pg.favorite)
        .collect();
    favs.sort_by_key(|pg| (pg.order, pg.display_title()));
    favs.into_iter()
        .map(|pg| {
            (
                pg.id.clone(),
                pg.display_title().to_string(),
                pg.icon.clone(),
            )
        })
        .collect()
}

#[tessera]
pub fn home_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .item_spacing(SPACE_4)
        .item(move || {
            let (rec_open, count) = app.with(|s| (s.home_recents_open, sorted_live_pages(s).len()));
            if count > 0 {
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        section_header("Recents".into(), p, scale)
                            .expanded(rec_open)
                            .on_toggle(move || {
                                app.with_mut(|s| s.home_recents_open = !s.home_recents_open)
                            });
                        if rec_open {
                            let _ = lazy_row()
                                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(EDGE, SPACE_4),
                                )
                                .item_spacing(SPACE_12)
                                .items(count.min(8), move |i| {
                                    if let Some((id, title, em, _, _)) =
                                        app.with(|s| sorted_live_pages(s).get(i).cloned())
                                    {
                                        let tone = if p.is_dark {
                                            Color::new(0.05, 0.05, 0.06, 1.0)
                                        } else {
                                            match i % 4 {
                                                0 => Color::new(0.86, 0.88, 0.90, 1.0),
                                                1 => Color::new(0.90, 0.87, 0.83, 1.0),
                                                2 => Color::new(0.84, 0.89, 0.86, 1.0),
                                                _ => Color::new(0.88, 0.85, 0.91, 1.0),
                                            }
                                        };
                                        recent_card(title, tone, p, scale)
                                            .emoji_optional(em)
                                            .on_click(move || {
                                                app.with_mut(|s| {
                                                    s.navigate(Route::Page(id.clone()))
                                                })
                                            });
                                    }
                                });
                            spacer().modifier(Modifier::new().height(SPACE_8));
                        }
                    });
            }
        })
        .item(move || {
            let (fav_open, favs) = app.with(|s| (s.home_favorites_open, sorted_favorites(s)));
            if !favs.is_empty() {
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        let favs = app.with(sorted_favorites);
                        let fav_len = favs.len();
                        section_header("Favorites".into(), p, scale)
                            .expanded(fav_open)
                            .on_toggle(move || {
                                app.with_mut(|s| s.home_favorites_open = !s.home_favorites_open)
                            });
                        if fav_open {
                            for (idx, (id, title, em)) in favs.into_iter().enumerate() {
                                let id_o = id.clone();
                                let id_u = id.clone();
                                let id_d = id.clone();
                                row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        let id_o = id_o.clone();
                                        let id_u = id_u.clone();
                                        let id_d = id_d.clone();
                                        let title = title.clone();
                                        let em = em.clone();
                                        row().modifier(Modifier::new().weight(1.0)).children(
                                            move || {
                                                let id_o = id_o.clone();
                                                tree_row(title.clone(), 0, false, false, p, scale)
                                                    .emoji_optional(em.clone())
                                                    .on_open(move || {
                                                        app.with_mut(|s| {
                                                            s.navigate(Route::Page(id_o.clone()))
                                                        })
                                                    });
                                            },
                                        );
                                        if fav_len > 1 && idx > 0 {
                                            ghost_icon(
                                                icons::ARROW_UP,
                                                p.text_muted,
                                                "Move up".into(),
                                            )
                                            .on_click(
                                                move || {
                                                    app.with_mut(|s| s.move_favorite_cmd(&id_u, -1))
                                                },
                                            );
                                        }
                                        if fav_len > 1 && idx + 1 < fav_len {
                                            ghost_icon(
                                                icons::ARROW_DOWN,
                                                p.text_muted,
                                                "Move down".into(),
                                            )
                                            .on_click(
                                                move || {
                                                    app.with_mut(|s| s.move_favorite_cmd(&id_d, 1))
                                                },
                                            );
                                        }
                                    });
                            }
                        }
                    });
            }
        })
        .item(move || {
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let (priv_open, flat_tree, all_dbs) = app.with(|s| {
                        (
                            s.home_private_open,
                            flatten_page_tree(&s.pages, &s.expanded_tree_ids, s.home_sort_manual),
                            s.databases
                                .iter()
                                .map(|d| (d.id.clone(), d.name.clone()))
                                .collect::<Vec<_>>(),
                        )
                    });
                    section_header("Private".into(), p, scale)
                        .expanded(priv_open)
                        .on_toggle(move || {
                            app.with_mut(|s| s.home_private_open = !s.home_private_open)
                        })
                        .on_more(move || {
                            app.with_mut(|s| s.home_sort_menu_open = !s.home_sort_menu_open)
                        });
                    if priv_open {
                        if flat_tree.is_empty() {
                            column()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(EDGE, SPACE_12),
                                )
                                .children(move || {
                                    txt("No pages yet".into(), FS_BODY, 500, p.text_muted, scale)
                                        .family("Inter")
                                        .single_line(true);
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    row().children(move || {
                                        compact_pill_button("New page".into(), false, p, scale)
                                            .on_click(move || {
                                                app.with_mut(|s| {
                                                    s.create_page(
                                                        "",
                                                        None,
                                                        BlockDoc::with_empty_paragraph(),
                                                    );
                                                });
                                            });
                                        spacer().modifier(Modifier::new().width(SPACE_8));
                                        compact_pill_button(
                                            "Add starter pages".into(),
                                            false,
                                            p,
                                            scale,
                                        )
                                        .on_click(
                                            move || {
                                                app.with_mut(|s| s.import_starter_workspace());
                                            },
                                        );
                                    });
                                });
                        } else {
                            for item in flat_tree {
                                let id_t = item.id.clone();
                                let id_o = item.id;
                                tree_row(
                                    item.title,
                                    item.depth,
                                    item.has_children,
                                    item.expanded,
                                    p,
                                    scale,
                                )
                                .emoji_optional(item.icon)
                                .on_toggle(move || app.with_mut(|s| s.toggle_tree_node(&id_t)))
                                .on_open(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(id_o.clone())))
                                });
                            }
                        }
                        for (db_id, db_title) in all_dbs {
                            list_row(db_title, false, false, false, p, scale)
                                .leading_svg(icons::DATABASE)
                                .on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Database(db_id.clone())))
                                });
                        }
                    }
                });
        })
        .item(move || {
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let tools_open = app.with(|s| s.home_tools_open);
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    section_header("Tools".into(), p, scale)
                        .expanded(tools_open)
                        .on_toggle(move || {
                            app.with_mut(|s| s.home_tools_open = !s.home_tools_open)
                        });
                    if tools_open {
                        let tools: [(&'static str, &'static [u8], Route); 13] = [
                            ("Tasks", icons::CHECK_SQUARE, Route::Tasks),
                            ("Calendar", icons::CALENDAR, Route::Calendar),
                            ("Journal", icons::BOOK_OPEN, Route::Journal),
                            ("Graph", icons::GIT_BRANCH, Route::Graph(None)),
                            (
                                "Canvas",
                                icons::LAYOUT_GRID,
                                Route::Canvas("default".into()),
                            ),
                            (
                                "Mind map",
                                icons::NETWORK,
                                Route::MindMap("mm-default".into()),
                            ),
                            ("Flashcards", icons::LAYERS, Route::Flashcards),
                            ("Tags", icons::TAGS, Route::Tags),
                            ("Files", icons::FOLDER_OPEN, Route::Files),
                            (
                                "PDF notes",
                                icons::HIGHLIGHTER,
                                Route::PdfNotes(String::new()),
                            ),
                            ("Templates", icons::FILE_TEXT, Route::Templates),
                            ("Quick capture", icons::ZAP, Route::QuickCapture),
                            ("Import & export", icons::DOWNLOAD, Route::ImportExport),
                        ];
                        for (lbl, svg, rt) in tools {
                            list_row(lbl.into(), false, false, false, p, scale)
                                .leading_svg(svg)
                                .on_click(move || app.with_mut(|s| s.navigate(rt.clone())));
                        }
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });
        });
}

#[tessera]
pub fn home_overlays(app: State<AppState>, p: Palette, scale: f32) {
    if app.with(|s| s.new_menu_open) {
        popover_card(Alignment::BottomEnd, Dp(0.0), Dp(76.0), Dp(190.0), p)
            .on_dismiss(move || app.with_mut(|s| s.new_menu_open = false))
            .children(move || {
                list_row("Page".into(), false, false, true, p, scale)
                    .leading_svg(icons::FILE_TEXT)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.new_menu_open = false;
                            s.create_page("", None, BlockDoc::with_empty_paragraph());
                        });
                    });
                list_row("Database".into(), false, false, true, p, scale)
                    .leading_svg(icons::DATABASE)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.new_menu_open = false;
                            s.db_new_db_name.clear();
                            s.db_create_sheet_open = true;
                        });
                    });
                list_row("Chat".into(), false, false, false, p, scale)
                    .leading_svg(icons::MESSAGE_CIRCLE)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.new_menu_open = false;
                            s.start_new_chat();
                        });
                    });
            });
    }

    if app.with(|s| s.workspace_menu_open) {
        popover_card(Alignment::TopStart, Dp(56.0), Dp(0.0), Dp(230.0), p)
            .on_dismiss(move || app.with_mut(|s| s.workspace_menu_open = false))
            .children(move || {
                list_row("Switch workspace".into(), false, false, true, p, scale)
                    .leading_svg(icons::ARROW_LEFT_RIGHT)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.workspaces_sheet_open = true;
                        });
                    });
                list_row("Settings".into(), false, false, false, p, scale)
                    .leading_svg(icons::SETTINGS)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.navigate(Route::Settings(SettingsTab::Index));
                        });
                    });
                list_row("Trash".into(), false, false, false, p, scale)
                    .leading_svg(icons::TRASH_2)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.navigate(Route::Trash);
                        });
                    });
                list_row("Help".into(), false, false, false, p, scale)
                    .leading_svg(icons::HELP_CIRCLE)
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.help_sheet_open = true;
                        });
                    });
            });
    }

    if app.with(|s| s.db_create_sheet_open) {
        bottom_sheet(p, scale)
            .title("New database".into())
            .on_dismiss(move || app.with_mut(|s| s.db_create_sheet_open = false))
            .children(move || {
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        let draft = app.with(|s| s.db_new_db_name.clone());
                        bare_input(
                            draft,
                            "Database name…".into(),
                            false,
                            FS_BODY,
                            500,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .sync_key("home-new-db".into())
                        .single_line(true)
                        .auto_focus(true)
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.db_new_db_name = v.clone());
                            v
                        });
                        hline(p.divider);
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button("Create database".into(), true, p, scale).on_click(
                            move || {
                                app.with_mut(|s| {
                                    let name = s.db_new_db_name.trim().to_string();
                                    let id = s.create_database(if name.is_empty() {
                                        "Database"
                                    } else {
                                        &name
                                    });
                                    s.db_create_sheet_open = false;
                                    s.db_new_db_name.clear();
                                    s.navigate(Route::Database(id));
                                });
                            },
                        );
                        spacer().modifier(Modifier::new().height(SPACE_12));
                    });
            });
    }

    if app.with(|s| s.home_sort_menu_open) {
        popover_card(Alignment::TopEnd, Dp(230.0), Dp(0.0), Dp(210.0), p)
            .on_dismiss(move || app.with_mut(|s| s.home_sort_menu_open = false))
            .children(move || {
                let sm = app.with(|s| s.home_sort_manual);
                list_row("Sort: Manual".into(), false, false, true, p, scale)
                    .leading_svg(if sm {
                        icons::CHECK
                    } else {
                        icons::ARROW_UP_DOWN
                    })
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.home_sort_manual = true;
                            s.home_sort_menu_open = false;
                        });
                    });
                list_row("Sort: Last edited".into(), false, false, false, p, scale)
                    .leading_svg(if !sm { icons::CHECK } else { icons::CLOCK })
                    .on_click(move || {
                        app.with_mut(|s| {
                            s.home_sort_manual = false;
                            s.home_sort_menu_open = false;
                        });
                    });
            });
    }

    if app.with(|s| s.workspaces_sheet_open) {
        bottom_sheet(p, scale)
            .title("Workspaces".into())
            .on_dismiss(move || app.with_mut(|s| s.workspaces_sheet_open = false))
            .children(move || {
                grouped_list(p).children(move || {
                    let (active_dir, active_name, vaults) = app.with(|s| {
                        (
                            s.vault_dir.clone(),
                            s.prefs.profile.workspace_name.clone(),
                            s.registry.recent_vaults.clone(),
                        )
                    });
                    for vpath in vaults {
                        let is_act = vpath == active_dir;
                        let lbl = if is_act {
                            active_name.clone()
                        } else {
                            vpath
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Vault".into())
                        };
                        let vp = vpath.clone();
                        list_row(lbl, false, false, true, p, scale)
                            .subtitle(if is_act {
                                "Active local vault".into()
                            } else {
                                "Local vault".into()
                            })
                            .leading_svg(if is_act { icons::CHECK } else { icons::FOLDER })
                            .on_click(move || {
                                if !is_act {
                                    app.with_mut(|s| s.switch_vault(vp.clone()));
                                }
                            });
                    }
                    list_row("Manage workspaces".into(), true, false, false, p, scale)
                        .leading_svg(icons::PLUS)
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.workspaces_sheet_open = false;
                                s.navigate(Route::VaultManager);
                            });
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }

    if app.with(|s| s.help_sheet_open) {
        bottom_sheet(p, scale)
            .title("Help & shortcuts".into())
            .on_dismiss(move || app.with_mut(|s| s.help_sheet_open = false))
            .children(move || {
                grouped_list(p).children(move || {
                    list_row("Block shortcuts".into(), false, false, true, p, scale)
                        .subtitle("# .. ####, -, 1., [], [x], >, ---, ```".into())
                        .leading_svg(icons::TYPE_ICON);
                    list_row("Inline triggers".into(), false, false, true, p, scale)
                        .subtitle("/ commands · @ date · [[ page link".into())
                        .leading_svg(icons::AT_SIGN);
                    list_row("Search syntax".into(), false, false, true, p, scale)
                        .subtitle("#tag filter · -word exclude".into())
                        .leading_svg(icons::SEARCH);
                    list_row("Privacy".into(), false, false, false, p, scale)
                        .subtitle("Local Markdown only · locked content never indexed".into())
                        .leading_svg(icons::SHIELD);
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }
}
