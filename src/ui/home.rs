use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, card_container, grouped_row, section_label},
};
use meteon_core::{HomeSection, Route};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::{
        button::{ButtonVariant, button},
        lazy_list::{lazy_column, lazy_row},
        surface::{SurfaceStyle, surface},
        switch::switch,
        text::text,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn home_screen(app: State<AppState>, palette: Palette) {
    let snapshot = app.with(|s| {
        let name = s.prefs.profile.display_name.clone();
        let live: Vec<(String, String, bool)> = s
            .pages
            .iter()
            .filter(|p| p.is_live())
            .map(|p| (p.id.clone(), p.display_title().to_string(), p.favorite))
            .collect();
        let open_tasks: Vec<(String, String)> = s
            .tasks
            .iter()
            .filter(|t| !t.done)
            .map(|t| (t.id.clone(), t.title.clone()))
            .collect();
        let db_info: Vec<(String, String, usize)> = s
            .databases
            .iter()
            .map(|d| (d.id.clone(), d.name.clone(), d.rows.len()))
            .collect();
        let show = |sec: HomeSection| s.is_home_section_shown(sec);
        (
            name,
            live,
            open_tasks,
            db_info,
            s.pages.len(),
            s.databases.len(),
            s.flashcards.len(),
            s.home_customize_open,
            show(HomeSection::Recent),
            show(HomeSection::Favorites),
            show(HomeSection::Journal),
            show(HomeSection::Tasks),
            show(HomeSection::Templates),
            show(HomeSection::Databases),
            show(HomeSection::Stats),
        )
    });

    let (
        name,
        live,
        open_tasks,
        db_info,
        page_count,
        db_count,
        card_count,
        customize_open,
        show_recent,
        show_favs,
        show_journal,
        show_tasks,
        show_tpl,
        show_db,
        show_stats,
    ) = snapshot;

    let greeting = if name.trim().is_empty() {
        "Welcome back".to_string()
    } else {
        format!("Welcome back, {}", name.trim())
    };
    let favs: Vec<(String, String)> = live
        .iter()
        .filter(|(_, _, f)| *f)
        .map(|(id, t, _)| (id.clone(), t.clone()))
        .collect();

    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            let greeting = greeting.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    text(greeting.clone()).size(TEXT_TITLE).color(palette.text);
                    action_pill("Customize".to_string(), customize_open, palette).on_click(move || {
                        app.with_mut(|s| s.home_customize_open = !s.home_customize_open);
                    });
                });
        })
        .item(move || {
            if customize_open {
                card_container(palette).child(move || {
                    column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD)).children(move || {
                        text("Show on Home").size(TEXT_SMALL).color(palette.text_muted);
                        for sec in HomeSection::ALL.iter().copied() {
                            let checked = app.with(|s| s.is_home_section_shown(sec));
                            row()
                                .modifier(Modifier::new().fill_max_width().padding_symmetric(Dp(0.0), SPACE_XS))
                                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text(sec.label()).size(TEXT_UI).color(palette.text);
                                    switch(checked).on_toggle(move |_| {
                                        app.with_mut(|s| s.toggle_home_section(sec));
                                    });
                                });
                        }
                    });
                });
            }
        })
        .item(move || {
            if show_recent && !live.is_empty() {
                let recent = live.clone();
                column().modifier(Modifier::new().fill_max_width()).children(move || {
                    let recent = recent.clone();
                    section_label("Recently visited".to_string(), palette);
                    let _ = lazy_row()
                        .modifier(Modifier::new().fill_max_width())
                        .item_spacing(SPACE_SM)
                        .items(recent.len(), move |i| {
                            if let Some((id, title, _)) = recent.get(i).cloned() {
                                surface()
                                    .modifier(Modifier::new().size(Dp(148.0), Dp(96.0)))
                                    .style(SurfaceStyle::Filled { color: palette.surface })
                                    .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                    .on_click(move || app.with_mut(|s| s.navigate(Route::Page(id.clone()))))
                                    .child(move || {
                                        let title = title.clone();
                                        column()
                                            .modifier(Modifier::new().fill_max_size().padding_all(SPACE_MD))
                                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                            .children(move || {
                                                text("📄").size(TEXT_HEADING);
                                                text(title.clone()).size(TEXT_SMALL).color(palette.text).single_line(true);
                                            });
                                    });
                            }
                        });
                });
            }
        })
        .item(move || {
            if show_favs && !favs.is_empty() {
                let favs = favs.clone();
                column().modifier(Modifier::new().fill_max_width()).children(move || {
                    let favs = favs.clone();
                    section_label("Favorites".to_string(), palette);
                    let count = favs.len();
                    card_container(palette).child(move || {
                        let favs = favs.clone();
                        column().modifier(Modifier::new().fill_max_width()).children(move || {
                            for (idx, (id, title)) in favs.iter().cloned().enumerate() {
                                grouped_row(title, palette)
                                    .subtitle("Pinned page".to_string())
                                    .show_divider(idx + 1 < count)
                                    .on_click(move || app.with_mut(|s| s.navigate(Route::Page(id.clone()))));
                            }
                        });
                    });
                });
            }
        })
        .item(move || {
            if show_tasks && !open_tasks.is_empty() {
                let open_tasks = open_tasks.clone();
                column().modifier(Modifier::new().fill_max_width()).children(move || {
                    let open_tasks_hdr = open_tasks.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .children(move || {
                            section_label(format!("Open tasks ({})", open_tasks_hdr.len()), palette);
                            button()
                                .variant(ButtonVariant::Text)
                                .on_click(move || app.with_mut(|s| s.navigate(Route::Tasks)))
                                .child(move || { text("View all").size(TEXT_META).color(palette.accent); });
                        });
                    let shown: Vec<(String, String)> = open_tasks.iter().take(4).cloned().collect();
                    let count = shown.len();
                    card_container(palette).child(move || {
                        let shown = shown.clone();
                        column().modifier(Modifier::new().fill_max_width()).children(move || {
                            for (idx, (_, title)) in shown.iter().cloned().enumerate() {
                                grouped_row(title, palette)
                                    .show_divider(idx + 1 < count)
                                    .on_click(move || app.with_mut(|s| s.navigate(Route::Tasks)));
                            }
                        });
                    });
                });
            }
        })
        .item(move || {
            if show_journal || show_tpl {
                row().modifier(Modifier::new().fill_max_width()).children(move || {
                    if show_journal {
                        action_pill("Today's journal".to_string(), false, palette).on_click(move || app.with_mut(|s| s.navigate(Route::Journal)));
                        spacer().modifier(Modifier::new().width(SPACE_SM));
                    }
                    if show_tpl {
                        action_pill("Templates".to_string(), false, palette).on_click(move || app.with_mut(|s| s.navigate(Route::Templates)));
                    }
                });
            }
        })
        .item(move || {
            if show_db && !db_info.is_empty() {
                let db_info = db_info.clone();
                column().modifier(Modifier::new().fill_max_width()).children(move || {
                    let db_info = db_info.clone();
                    section_label("Databases".to_string(), palette);
                    let count = db_info.len();
                    card_container(palette).child(move || {
                        let db_info = db_info.clone();
                        column().modifier(Modifier::new().fill_max_width()).children(move || {
                            for (idx, (id, name, rows)) in db_info.iter().cloned().enumerate() {
                                grouped_row(name, palette)
                                    .subtitle(format!("{rows} rows · 11 views"))
                                    .show_divider(idx + 1 < count)
                                    .on_click(move || app.with_mut(|s| s.navigate(Route::Database(id.clone()))));
                            }
                        });
                    });
                });
            }
        })
        .item(move || {
            if show_stats {
                text(format!("{page_count} pages · {db_count} databases · {card_count} flashcards · 100% offline"))
                    .size(TEXT_META)
                    .color(palette.text_muted);
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}
