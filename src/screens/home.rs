//! S06 Home (Recents, Favorites, Private tree, Tools), S07 New popover, S08 Workspace menu & sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{Route, SettingsTab, editor::BlockDoc};
use tessera_components::{
    alignment::Alignment,
    column::column,
    md3::lazy_list::{lazy_column, lazy_row},
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Callback, Color, Dp, Modifier, State, tessera};

type PageRow = (String, String, Option<String>, Option<String>, bool);

fn sorted_live_pages(s: &AppState) -> Vec<PageRow> {
    let mut live: Vec<_> = s
        .pages
        .iter()
        .filter(|pg| pg.is_live())
        .map(|pg| {
            (
                pg.id.clone(),
                pg.display_title().to_string(),
                pg.icon.clone(),
                pg.parent_id.clone(),
                pg.favorite,
                pg.order,
                pg.updated_at,
            )
        })
        .collect();
    if s.home_sort_manual {
        live.sort_by_key(|x| x.5);
    } else {
        live.sort_by_key(|x| std::cmp::Reverse(x.6));
    }
    live.into_iter()
        .map(|(a, b, c, d, e, _, _)| (a, b, c, d, e))
        .collect()
}

#[tessera]
pub fn home_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .item_spacing(SPACE_4)
        .item(move || {
            let (rec_open, count) = app.with(|s| (s.home_recents_open, sorted_live_pages(s).len()));
            if count > 0 {
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        section_header(
                            "Recents".into(),
                            Some(rec_open),
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.home_recents_open = !s.home_recents_open)
                            })),
                            None,
                        );
                        if rec_open {
                            let _ = lazy_row()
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
                                        recent_card(
                                            title,
                                            em,
                                            tone,
                                            p,
                                            scale,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| {
                                                    s.navigate(Route::Page(id.clone()))
                                                })
                                            })),
                                        );
                                    }
                                });
                            spacer().modifier(Modifier::new().height(SPACE_8));
                        }
                    });
            }
        })
        .item(move || {
            let (fav_open, favs) = app.with(|s| {
                let f: Vec<_> = sorted_live_pages(s).into_iter().filter(|x| x.4).collect();
                (s.home_favorites_open, f)
            });
            if !favs.is_empty() {
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        let favs = app.with(|s| {
                            sorted_live_pages(s)
                                .into_iter()
                                .filter(|x| x.4)
                                .collect::<Vec<_>>()
                        });
                        section_header(
                            "Favorites".into(),
                            Some(fav_open),
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.home_favorites_open = !s.home_favorites_open)
                            })),
                            None,
                        );
                        if fav_open {
                            for (id, title, em, _, _) in favs {
                                tree_row(
                                    title,
                                    em,
                                    0,
                                    false,
                                    false,
                                    p,
                                    scale,
                                    None,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                                    })),
                                );
                            }
                        }
                    });
            }
        })
        .item(move || {
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let (priv_open, tree_pages, expanded_ids, first_db) = app.with(|s| {
                        (
                            s.home_private_open,
                            sorted_live_pages(s),
                            s.expanded_tree_ids.clone(),
                            s.databases.first().map(|d| (d.id.clone(), d.name.clone())),
                        )
                    });
                    section_header(
                        "Private".into(),
                        Some(priv_open),
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| s.home_private_open = !s.home_private_open)
                        })),
                        Some(Callback::new(move || {
                            app.with_mut(|s| s.home_sort_menu_open = !s.home_sort_menu_open)
                        })),
                    );
                    if priv_open {
                        if tree_pages.is_empty() {
                            column()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(EDGE, SPACE_12),
                                )
                                .children(move || {
                                    txt(
                                        "No pages yet".into(),
                                        FS_BODY,
                                        500,
                                        p.text_muted,
                                        Some("Inter"),
                                        Some(true),
                                        scale,
                                    );
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    row().children(move || {
                                        compact_pill_button(
                                            "New page".into(),
                                            false,
                                            p,
                                            scale,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| {
                                                    s.create_page(
                                                        "Untitled",
                                                        None,
                                                        BlockDoc::with_empty_paragraph(),
                                                    );
                                                });
                                            })),
                                        );
                                        spacer().modifier(Modifier::new().width(SPACE_8));
                                        compact_pill_button(
                                            "Add starter pages".into(),
                                            false,
                                            p,
                                            scale,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| s.import_starter_workspace());
                                            })),
                                        );
                                    });
                                });
                        } else {
                            let roots: Vec<_> = tree_pages
                                .iter()
                                .filter(|x| x.3.is_none())
                                .cloned()
                                .collect();
                            for (id, title, em, _, _) in roots {
                                let children: Vec<_> = tree_pages
                                    .iter()
                                    .filter(|x| x.3.as_deref() == Some(id.as_str()))
                                    .cloned()
                                    .collect();
                                let has_ch = !children.is_empty();
                                let is_exp = expanded_ids.contains(&id);
                                let id_t = id.clone();
                                let id_o = id.clone();
                                tree_row(
                                    title,
                                    em,
                                    0,
                                    has_ch,
                                    is_exp,
                                    p,
                                    scale,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| s.toggle_tree_node(&id_t))
                                    })),
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id_o.clone())))
                                    })),
                                );
                                if is_exp {
                                    for (cid, ctitle, cem, _, _) in children {
                                        tree_row(
                                            ctitle,
                                            cem,
                                            1,
                                            false,
                                            false,
                                            p,
                                            scale,
                                            None,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| {
                                                    s.navigate(Route::Page(cid.clone()))
                                                })
                                            })),
                                        );
                                    }
                                }
                            }
                        }
                        if let Some((db_id, db_title)) = first_db {
                            list_row(
                                db_title,
                                None,
                                Some(icons::DATABASE),
                                None,
                                None,
                                false,
                                false,
                                false,
                                p,
                                scale,
                                Some(Callback::new(move || {
                                    app.with_mut(|s| s.navigate(Route::Database(db_id.clone())))
                                })),
                            );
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
                    section_header(
                        "Tools".into(),
                        Some(tools_open),
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| s.home_tools_open = !s.home_tools_open)
                        })),
                        None,
                    );
                    if tools_open {
                        let tools: [(&'static str, &'static [u8], Route); 12] = [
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
                            ("Templates", icons::FILE_TEXT, Route::Templates),
                            ("Quick capture", icons::ZAP, Route::QuickCapture),
                            ("Import & export", icons::DOWNLOAD, Route::ImportExport),
                        ];
                        for (lbl, svg, rt) in tools {
                            list_row(
                                lbl.into(),
                                None,
                                Some(svg),
                                None,
                                None,
                                false,
                                false,
                                false,
                                p,
                                scale,
                                Some(Callback::new(move || {
                                    app.with_mut(|s| s.navigate(rt.clone()))
                                })),
                            );
                        }
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });
        });
}

#[tessera]
pub fn home_overlays(app: State<AppState>, p: Palette, scale: f32) {
    if app.with(|s| s.new_menu_open) {
        popover_card(
            Alignment::BottomEnd,
            Dp(0.0),
            Dp(76.0),
            Dp(190.0),
            p,
            Some(Callback::new(move || {
                app.with_mut(|s| s.new_menu_open = false)
            })),
            move || {
                list_row(
                    "Page".into(),
                    None,
                    Some(icons::FILE_TEXT),
                    None,
                    None,
                    false,
                    false,
                    true,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.new_menu_open = false;
                            s.create_page("Untitled", None, BlockDoc::with_empty_paragraph());
                        });
                    })),
                );
                list_row(
                    "Chat".into(),
                    None,
                    Some(icons::MESSAGE_CIRCLE),
                    None,
                    None,
                    false,
                    false,
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.new_menu_open = false;
                            s.start_new_chat();
                        });
                    })),
                );
            },
        );
    }

    if app.with(|s| s.workspace_menu_open) {
        popover_card(
            Alignment::TopStart,
            Dp(56.0),
            Dp(0.0),
            Dp(230.0),
            p,
            Some(Callback::new(move || {
                app.with_mut(|s| s.workspace_menu_open = false)
            })),
            move || {
                list_row(
                    "Switch workspace".into(),
                    None,
                    Some(icons::ARROW_LEFT_RIGHT),
                    None,
                    None,
                    false,
                    false,
                    true,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.workspaces_sheet_open = true;
                        });
                    })),
                );
                list_row(
                    "Settings".into(),
                    None,
                    Some(icons::SETTINGS),
                    None,
                    None,
                    false,
                    false,
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.navigate(Route::Settings(SettingsTab::Index));
                        });
                    })),
                );
                list_row(
                    "Trash".into(),
                    None,
                    Some(icons::TRASH_2),
                    None,
                    None,
                    false,
                    false,
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.navigate(Route::Trash);
                        });
                    })),
                );
                list_row(
                    "Help".into(),
                    None,
                    Some(icons::HELP_CIRCLE),
                    None,
                    None,
                    false,
                    false,
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.workspace_menu_open = false;
                            s.help_sheet_open = true;
                        });
                    })),
                );
            },
        );
    }

    if app.with(|s| s.home_sort_menu_open) {
        popover_card(
            Alignment::TopEnd,
            Dp(230.0),
            Dp(0.0),
            Dp(210.0),
            p,
            Some(Callback::new(move || {
                app.with_mut(|s| s.home_sort_menu_open = false)
            })),
            move || {
                let sm = app.with(|s| s.home_sort_manual);
                list_row(
                    "Sort: Manual".into(),
                    None,
                    Some(if sm {
                        icons::CHECK
                    } else {
                        icons::ARROW_UP_DOWN
                    }),
                    None,
                    None,
                    false,
                    false,
                    true,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.home_sort_manual = true;
                            s.home_sort_menu_open = false;
                        });
                    })),
                );
                list_row(
                    "Sort: Last edited".into(),
                    None,
                    Some(if !sm { icons::CHECK } else { icons::CLOCK }),
                    None,
                    None,
                    false,
                    false,
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            s.home_sort_manual = false;
                            s.home_sort_menu_open = false;
                        });
                    })),
                );
            },
        );
    }

    if app.with(|s| s.workspaces_sheet_open) {
        bottom_sheet(
            Some("Workspaces".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.workspaces_sheet_open = false)
            })),
            move || {
                grouped_list(p, move || {
                    let ws = app.with(|s| s.prefs.profile.workspace_name.clone());
                    list_row(
                        ws,
                        Some("Local vault".into()),
                        Some(icons::CHECK),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        None,
                    );
                    list_row(
                        "New workspace".into(),
                        None,
                        Some(icons::PLUS),
                        None,
                        None,
                        true,
                        false,
                        false,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.workspaces_sheet_open = false;
                                s.navigate(Route::VaultManager);
                            });
                        })),
                    );
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }
}
