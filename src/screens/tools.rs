//! S49 Tools using only the custom component kit.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    Route,
    tasks::{Priority, Recurrence, TaskItem},
};
use tessera_components::{
    alignment::CrossAxisAlignment,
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
use tessera_ui::{Callback, CallbackWith, Dp, Modifier, State, tessera};

fn tool_header(title: String, app: State<AppState>, p: Palette, scale: f32) {
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            ghost_icon(
                icons::CHEVRON_LEFT,
                p.text,
                "Back".into(),
                Some(Callback::new(move || {
                    app.with_mut(|s| {
                        s.go_back();
                    });
                })),
            );
            spacer().modifier(Modifier::new().width(SPACE_8));
            txt(
                title.clone(),
                FS_H1,
                700,
                p.text,
                Some("Inter"),
                Some(true),
                scale,
            );
        });
}

#[tessera]
pub fn tasks_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(
                        icons::CHEVRON_LEFT,
                        p.text,
                        "Back".into(),
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.go_back();
                            });
                        })),
                    );
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt(
                        "Tasks".into(),
                        FS_H1,
                        700,
                        p.text,
                        Some("Inter"),
                        Some(true),
                        scale,
                    );
                    spacer().modifier(Modifier::new().weight(1.0));
                    text_action(
                        "Calendar".into(),
                        p.accent,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| s.navigate(Route::Calendar))
                        })),
                    );
                });
        })
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .children(move || {
                            let draft = app.with(|s| s.new_task_text.clone());
                            clean_input(
                                draft,
                                "New task…".into(),
                                false,
                                true,
                                false,
                                FS_BODY,
                                Some("Inter"),
                                p,
                                scale,
                                Some(CallbackWith::new(move |v: String| {
                                    app.with_mut(|s| s.new_task_text = v.clone());
                                    v
                                })),
                            );
                        });
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    compact_pill_button(
                        "Add".into(),
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                let t = s.new_task_text.trim().to_string();
                                if !t.is_empty() {
                                    s.tasks.push(TaskItem {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        page_id: None,
                                        title: t,
                                        notes: String::new(),
                                        done: false,
                                        priority: Priority::Medium,
                                        due_date: Some(meteon_core::clock::today_iso()),
                                        start_date: None,
                                        repeat: Recurrence::None,
                                        reminder_at: None,
                                        tags: Vec::new(),
                                        subtasks: Vec::new(),
                                        depends_on: Vec::new(),
                                    });
                                    s.new_task_text.clear();
                                    s.persist_workspace();
                                }
                            });
                        })),
                    );
                });
        })
        .item(move || {
            if app.with(|s| s.tasks.is_empty()) {
                empty_state(
                    icons::CHECK_SQUARE,
                    "No tasks yet".into(),
                    "Add a task above to track local to-dos.".into(),
                    p,
                    scale,
                );
            } else {
                grouped_list(p, move || {
                    let tasks = app.with(|s| s.tasks.clone());
                    let len = tasks.len();
                    for (idx, t) in tasks.into_iter().enumerate() {
                        let tid = t.id.clone();
                        let title = t.title.clone();
                        let due = t.due_date.clone();
                        let done = t.done;
                        row()
                            .modifier(
                                Modifier::new()
                                    .fill_max_width()
                                    .height(TOUCH_MIN)
                                    .padding_symmetric(EDGE, SPACE_8),
                            )
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                let tid = tid.clone();
                                let title = title.clone();
                                let due = due.clone();
                                check_box(
                                    done,
                                    p,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| {
                                            if let Some(item) =
                                                s.tasks.iter_mut().find(|x| x.id == tid)
                                            {
                                                item.done = !item.done;
                                            }
                                            s.persist_workspace();
                                        });
                                    })),
                                );
                                spacer().modifier(Modifier::new().width(SPACE_12));
                                column().modifier(Modifier::new().weight(1.0)).children(
                                    move || {
                                        txt(
                                            title.clone(),
                                            FS_BODY,
                                            400,
                                            if done { p.text_muted } else { p.text },
                                            Some("Inter"),
                                            Some(true),
                                            scale,
                                        );
                                        if let Some(d) = due.clone() {
                                            txt(
                                                d,
                                                FS_CAPTION,
                                                400,
                                                p.text_muted,
                                                Some("Inter"),
                                                Some(true),
                                                scale,
                                            );
                                        }
                                    },
                                );
                            });
                        if idx + 1 < len {
                            hline_inset(p.divider, Dp(48.0));
                        }
                    }
                });
            }
            spacer().modifier(Modifier::new().height(Dp(96.0)));
        });
}

#[tessera]
pub fn calendar_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Calendar".into(), app, p, scale))
        .item(move || {
            grouped_list(p, move || {
                column()
                    .modifier(Modifier::new().padding_all(SPACE_16))
                    .children(move || {
                        let (y, m, sel) = app.with(|s| {
                            (
                                s.calendar_year,
                                s.calendar_month,
                                s.calendar_selected_date.clone(),
                            )
                        });
                        date_picker_grid(
                            y,
                            m,
                            sel,
                            meteon_core::clock::today_iso(),
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| {
                                    if s.calendar_month == 1 {
                                        s.calendar_month = 12;
                                        s.calendar_year -= 1;
                                    } else {
                                        s.calendar_month -= 1;
                                    }
                                })
                            })),
                            Some(Callback::new(move || {
                                app.with_mut(|s| {
                                    if s.calendar_month == 12 {
                                        s.calendar_month = 1;
                                        s.calendar_year += 1;
                                    } else {
                                        s.calendar_month += 1;
                                    }
                                })
                            })),
                            Some(CallbackWith::new(move |iso: String| {
                                app.with_mut(|s| s.calendar_selected_date = iso)
                            })),
                        );
                    });
            });
        });
}

#[tessera]
pub fn journal_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Journal".into(), app, p, scale))
        .item(move || {
            let q = app.with(|s| s.journal_query.clone());
            clean_input(
                q,
                "Search journal entries…".into(),
                false,
                true,
                false,
                FS_BODY,
                Some("Inter"),
                p,
                scale,
                Some(CallbackWith::new(move |v: String| {
                    app.with_mut(|s| s.journal_query = v.clone());
                    v
                })),
            );
        })
        .item(move || {
            let today = meteon_core::clock::today_iso();
            primary_button(
                format!("Open today ({today})"),
                true,
                p,
                scale,
                Some(Callback::new(move || {
                    app.with_mut(|s| {
                        s.open_or_create_today_journal();
                    });
                })),
            );
        })
        .item(move || {
            let empty = app.with(|s| {
                s.pages
                    .iter()
                    .filter(|pg| pg.daily_date.is_some() && pg.is_live())
                    .count()
                    == 0
            });
            if empty {
                empty_state(
                    icons::BOOK_OPEN,
                    "No journal entries".into(),
                    "Start writing today's reflection.".into(),
                    p,
                    scale,
                );
            } else {
                grouped_list(p, move || {
                    let entries: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|pg| pg.daily_date.is_some() && pg.is_live())
                            .map(|pg| (pg.id.clone(), pg.display_title().to_string()))
                            .collect()
                    });
                    let len = entries.len();
                    for (idx, (id, t)) in entries.into_iter().enumerate() {
                        list_row(
                            t,
                            None,
                            Some(icons::CALENDAR),
                            None,
                            None,
                            true,
                            false,
                            idx + 1 < len,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            })),
                        );
                    }
                });
            }
            spacer().modifier(Modifier::new().height(Dp(96.0)));
        });
}

#[tessera]
pub fn canvas_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Canvas".into(), app, p, scale))
        .item(move || {
            row().children(move || {
                compact_pill_button(
                    "+ Card".into(),
                    false,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            let id = uuid::Uuid::new_v4().to_string();
                            s.canvas_doc.nodes.push(meteon_core::canvas::CanvasNode {
                                id,
                                kind: "text".into(),
                                x: 20.0 + (s.canvas_doc.nodes.len() as f32) * 18.0,
                                y: 20.0,
                                width: 160.0,
                                height: 80.0,
                                text: "New note".into(),
                                color: None,
                            });
                            s.persist_workspace();
                        })
                    })),
                );
            });
        })
        .item(move || {
            surface()
                .modifier(Modifier::new().fill_max_width().height(Dp(420.0)))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_12))
                .child(move || {
                    column()
                        .modifier(Modifier::new().padding_all(SPACE_16))
                        .children(move || {
                            let nodes = app.with(|s| s.canvas_doc.nodes.clone());
                            if nodes.is_empty() {
                                empty_state(
                                    icons::LAYOUT_GRID,
                                    "Blank canvas".into(),
                                    "Tap + Card to add spatial notes.".into(),
                                    p,
                                    scale,
                                );
                            } else {
                                flow_row()
                                    .item_spacing(SPACE_12)
                                    .line_spacing(SPACE_12)
                                    .children(move || {
                                        let nodes = app.with(|s| s.canvas_doc.nodes.clone());
                                        for n in nodes {
                                            let tx = n.text.clone();
                                            surface()
                                                .modifier(Modifier::new().width(Dp(150.0)))
                                                .style(SurfaceStyle::FilledOutlined {
                                                    fill_color: p.pill,
                                                    border_color: p.divider,
                                                    border_width: Dp(1.0),
                                                })
                                                .shape(Shape::rounded_rectangle(RADIUS_8))
                                                .child(move || {
                                                    let tx = tx.clone();
                                                    column()
                                                        .modifier(
                                                            Modifier::new().padding_all(SPACE_12),
                                                        )
                                                        .children(move || {
                                                            txt(
                                                                tx.clone(),
                                                                FS_SECTION,
                                                                500,
                                                                p.text,
                                                                Some("Inter"),
                                                                Some(false),
                                                                scale,
                                                            );
                                                        });
                                                });
                                        }
                                    });
                            }
                        });
                });
        });
}

#[tessera]
pub fn graph_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Graph".into(), app, p, scale))
        .item(move || {
            if app.with(|s| s.pages.iter().all(|x| !x.is_live())) {
                empty_state(
                    icons::GIT_BRANCH,
                    "No linked pages yet".into(),
                    "Use [[links]] inside pages to grow your graph.".into(),
                    p,
                    scale,
                );
            } else {
                grouped_list(p, move || {
                    let pages: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|x| x.is_live())
                            .map(|x| (x.id.clone(), x.display_title().to_string()))
                            .collect()
                    });
                    let len = pages.len();
                    for (idx, (id, t)) in pages.into_iter().enumerate() {
                        list_row(
                            t,
                            Some("Node".into()),
                            Some(icons::GIT_BRANCH),
                            None,
                            None,
                            true,
                            false,
                            idx + 1 < len,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            })),
                        );
                    }
                });
            }
        });
}

#[tessera]
pub fn flashcards_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Flashcards".into(), app, p, scale))
        .item(move || {
            grouped_list(p, move || {
                column()
                    .modifier(Modifier::new().padding_all(SPACE_16))
                    .children(move || {
                        let (q, a) =
                            app.with(|s| (s.flashcard_new_q.clone(), s.flashcard_new_a.clone()));
                        clean_input(
                            q,
                            "Question…".into(),
                            false,
                            true,
                            false,
                            FS_BODY,
                            Some("Inter"),
                            p,
                            scale,
                            Some(CallbackWith::new(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_q = v.clone());
                                v
                            })),
                        );
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        clean_input(
                            a,
                            "Answer…".into(),
                            false,
                            true,
                            false,
                            FS_BODY,
                            Some("Inter"),
                            p,
                            scale,
                            Some(CallbackWith::new(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_a = v.clone());
                                v
                            })),
                        );
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button(
                            "Add card".into(),
                            true,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| {
                                    let q = s.flashcard_new_q.trim().to_string();
                                    let a = s.flashcard_new_a.trim().to_string();
                                    if !q.is_empty() && !a.is_empty() {
                                        s.flashcards.push(meteon_core::flashcards::Flashcard {
                                            id: uuid::Uuid::new_v4().to_string(),
                                            deck: "General".into(),
                                            question: q,
                                            answer: a,
                                            interval_days: 1,
                                            ease: 2.5,
                                            reps: 0,
                                            due_at: meteon_core::clock::now_unix(),
                                        });
                                        s.flashcard_new_q.clear();
                                        s.flashcard_new_a.clear();
                                        s.persist_workspace();
                                    }
                                })
                            })),
                        );
                    });
            });
        })
        .item(move || {
            if app.with(|s| s.flashcards.is_empty()) {
                empty_state(
                    icons::LAYERS,
                    "No flashcards yet".into(),
                    "Create cards above for spaced repetition.".into(),
                    p,
                    scale,
                );
            } else {
                grouped_list(p, move || {
                    let cards = app.with(|s| s.flashcards.clone());
                    let len = cards.len();
                    for (idx, c) in cards.into_iter().enumerate() {
                        list_row(
                            c.question,
                            Some(c.answer),
                            Some(icons::LAYERS),
                            None,
                            None,
                            false,
                            false,
                            idx + 1 < len,
                            p,
                            scale,
                            None,
                        );
                    }
                });
            }
        });
}

#[tessera]
pub fn files_screen(app: State<AppState>, title: String, mode: u8, p: Palette, scale: f32) {
    let t_hdr = title.clone();
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header(t_hdr.clone(), app, p, scale))
        .item(move || {
            let empty = app.with(|s| {
                s.pages
                    .iter()
                    .filter(|pg| match mode {
                        0 => pg.is_live(),
                        1 => pg.archived_at.is_some() && pg.trashed_at.is_none(),
                        _ => pg.trashed_at.is_some(),
                    })
                    .count()
                    == 0
            });
            if empty {
                empty_state(
                    if mode == 2 {
                        icons::TRASH_2
                    } else {
                        icons::FOLDER_OPEN
                    },
                    "Nothing here".into(),
                    "Pages in this section appear here.".into(),
                    p,
                    scale,
                );
            } else {
                grouped_list(p, move || {
                    let list: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|pg| match mode {
                                0 => pg.is_live(),
                                1 => pg.archived_at.is_some() && pg.trashed_at.is_none(),
                                _ => pg.trashed_at.is_some(),
                            })
                            .map(|pg| (pg.id.clone(), pg.display_title().to_string()))
                            .collect()
                    });
                    let len = list.len();
                    for (idx, (id, t)) in list.into_iter().enumerate() {
                        list_row(
                            t,
                            None,
                            Some(icons::FILE_TEXT),
                            None,
                            None,
                            true,
                            false,
                            idx + 1 < len,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            })),
                        );
                    }
                });
            }
        });
}

pub fn simple_tool_screen(
    app: State<AppState>,
    title: String,
    svg: &'static [u8],
    msg: String,
    p: Palette,
    scale: f32,
) {
    let t1 = title.clone();
    let t2 = title;
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header(t1.clone(), app, p, scale))
        .item(move || empty_state(svg, t2.clone(), msg.clone(), p, scale));
}

#[tessera]
pub fn quick_capture_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Quick capture".into(), app, p, scale))
        .item(move || {
            grouped_list(p, move || {
                column()
                    .modifier(Modifier::new().padding_all(SPACE_16))
                    .children(move || {
                        let draft = app.with(|s| s.quick_capture_text.clone());
                        clean_input(
                            draft,
                            "Jot down an idea…".into(),
                            false,
                            false,
                            false,
                            FS_BODY,
                            Some("Inter"),
                            p,
                            scale,
                            Some(CallbackWith::new(move |v: String| {
                                app.with_mut(|s| s.quick_capture_text = v.clone());
                                v
                            })),
                        );
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button(
                            "Save note".into(),
                            true,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.save_quick_capture())
                            })),
                        );
                    });
            });
        });
}
