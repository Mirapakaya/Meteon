use crate::{app_state::AppState, design::tokens::*, i18n::Strings};
use meteon_core::{Route, SettingsTab, editor::BlockDoc};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    md3::{
        button::{ButtonVariant, button},
        divider::horizontal_divider,
        icon::icon,
        icon_button::icon_button,
        lazy_list::lazy_column,
        material_icons::outlined,
        surface::{SurfaceStyle, surface},
        text::text,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Dp, Modifier, State, tessera};

#[tessera]
fn nav_pill(label: String, active: bool, palette: Palette, on_click: Option<Callback>) {
    surface()
        .modifier(Modifier::new().height(PILL_HEIGHT))
        .style(SurfaceStyle::Filled {
            color: if active {
                palette.elevated
            } else {
                palette.surface
            },
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::Center)
        .on_click(move || {
            if let Some(c) = on_click {
                c.call();
            }
        })
        .child(move || {
            text(label.clone())
                .size(TEXT_META)
                .color(if active {
                    palette.text
                } else {
                    palette.text_muted
                })
                .single_line(true)
                .modifier(Modifier::new().padding_symmetric(SPACE_MD, Dp(0.0)));
        });
}

#[tessera]
fn drawer_entry(label: String, palette: Palette, on_click: Option<Callback>) {
    surface()
        .modifier(Modifier::new().fill_max_width().height(ROW_HEIGHT))
        .style(SurfaceStyle::Filled {
            color: tessera_ui::Color::TRANSPARENT,
        })
        .shape(Shape::rounded_rectangle(RADIUS_SM))
        .content_alignment(Alignment::CenterStart)
        .on_click(move || {
            if let Some(c) = on_click {
                c.call();
            }
        })
        .child(move || {
            text(label.clone())
                .size(TEXT_UI)
                .color(palette.text)
                .single_line(true)
                .modifier(Modifier::new().padding_symmetric(SPACE_SM, Dp(0.0)));
        });
}

#[tessera]
pub fn top_pill_bar(app: State<AppState>, palette: Palette) {
    let (initial, route, unread) = app.with(|s| {
        let unread = s
            .notifications
            .iter()
            .filter(|n| !n.read && !n.archived)
            .count();
        (s.prefs.profile.initial(), s.route.clone(), unread)
    });

    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::Filled {
            color: palette.sidebar,
        })
        .child(move || {
            let initial = initial.clone();
            let route = route.clone();
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .padding_symmetric(SPACE_MD, SPACE_SM),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let initial = initial.clone();
                    surface()
                        .modifier(Modifier::new().size(PILL_HEIGHT, PILL_HEIGHT))
                        .style(SurfaceStyle::Filled {
                            color: palette.elevated,
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_PILL))
                        .content_alignment(Alignment::Center)
                        .accessibility_label("Open workspace menu")
                        .on_click(move || app.with_mut(|s| s.drawer_open = !s.drawer_open))
                        .child(move || {
                            text(initial.clone()).size(TEXT_SMALL).color(palette.text);
                        });

                    spacer().modifier(Modifier::new().width(SPACE_SM));
                    nav_pill("Home".to_string(), matches!(route, Route::Home), palette)
                        .on_click(move || app.with_mut(|s| s.navigate(Route::Home)));
                    spacer().modifier(Modifier::new().width(SPACE_XS));
                    nav_pill(
                        "Tasks".to_string(),
                        matches!(route, Route::Tasks | Route::Calendar),
                        palette,
                    )
                    .on_click(move || app.with_mut(|s| s.navigate(Route::Tasks)));
                    spacer().modifier(Modifier::new().width(SPACE_XS));
                    nav_pill(
                        "Journal".to_string(),
                        matches!(route, Route::Journal),
                        palette,
                    )
                    .on_click(move || app.with_mut(|s| s.navigate(Route::Journal)));
                    spacer().modifier(Modifier::new().width(SPACE_XS));
                    let inbox_lbl = if unread > 0 {
                        format!("Inbox {unread}")
                    } else {
                        "Inbox".into()
                    };
                    nav_pill(inbox_lbl, matches!(route, Route::Inbox), palette)
                        .on_click(move || app.with_mut(|s| s.navigate(Route::Inbox)));
                    spacer().modifier(Modifier::new().weight(1.0));
                    icon_button()
                        .icon(outlined::SETTINGS_SVG)
                        .accessibility_label("Settings")
                        .on_click(move || {
                            app.with_mut(|s| s.navigate(Route::Settings(SettingsTab::Index)))
                        });
                });
        });
}

#[tessera]
pub fn floating_bottom_dock(app: State<AppState>, palette: Palette) {
    let show = app.with(|s| {
        !s.drawer_open
            && !s.slash_sheet_open
            && !s.assistant_open
            && !s.home_customize_open
            && !matches!(s.route, Route::Search | Route::Settings(_))
    });
    if !show {
        return;
    }

    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(SPACE_LG, SPACE_MD),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            surface()
                .modifier(Modifier::new().size(DOCK_HEIGHT, DOCK_HEIGHT))
                .style(SurfaceStyle::Filled {
                    color: palette.elevated,
                })
                .shape(Shape::rounded_rectangle(RADIUS_PILL))
                .content_alignment(Alignment::Center)
                .accessibility_label("Search")
                .on_click(move || app.with_mut(|s| s.navigate(Route::Search)))
                .child(move || {
                    icon()
                        .painter(outlined::SEARCH_SVG)
                        .size(Dp(20.0))
                        .tint(palette.text);
                });

            spacer().modifier(Modifier::new().width(SPACE_MD));

            surface()
                .modifier(Modifier::new().weight(1.0).height(DOCK_HEIGHT))
                .style(SurfaceStyle::Filled {
                    color: palette.elevated,
                })
                .shape(Shape::rounded_rectangle(RADIUS_PILL))
                .content_alignment(Alignment::Center)
                .accessibility_label("Ask Assistant")
                .on_click(move || app.with_mut(|s| s.assistant_open = true))
                .child(move || {
                    row()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon()
                                .painter(outlined::AUTO_AWESOME_SVG)
                                .size(Dp(18.0))
                                .tint(palette.accent);
                            spacer().modifier(Modifier::new().width(SPACE_SM));
                            text("Ask Assistant").size(TEXT_UI).color(palette.text);
                        });
                });

            spacer().modifier(Modifier::new().width(SPACE_MD));

            surface()
                .modifier(Modifier::new().size(DOCK_HEIGHT, DOCK_HEIGHT))
                .style(SurfaceStyle::Filled {
                    color: palette.elevated,
                })
                .shape(Shape::rounded_rectangle(RADIUS_PILL))
                .content_alignment(Alignment::Center)
                .accessibility_label("New page")
                .on_click(move || {
                    app.with_mut(|s| {
                        s.create_page("Untitled", None, BlockDoc::with_empty_paragraph());
                    });
                })
                .child(move || {
                    icon()
                        .painter(outlined::EDIT_SVG)
                        .size(Dp(20.0))
                        .tint(palette.text);
                });
        });
}

#[tessera]
pub fn workspace_drawer(app: State<AppState>, palette: Palette) {
    let tr = Strings::for_lang(app.with(|s| s.prefs.language));
    let (open, ws_name, pages, db_id) = app.with(|s| {
        let live_pages: Vec<(String, String)> = s
            .pages
            .iter()
            .filter(|p| p.is_live())
            .map(|p| (p.id.clone(), p.display_title().to_string()))
            .collect();
        let db_id = s.databases.first().map(|d| d.id.clone());
        (
            s.drawer_open,
            s.prefs.profile.workspace_name.clone(),
            live_pages,
            db_id,
        )
    });
    if !open {
        return;
    }

    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let ws_name = ws_name.clone();
            let pages = pages.clone();
            let db_id = db_id.clone();

            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled {
                    color: tessera_ui::Color::from_rgba_u8(0, 0, 0, 140),
                })
                .on_click(move || app.with_mut(|s| s.drawer_open = false));

            surface()
                .modifier(Modifier::new().width(Dp(290.0)).fill_max_height())
                .style(SurfaceStyle::Filled {
                    color: palette.sidebar,
                })
                .child(move || {
                    let ws_name = ws_name.clone();
                    let pages = pages.clone();
                    let db_id = db_id.clone();
                    let mut list = lazy_column()
                        .modifier(Modifier::new().fill_max_size())
                        .content_padding(SPACE_LG)
                        .item_spacing(SPACE_XS)
                        .item(move || {
                            let ws_name = ws_name.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text(ws_name.clone()).size(TEXT_HEADING).color(palette.text);
                                    icon_button()
                                        .icon(outlined::CLOSE_SVG)
                                        .accessibility_label("Close menu")
                                        .on_click(move || app.with_mut(|s| s.drawer_open = false));
                                });
                        })
                        .item(move || {
                            horizontal_divider()
                                .modifier(Modifier::new().fill_max_width())
                                .thickness(Dp(1.0))
                                .color(palette.border);
                        })
                        .item(move || {
                            drawer_entry(tr.home.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Home)))
                        })
                        .item(move || {
                            drawer_entry(tr.search.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Search)))
                        })
                        .item(move || {
                            drawer_entry(tr.tasks.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Tasks)))
                        })
                        .item(move || {
                            drawer_entry("Calendar".to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Calendar)))
                        })
                        .item(move || {
                            drawer_entry(tr.journal.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Journal)))
                        })
                        .item(move || {
                            drawer_entry(tr.inbox.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Inbox)))
                        })
                        .item(move || {
                            drawer_entry(tr.templates.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Templates)))
                        });
                    if let Some(id) = db_id {
                        list = list.item(move || {
                            let id = id.clone();
                            drawer_entry("Databases (Travel Log)".to_string(), palette).on_click(
                                move || app.with_mut(|s| s.navigate(Route::Database(id.clone()))),
                            );
                        });
                    }
                    let _ = list
                        .item(move || {
                            drawer_entry(tr.graph.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Graph(None))))
                        })
                        .item(move || {
                            drawer_entry(tr.canvas.to_string(), palette).on_click(move || {
                                app.with_mut(|s| s.navigate(Route::Canvas("default".into())))
                            })
                        })
                        .item(move || {
                            drawer_entry(tr.flashcards.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Flashcards)))
                        })
                        .item(move || {
                            drawer_entry(tr.tags.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Tags)))
                        })
                        .item(move || {
                            drawer_entry(tr.mindmap.to_string(), palette).on_click(move || {
                                app.with_mut(|s| s.navigate(Route::MindMap("default".into())))
                            })
                        })
                        .item(move || {
                            drawer_entry(tr.quick_capture.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::QuickCapture)))
                        })
                        .item(move || {
                            drawer_entry(tr.vault_manager.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::VaultManager)))
                        })
                        .item(move || {
                            drawer_entry(tr.import_export.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::ImportExport)))
                        })
                        .item(move || {
                            drawer_entry(tr.files.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Files)))
                        })
                        .item(move || {
                            drawer_entry(tr.archive.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Archive)))
                        })
                        .item(move || {
                            drawer_entry(tr.trash.to_string(), palette)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Trash)))
                        })
                        .item(move || {
                            drawer_entry(tr.settings.to_string(), palette).on_click(move || {
                                app.with_mut(|s| s.navigate(Route::Settings(SettingsTab::Index)))
                            })
                        })
                        .item(move || {
                            text("Pages")
                                .size(TEXT_META)
                                .color(palette.text_muted)
                                .modifier(Modifier::new().padding_symmetric(Dp(4.0), SPACE_SM));
                        })
                        .items(pages.len(), move |i| {
                            if let Some((pid, title)) = pages.get(i).cloned() {
                                drawer_entry(title, palette).on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(pid.clone())))
                                });
                            }
                        });
                });
        });
}
