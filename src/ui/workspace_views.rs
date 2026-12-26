use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, card_container, empty_state, grouped_row, section_label},
};
use meteon_core::{
    Route,
    flashcards::ReviewRating,
    graph::build_graph,
    search::search_pages,
    templates::{TemplateCategory, builtin_templates},
};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::{
        button::{ButtonVariant, button},
        checkbox::checkbox,
        lazy_list::{lazy_column, lazy_row},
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
pub fn tasks_screen(app: State<AppState>, palette: Palette) {
    let (tasks, draft) = app.with(|s| (s.tasks.clone(), s.new_task_text.clone()));
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .children(move || {
                    text("Tasks").size(TEXT_TITLE).color(palette.text);
                    action_pill("Calendar".to_string(), false, palette)
                        .on_click(move || app.with_mut(|s| s.navigate(Route::Calendar)));
                });
        })
        .item(move || {
            let draft = draft.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().weight(1.0))
                        .initial_text(draft.clone())
                        .placeholder("New task...")
                        .text_color(palette.text)
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.new_task_text = v.clone());
                            v
                        });
                    spacer().modifier(Modifier::new().width(SPACE_SM));
                    button()
                        .variant(ButtonVariant::Filled)
                        .color(palette.accent)
                        .on_click(move || {
                            app.with_mut(|s| {
                                let t = s.new_task_text.clone();
                                s.add_task(&t);
                            });
                        })
                        .child(|| {
                            text("Add").size(TEXT_SMALL);
                        });
                });
        })
        .items(tasks.len(), move |i| {
            if let Some(task) = tasks.get(i).cloned() {
                card_container(palette).child(move || {
                    let tid = task.id.clone();
                    let title = task.title.clone();
                    let due = task
                        .due_date
                        .clone()
                        .unwrap_or_else(|| "Unscheduled".into());
                    let prio = task.priority.label();
                    let done = task.done;
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(SPACE_MD, SPACE_SM),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let tid = tid.clone();
                            let title = title.clone();
                            let due = due.clone();
                            checkbox(done).on_toggle(move |v: bool| {
                                app.with_mut(|s| {
                                    if let Some(t) = s.tasks.iter_mut().find(|x| x.id == tid) {
                                        t.done = v;
                                    }
                                });
                            });
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .children(move || {
                                    text(title.clone()).size(TEXT_UI).color(if done {
                                        palette.text_muted
                                    } else {
                                        palette.text
                                    });
                                    text(format!("{prio} · Due {due}"))
                                        .size(TEXT_META)
                                        .color(palette.text_muted);
                                });
                        });
                });
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}

#[tessera]
pub fn calendar_screen(app: State<AppState>, palette: Palette) {
    let (year, month, selected, day_tasks) = app.with(|s| {
        let day_tasks: Vec<(String, String, bool)> = s
            .tasks
            .iter()
            .filter(|t| t.due_date.as_deref() == Some(s.calendar_selected_date.as_str()))
            .map(|t| (t.id.clone(), t.title.clone(), t.done))
            .collect();
        (
            s.calendar_year,
            s.calendar_month,
            s.calendar_selected_date.clone(),
            day_tasks,
        )
    });
    let all_due: Vec<String> =
        app.with(|s| s.tasks.iter().filter_map(|t| t.due_date.clone()).collect());
    let grid = meteon_core::clock::month_grid(year, month);
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .children(move || {
                    action_pill("‹ Prev".to_string(), false, palette)
                        .on_click(move || app.with_mut(|s| s.shift_calendar_month(-1)));
                    text(format!("{year:04}-{month:02}"))
                        .size(TEXT_HEADING)
                        .color(palette.text);
                    action_pill("Next ›".to_string(), false, palette)
                        .on_click(move || app.with_mut(|s| s.shift_calendar_month(1)));
                });
        })
        .item(move || {
            let grid = grid.clone();
            let all_due = all_due.clone();
            let selected = selected.clone();
            card_container(palette).child(move || {
                let grid = grid.clone();
                let all_due = all_due.clone();
                let selected = selected.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_SM))
                    .children(move || {
                        row()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                for d in ["M", "T", "W", "T", "F", "S", "S"] {
                                    text(d)
                                        .size(TEXT_META)
                                        .color(palette.text_muted)
                                        .modifier(Modifier::new().weight(1.0));
                                }
                            });
                        for week in 0..6 {
                            let grid = grid.clone();
                            let all_due = all_due.clone();
                            let selected = selected.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width().height(Dp(42.0)))
                                .children(move || {
                                    for col in 0..7 {
                                        let cell = grid.get(week * 7 + col).cloned().flatten();
                                        let is_sel = cell.as_deref() == Some(selected.as_str());
                                        let has_task = cell
                                            .as_ref()
                                            .is_some_and(|iso| all_due.iter().any(|d| d == iso));
                                        let label = cell
                                            .as_ref()
                                            .and_then(|iso| iso.split('-').nth(2))
                                            .unwrap_or("")
                                            .to_string();
                                        let iso_click = cell.clone();
                                        surface()
                                            .modifier(Modifier::new().weight(1.0))
                                            .style(SurfaceStyle::Filled {
                                                color: if is_sel {
                                                    palette.accent
                                                } else if has_task {
                                                    palette.elevated
                                                } else {
                                                    palette.surface
                                                },
                                            })
                                            .on_click(move || {
                                                if let Some(iso) = iso_click.clone() {
                                                    app.with_mut(|s| {
                                                        s.calendar_selected_date = iso
                                                    });
                                                }
                                            })
                                            .child(move || {
                                                text(label.clone()).size(TEXT_META).color(
                                                    if is_sel {
                                                        palette.bg
                                                    } else if has_task {
                                                        palette.accent
                                                    } else {
                                                        palette.text
                                                    },
                                                );
                                            });
                                    }
                                });
                        }
                    });
            });
        })
        .item(move || {
            let day_tasks = day_tasks.clone();
            section_label(format!("Tasks ({})", day_tasks.len()), palette);
            if day_tasks.is_empty() {
                empty_state(
                    "No tasks due".to_string(),
                    "Tap any date above to inspect scheduled tasks.".to_string(),
                    palette,
                );
            } else {
                let count = day_tasks.len();
                card_container(palette).child(move || {
                    let day_tasks = day_tasks.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, (tid, title, done)) in day_tasks.iter().cloned().enumerate() {
                                grouped_row(title, palette)
                                    .subtitle(if done { "Completed" } else { "Open" }.to_string())
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.toggle_task_done(&tid));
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
pub fn journal_screen(app: State<AppState>, palette: Palette) {
    let (date, query, entries) = app.with(|s| {
        let q = s.journal_query.to_lowercase();
        let list: Vec<(String, String)> = s
            .pages
            .iter()
            .filter(|p| p.daily_date.is_some() && p.is_live())
            .filter(|p| q.is_empty() || p.title.to_lowercase().contains(&q))
            .map(|p| (p.id.clone(), p.display_title().to_string()))
            .collect();
        (s.journal_date.clone(), s.journal_query.clone(), list)
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Journal").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let query = query.clone();
            text_field()
                .outlined()
                .modifier(Modifier::new().fill_max_width())
                .initial_text(query)
                .placeholder("Search journal entries...")
                .text_color(palette.text)
                .on_change(move |v: String| {
                    app.with_mut(|s| s.journal_query = v.clone());
                    v
                });
        })
        .item(move || {
            let date = date.clone();
            button()
                .variant(ButtonVariant::Filled)
                .color(palette.accent)
                .modifier(Modifier::new().fill_max_width())
                .on_click(move || {
                    app.with_mut(|s| {
                        let today = s.journal_date.clone();
                        if let Some(existing) = s
                            .pages
                            .iter()
                            .find(|p| p.daily_date.as_deref() == Some(today.as_str()))
                        {
                            let id = existing.id.clone();
                            s.navigate(Route::Page(id));
                        } else {
                            s.create_page(
                                &today,
                                Some("📅"),
                                meteon_core::editor::BlockDoc::with_empty_paragraph(),
                            );
                        }
                    });
                })
                .child(move || {
                    text(format!("Open today ({date})")).size(TEXT_UI);
                });
        })
        .item(move || {
            let entries = entries.clone();
            if entries.is_empty() {
                empty_state(
                    "No journal entries".to_string(),
                    "Start writing today's reflection.".to_string(),
                    palette,
                );
            } else {
                let count = entries.len();
                card_container(palette).child(move || {
                    let entries = entries.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, (id, title)) in entries.iter().cloned().enumerate() {
                                grouped_row(title, palette)
                                    .subtitle("Daily note".to_string())
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id.clone())))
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
pub fn inbox_screen(app: State<AppState>, palette: Palette) {
    let items = app.with(|s| {
        s.notifications
            .iter()
            .filter(|n| !n.archived)
            .cloned()
            .collect::<Vec<_>>()
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .children(move || {
                    text("Inbox").size(TEXT_TITLE).color(palette.text);
                    action_pill("Mark all read".to_string(), false, palette).on_click(move || {
                        app.with_mut(|s| {
                            for n in &mut s.notifications {
                                n.read = true;
                            }
                        });
                    });
                });
        })
        .item(move || {
            let items = items.clone();
            if items.is_empty() {
                empty_state(
                    "All caught up".to_string(),
                    "Local reminders appear here.".to_string(),
                    palette,
                );
            } else {
                let count = items.len();
                card_container(palette).child(move || {
                    let items = items.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, n) in items.iter().cloned().enumerate() {
                                let target = n.page_id.clone();
                                grouped_row(n.title, palette)
                                    .subtitle(n.body)
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        if let Some(pid) = target.clone() {
                                            app.with_mut(|s| s.navigate(Route::Page(pid)));
                                        }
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
pub fn templates_screen(app: State<AppState>, palette: Palette) {
    let (query, cat, list, preview_id) = app.with(|s| {
        (
            s.template_query.clone(),
            s.template_category,
            s.filtered_templates(),
            s.preview_template_id,
        )
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Templates").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let query = query.clone();
            text_field()
                .outlined()
                .modifier(Modifier::new().fill_max_width())
                .initial_text(query)
                .placeholder("Search 19 offline templates...")
                .text_color(palette.text)
                .on_change(move |v: String| {
                    app.with_mut(|s| s.template_query = v.clone());
                    v
                });
        })
        .item(move || {
            let all = TemplateCategory::ALL;
            let _ = lazy_row()
                .modifier(Modifier::new().fill_max_width())
                .item_spacing(SPACE_XS)
                .item(move || {
                    action_pill("All".to_string(), cat.is_none(), palette)
                        .on_click(move || app.with_mut(|s| s.template_category = None))
                })
                .items(all.len(), move |i| {
                    let c = all[i];
                    action_pill(c.label().to_string(), cat == Some(c), palette)
                        .on_click(move || app.with_mut(|s| s.template_category = Some(c)));
                });
        })
        .item(move || {
            if let Some(pid) = preview_id {
                if let Some(tpl) = builtin_templates().into_iter().find(|t| t.id == pid) {
                    card_container(palette).child(move || {
                        let tpl = tpl.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .children(move || {
                                text(format!("{} {}", tpl.icon, tpl.title))
                                    .size(TEXT_HEADING)
                                    .color(palette.text);
                                text(tpl.description)
                                    .size(TEXT_SMALL)
                                    .color(palette.text_muted);
                                text(format!("Sections: {}", tpl.sections.join(" · ")))
                                    .size(TEXT_META)
                                    .color(palette.text);
                                row().children(move || {
                                    button()
                                        .variant(ButtonVariant::Filled)
                                        .color(palette.accent)
                                        .on_click(move || {
                                            if let Some(t) = builtin_templates()
                                                .into_iter()
                                                .find(|x| x.id == pid)
                                            {
                                                app.with_mut(|s| s.create_from_template(&t));
                                            }
                                        })
                                        .child(|| {
                                            text("Create page").size(TEXT_SMALL);
                                        });
                                    spacer().modifier(Modifier::new().width(SPACE_SM));
                                    action_pill("Close".to_string(), false, palette).on_click(
                                        move || app.with_mut(|s| s.preview_template_id = None),
                                    );
                                });
                            });
                    });
                }
            }
        })
        .items(list.len(), move |i| {
            if let Some(tpl) = list.get(i).cloned() {
                card_container(palette).child(move || {
                    let tpl = tpl.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                        .children(move || {
                            let tpl = tpl.clone();
                            let tpl_btn = tpl.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                .children(move || {
                                    text(format!("{} {}", tpl.icon, tpl.title))
                                        .size(TEXT_BODY)
                                        .color(palette.text);
                                    text(tpl.category.label())
                                        .size(TEXT_META)
                                        .color(palette.text_muted);
                                });
                            text(tpl_btn.description)
                                .size(TEXT_SMALL)
                                .color(palette.text_muted);
                            row().children(move || {
                                let tpl_use = tpl_btn.clone();
                                action_pill("Preview".to_string(), false, palette).on_click(
                                    move || {
                                        app.with_mut(|s| s.preview_template_id = Some(tpl_btn.id))
                                    },
                                );
                                spacer().modifier(Modifier::new().width(SPACE_SM));
                                button()
                                    .variant(ButtonVariant::Filled)
                                    .color(palette.accent)
                                    .on_click(move || {
                                        app.with_mut(|s| s.create_from_template(&tpl_use));
                                    })
                                    .child(|| {
                                        text("Use").size(TEXT_SMALL);
                                    });
                            });
                        });
                });
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}

#[tessera]
pub fn search_screen(app: State<AppState>, palette: Palette) {
    let (query, hits, tags) = app.with(|s| {
        let hits = search_pages(&s.pages, &s.docs, &s.search_query);
        let mut tags = Vec::new();
        for p in &s.pages {
            for t in &p.tags {
                if !tags.contains(t) {
                    tags.push(t.clone());
                }
            }
        }
        (s.search_query.clone(), hits, tags)
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Search").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let query = query.clone();
            text_field()
                .outlined()
                .modifier(Modifier::new().fill_max_width())
                .initial_text(query)
                .placeholder("Search titles, text, #tags, -exclude...")
                .text_color(palette.text)
                .on_change(move |v: String| {
                    app.with_mut(|s| s.search_query = v.clone());
                    v
                });
        })
        .item(move || {
            if !tags.is_empty() {
                let tags = tags.clone();
                let _ = lazy_row()
                    .modifier(Modifier::new().fill_max_width())
                    .item_spacing(SPACE_XS)
                    .items(tags.len(), move |i| {
                        if let Some(tag) = tags.get(i).cloned() {
                            action_pill(format!("#{tag}"), false, palette).on_click(move || {
                                app.with_mut(|s| s.search_query = format!("#{tag}"))
                            });
                        }
                    });
            }
        })
        .item(move || {
            let hits = hits.clone();
            if hits.is_empty() {
                empty_state(
                    "Search offline".to_string(),
                    "All indexing runs locally on your device.".to_string(),
                    palette,
                );
            } else {
                let count = hits.len();
                card_container(palette).child(move || {
                    let hits = hits.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, h) in hits.iter().cloned().enumerate() {
                                grouped_row(h.title, palette)
                                    .subtitle(h.snippet)
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(h.page_id.clone())))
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
pub fn graph_screen(app: State<AppState>, palette: Palette) {
    let (edges, nodes) = app.with(|s| {
        let g = build_graph(&s.pages, &s.docs);
        (
            g.edges.len(),
            s.pages
                .iter()
                .filter(|p| p.is_live())
                .map(|p| {
                    (
                        p.id.clone(),
                        p.display_title().to_string(),
                        g.backlinks.get(&p.id).map(Vec::len).unwrap_or(0),
                    )
                })
                .collect::<Vec<_>>(),
        )
    });
    let node_count = nodes.len();
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Graph & Backlinks")
                .size(TEXT_TITLE)
                .color(palette.text);
        })
        .item(move || {
            text(format!("{node_count} pages · {edges} links"))
                .size(TEXT_SMALL)
                .color(palette.text_muted);
        })
        .item(move || {
            let nodes = nodes.clone();
            card_container(palette).child(move || {
                let nodes = nodes.clone();
                column()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        for (i, (id, title, bl)) in nodes.iter().cloned().enumerate() {
                            grouped_row(title, palette)
                                .subtitle(format!("{bl} backlinks"))
                                .show_divider(i + 1 < node_count)
                                .on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(id.clone())))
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
pub fn canvas_screen(app: State<AppState>, palette: Palette) {
    let (nodes, edges, strokes, pan_x, pan_y, zoom, selected, draft) = app.with(|s| {
        (
            s.canvas_doc.nodes.clone(),
            s.canvas_doc.edges.len(),
            s.canvas_doc.strokes.len(),
            s.canvas_pan_x,
            s.canvas_pan_y,
            s.canvas_zoom,
            s.selected_canvas_node.clone(),
            s.canvas_new_text.clone(),
        )
    });
    let node_count = nodes.len();
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .children(move || {
                    text("Infinite Canvas").size(TEXT_TITLE).color(palette.text);
                    text(format!("{zoom:.1}x"))
                        .size(TEXT_SMALL)
                        .color(palette.accent);
                });
        })
        .item(move || {
            text(format!(
                "{node_count} nodes · {edges} edges · {strokes} strokes · pan ({pan_x:.0}, {pan_y:.0})"
            ))
            .size(TEXT_META)
            .color(palette.text_muted);
        })
        .item(move || {
            row().children(move || {
                action_pill("←".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_pan_x -= 40.0));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("→".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_pan_x += 40.0));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("↑".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_pan_y -= 40.0));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("↓".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_pan_y += 40.0));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("−".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_zoom = (s.canvas_zoom - 0.2).max(0.4)));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("+".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.canvas_zoom = (s.canvas_zoom + 0.2).min(2.5)));
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("Undo ink".to_string(), false, palette).on_click(move || {
                    app.with_mut(|s| {
                        s.canvas_doc.undo_stroke();
                        s.persist_workspace();
                    })
                });
            });
        })
        .item(move || {
            let draft = draft.clone();
            row().modifier(Modifier::new().fill_max_width()).children(move || {
                text_field()
                    .outlined()
                    .modifier(Modifier::new().weight(1.0))
                    .initial_text(draft.clone())
                    .placeholder("Node text...")
                    .text_color(palette.text)
                    .on_change(move |v: String| {
                        app.with_mut(|s| s.canvas_new_text = v.clone());
                        v
                    });
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("+ Text".to_string(), true, palette).on_click(move || {
                    app.with_mut(|s| {
                        let t = if s.canvas_new_text.trim().is_empty() {
                            "New idea".to_string()
                        } else {
                            s.canvas_new_text.trim().to_string()
                        };
                        let n = s.canvas_doc.nodes.len() as f32;
                        s.canvas_doc.add_node("text", &t, 24.0 + (n % 3.0) * 140.0, 20.0 + (n / 3.0).floor() * 90.0);
                        s.canvas_new_text.clear();
                        s.persist_workspace();
                    });
                });
                spacer().modifier(Modifier::new().width(SPACE_XS));
                action_pill("+ Stroke".to_string(), false, palette).on_click(move || {
                    app.with_mut(|s| {
                        s.canvas_doc.add_stroke(meteon_core::canvas::HandwritingStroke {
                            id: uuid::Uuid::new_v4().to_string(),
                            points: vec![
                                meteon_core::canvas::StrokePoint { x: 10.0, y: 10.0, pressure: 0.6 },
                                meteon_core::canvas::StrokePoint { x: 90.0, y: 40.0, pressure: 0.8 },
                            ],
                            color: "#529CCA".into(),
                            width: 3.0,
                            eraser: false,
                        });
                        s.persist_workspace();
                    });
                });
            });
        })
        .item(move || {
            let nodes = nodes.clone();
            let selected = selected.clone();
            surface()
                .modifier(Modifier::new().fill_max_width())
                .shape(Shape::rounded_rectangle(RADIUS_CARD))
                .style(SurfaceStyle::Filled {
                    color: palette.sidebar,
                })
                .child(move || {
                    let nodes = nodes.clone();
                    let selected = selected.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                        .children(move || {
                            if nodes.is_empty() {
                                text("Canvas is empty. Add a node or ink stroke above.")
                                    .size(TEXT_SMALL)
                                    .color(palette.text_muted);
                            }
                            for n in nodes.iter().cloned() {
                                let is_sel = selected.as_deref() == Some(n.id.as_str());
                                let offset_x = ((n.x + pan_x) * zoom).clamp(0.0, 200.0) as f64;
                                let nid_sel = n.id.clone();
                                let nid_dup = n.id.clone();
                                let nid_del = n.id.clone();
                                let nid_mv = n.id.clone();
                                let label = n.text.clone();
                                let coords = format!("{} · ({:.0}, {:.0})", n.kind, n.x, n.y);
                                row()
                                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_XS))
                                    .children(move || {
                                        let nid_sel = nid_sel.clone();
                                        let nid_dup = nid_dup.clone();
                                        let nid_del = nid_del.clone();
                                        let nid_mv = nid_mv.clone();
                                        let label = label.clone();
                                        let coords = coords.clone();
                                        spacer().modifier(Modifier::new().width(Dp(offset_x)));
                                        surface()
                                            .modifier(Modifier::new().weight(1.0))
                                            .shape(Shape::rounded_rectangle(RADIUS_SM))
                                            .style(SurfaceStyle::Filled {
                                                color: if is_sel {
                                                    palette.elevated
                                                } else {
                                                    palette.surface
                                                },
                                            })
                                            .on_click(move || {
                                                app.with_mut(|s| s.selected_canvas_node = Some(nid_sel.clone()))
                                            })
                                            .child(move || {
                                                let label = label.clone();
                                                let coords = coords.clone();
                                                let nid_dup = nid_dup.clone();
                                                let nid_del = nid_del.clone();
                                                let nid_mv = nid_mv.clone();
                                                column()
                                                    .modifier(Modifier::new().padding_all(SPACE_SM))
                                                    .children(move || {
                                                        let nid_dup = nid_dup.clone();
                                                        let nid_del = nid_del.clone();
                                                        let nid_mv = nid_mv.clone();
                                                        text(label.clone())
                                                            .size(TEXT_SMALL)
                                                            .color(palette.text);
                                                        text(coords.clone())
                                                            .size(TEXT_META)
                                                            .color(palette.text_muted);
                                                        row().children(move || {
                                                            let nid_dup = nid_dup.clone();
                                                            let nid_del = nid_del.clone();
                                                            let nid_mv = nid_mv.clone();
                                                            action_pill("Move".to_string(), false, palette).on_click(move || {
                                                                app.with_mut(|s| {
                                                                    s.canvas_doc.move_node(&nid_mv, 32.0, 16.0);
                                                                    s.persist_workspace();
                                                                })
                                                            });
                                                            spacer().modifier(Modifier::new().width(SPACE_XS));
                                                            action_pill("Dup".to_string(), false, palette).on_click(move || {
                                                                app.with_mut(|s| {
                                                                    s.canvas_doc.duplicate_node(&nid_dup);
                                                                    s.persist_workspace();
                                                                })
                                                            });
                                                            spacer().modifier(Modifier::new().width(SPACE_XS));
                                                            action_pill("Del".to_string(), false, palette).on_click(move || {
                                                                app.with_mut(|s| {
                                                                    s.canvas_doc.delete_node(&nid_del);
                                                                    s.persist_workspace();
                                                                })
                                                            });
                                                        });
                                                    });
                                            });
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
pub fn flashcards_screen(app: State<AppState>, palette: Palette) {
    let (card, revealed, count) = app.with(|s| {
        (
            s.flashcards.first().cloned(),
            s.review_revealed,
            s.flashcards.len(),
        )
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text("Flashcards").size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let q_draft = app.with(|s| s.flashcard_new_q.clone());
            let a_draft = app.with(|s| s.flashcard_new_a.clone());
            card_container(palette).child(move || {
                let qd = q_draft.clone();
                let ad = a_draft.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                    .children(move || {
                        let qd = qd.clone();
                        let ad = ad.clone();
                        text_field()
                            .outlined()
                            .modifier(Modifier::new().fill_max_width())
                            .initial_text(qd)
                            .placeholder("Question...")
                            .text_color(palette.text)
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_q = v.clone());
                                v
                            });
                        spacer().modifier(Modifier::new().height(SPACE_XS));
                        text_field()
                            .outlined()
                            .modifier(Modifier::new().fill_max_width())
                            .initial_text(ad)
                            .placeholder("Answer...")
                            .text_color(palette.text)
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_a = v.clone());
                                v
                            });
                        spacer().modifier(Modifier::new().height(SPACE_XS));
                        action_pill("Add flashcard".to_string(), true, palette).on_click(
                            move || {
                                app.with_mut(|s| {
                                    let q = s.flashcard_new_q.clone();
                                    let a = s.flashcard_new_a.clone();
                                    s.add_flashcard("General", &q, &a);
                                });
                            },
                        );
                    });
            });
            text(format!("{count} cards in local SM-2 deck"))
                .size(TEXT_SMALL)
                .color(palette.text_muted);
        })
        .item(move || {
            if let Some(c) = card.clone() {
                card_container(palette).child(move || {
                    let c = c.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                        .children(move || {
                            text(c.deck.clone()).size(TEXT_META).color(palette.accent);
                            text(c.question.clone())
                                .size(TEXT_HEADING)
                                .color(palette.text);
                            if revealed {
                                text(c.answer.clone())
                                    .size(TEXT_BODY)
                                    .color(palette.text_muted);
                                row().children(move || {
                                    for (r, lbl) in [
                                        (ReviewRating::Again, "Again"),
                                        (ReviewRating::Hard, "Hard"),
                                        (ReviewRating::Good, "Good"),
                                        (ReviewRating::Easy, "Easy"),
                                    ] {
                                        action_pill(
                                            lbl.to_string(),
                                            r == ReviewRating::Good,
                                            palette,
                                        )
                                        .on_click(
                                            move || app.with_mut(|s| s.review_active_card(r)),
                                        );
                                        spacer().modifier(Modifier::new().width(SPACE_XS));
                                    }
                                });
                            } else {
                                button()
                                    .variant(ButtonVariant::Filled)
                                    .color(palette.accent)
                                    .on_click(move || app.with_mut(|s| s.review_revealed = true))
                                    .child(|| {
                                        text("Show answer").size(TEXT_SMALL);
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
pub fn files_screen(app: State<AppState>, title: String, filter_mode: u8, palette: Palette) {
    let list = app.with(|s| {
        s.pages
            .iter()
            .filter(|p| match filter_mode {
                1 => p.archived_at.is_some(),
                2 => p.trashed_at.is_some(),
                _ => p.is_live(),
            })
            .map(|p| {
                (
                    p.id.clone(),
                    p.display_title().to_string(),
                    p.file_path.clone().unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>()
    });
    let empty_title = format!("No items in {title}");
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            text(title.clone()).size(TEXT_TITLE).color(palette.text);
        })
        .item(move || {
            let list = list.clone();
            if list.is_empty() {
                empty_state(
                    empty_title.clone(),
                    "Everything stays stored locally on your device.".to_string(),
                    palette,
                );
            } else {
                let count = list.len();
                card_container(palette).child(move || {
                    let list = list.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (i, (id, t, path)) in list.iter().cloned().enumerate() {
                                grouped_row(t, palette)
                                    .subtitle(path)
                                    .show_divider(i + 1 < count)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                                    });
                            }
                        });
                });
            }
        })
        .item(move || {
            if filter_mode == 0 {
                section_label("Backup".to_string(), palette);
                action_pill("Create local backup".to_string(), false, palette)
                    .on_click(move || app.with_mut(|s| s.export_backup_to_disk()));
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}
