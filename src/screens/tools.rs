//! S49 Tools using only the custom component kit.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::icons::SvgBytes;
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
        scrollable::ScrollBarBehavior,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
fn tool_header(title: String, app: State<AppState>, p: Palette, scale: f32) {
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                app.with_mut(|s| {
                    s.go_back();
                });
            });
            spacer().modifier(Modifier::new().width(SPACE_8));
            txt(title.clone(), FS_H1, 700, p.text, scale)
                .family("Inter")
                .single_line(true);
        });
}

#[tessera]
pub fn tasks_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                        app.with_mut(|s| {
                            s.go_back();
                        });
                    });
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt("Tasks".into(), FS_H1, 700, p.text, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().weight(1.0));
                    text_action("Calendar".into(), p.accent, scale)
                        .on_click(move || app.with_mut(|s| s.navigate(Route::Calendar)));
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
                                p,
                                scale,
                            )
                            .family("Inter")
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.new_task_text = v.clone());
                                v
                            });
                        });
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    compact_pill_button("Add".into(), true, p, scale).on_click(move || {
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
                    });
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
                grouped_list(p).children(move || {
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
                                check_box(done, p).on_click(move || {
                                    app.with_mut(|s| {
                                        if let Some(item) = s.tasks.iter_mut().find(|x| x.id == tid)
                                        {
                                            item.done = !item.done;
                                        }
                                        s.persist_workspace();
                                    });
                                });
                                spacer().modifier(Modifier::new().width(SPACE_12));
                                column().modifier(Modifier::new().weight(1.0)).children(
                                    move || {
                                        txt(
                                            title.clone(),
                                            FS_BODY,
                                            400,
                                            if done { p.text_muted } else { p.text },
                                            scale,
                                        )
                                        .family("Inter")
                                        .single_line(true);
                                        if let Some(d) = due.clone() {
                                            txt(d, FS_CAPTION, 400, p.text_muted, scale)
                                                .family("Inter")
                                                .single_line(true);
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
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Calendar".into(), app, p, scale))
        .item(move || {
            grouped_list(p).children(move || {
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
                        date_picker_grid(y, m, sel, meteon_core::clock::today_iso(), p, scale)
                            .on_prev(move || {
                                app.with_mut(|s| {
                                    if s.calendar_month == 1 {
                                        s.calendar_month = 12;
                                        s.calendar_year -= 1;
                                    } else {
                                        s.calendar_month -= 1;
                                    }
                                })
                            })
                            .on_next(move || {
                                app.with_mut(|s| {
                                    if s.calendar_month == 12 {
                                        s.calendar_month = 1;
                                        s.calendar_year += 1;
                                    } else {
                                        s.calendar_month += 1;
                                    }
                                })
                            })
                            .on_pick(move |iso: String| {
                                app.with_mut(|s| s.calendar_selected_date = iso)
                            });
                    });
            });
        });
}

#[tessera]
pub fn journal_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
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
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.journal_query = v.clone());
                v
            });
        })
        .item(move || {
            let today = meteon_core::clock::today_iso();
            primary_button(format!("Open today ({today})"), true, p, scale).on_click(move || {
                app.with_mut(|s| {
                    s.open_or_create_today_journal();
                });
            });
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
                grouped_list(p).children(move || {
                    let entries: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|pg| pg.daily_date.is_some() && pg.is_live())
                            .map(|pg| (pg.id.clone(), pg.display_title().to_string()))
                            .collect()
                    });
                    let len = entries.len();
                    for (idx, (id, t)) in entries.into_iter().enumerate() {
                        list_row(t, true, false, idx + 1 < len, p, scale)
                            .leading_svg(icons::CALENDAR)
                            .on_click(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            });
                    }
                });
            }
            spacer().modifier(Modifier::new().height(Dp(96.0)));
        });
}

#[tessera]
pub fn canvas_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Canvas".into(), app, p, scale))
        .item(move || {
            row().children(move || {
                compact_pill_button("+ Card".into(), false, p, scale).on_click(move || {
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
                });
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
                                                                scale,
                                                            )
                                                            .family("Inter")
                                                            .single_line(false);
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
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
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
                grouped_list(p).children(move || {
                    let pages: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|x| x.is_live())
                            .map(|x| (x.id.clone(), x.display_title().to_string()))
                            .collect()
                    });
                    let len = pages.len();
                    for (idx, (id, t)) in pages.into_iter().enumerate() {
                        list_row(t, true, false, idx + 1 < len, p, scale)
                            .subtitle("Node".into())
                            .leading_svg(icons::GIT_BRANCH)
                            .on_click(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            });
                    }
                });
            }
        });
}

#[tessera]
pub fn flashcards_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Flashcards".into(), app, p, scale))
        .item(move || {
            grouped_list(p).children(move || {
                column()
                    .modifier(Modifier::new().padding_all(SPACE_16))
                    .children(move || {
                        let (q, a) =
                            app.with(|s| (s.flashcard_new_q.clone(), s.flashcard_new_a.clone()));
                        clean_input(q, "Question…".into(), false, true, false, FS_BODY, p, scale)
                            .family("Inter")
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_q = v.clone());
                                v
                            });
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        clean_input(a, "Answer…".into(), false, true, false, FS_BODY, p, scale)
                            .family("Inter")
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.flashcard_new_a = v.clone());
                                v
                            });
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button("Add card".into(), true, p, scale).on_click(move || {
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
                        });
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
                grouped_list(p).children(move || {
                    let cards = app.with(|s| s.flashcards.clone());
                    let len = cards.len();
                    for (idx, c) in cards.into_iter().enumerate() {
                        list_row(c.question, false, false, idx + 1 < len, p, scale)
                            .subtitle(c.answer)
                            .leading_svg(icons::LAYERS);
                    }
                });
            }
        });
}

#[tessera]
pub fn files_screen(app: State<AppState>, title: String, mode: u8, p: Palette, scale: f32) {
    let t_hdr = title.clone();
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            let t_hdr = t_hdr.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    tool_header(t_hdr.clone(), app, p, scale);
                    if mode == 2 && app.with(|s| s.pages.iter().any(|pg| pg.trashed_at.is_some())) {
                        spacer().modifier(Modifier::new().weight(1.0));
                        text_action("Empty Trash".into(), p.danger, scale).on_click(move || {
                            app.with_mut(|s| s.confirm_empty_trash = true);
                        });
                    }
                });
        })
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
                grouped_list(p).children(move || {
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
                        if mode == 2 {
                            let id_res = id.clone();
                            let id_del = id.clone();
                            row()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .padding_symmetric(EDGE, SPACE_8),
                                )
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    icon_vec(icons::FILE_TEXT, ICON_SIZE, p.text_muted);
                                    spacer().modifier(Modifier::new().width(SPACE_12));
                                    txt(t.clone(), FS_BODY, 400, p.text, scale)
                                        .family("Inter")
                                        .single_line(true);
                                    spacer().modifier(Modifier::new().weight(1.0));
                                    let id_res_c = id_res.clone();
                                    let id_del_c = id_del.clone();
                                    text_action("Restore".into(), p.accent, scale).on_click(
                                        move || app.with_mut(|s| s.restore_page_cmd(&id_res_c)),
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_12));
                                    ghost_icon(icons::TRASH_2, p.danger, "Delete forever".into())
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.confirm_delete_forever = Some(id_del_c.clone());
                                            })
                                        });
                                });
                            if idx + 1 < len {
                                hline_inset(p.divider, EDGE);
                            }
                        } else {
                            list_row(t, true, false, idx + 1 < len, p, scale)
                                .leading_svg(icons::FILE_TEXT)
                                .on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                                });
                        }
                    }
                });
            }
        });
}

#[tessera]
pub fn simple_tool_screen(
    app: State<AppState>,
    title: String,
    #[prop(into)] svg: SvgBytes,
    msg: String,
    p: Palette,
    scale: f32,
) {
    let t1 = title.clone();
    let t2 = title;
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header(t1.clone(), app, p, scale))
        .item(move || empty_state(svg.0, t2.clone(), msg.clone(), p, scale));
}

#[tessera]
pub fn quick_capture_screen(app: State<AppState>, p: Palette, scale: f32) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Quick capture".into(), app, p, scale))
        .item(move || {
            grouped_list(p).children(move || {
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
                            p,
                            scale,
                        )
                        .family("Inter")
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.quick_capture_text = v.clone());
                            v
                        });
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button("Save note".into(), true, p, scale)
                            .on_click(move || app.with_mut(|s| s.save_quick_capture()));
                    });
            });
        });
}

#[tessera]
pub fn workspaces_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (active_dir, active_name, vaults, new_name, rename_draft, del_confirm) = app.with(|s| {
        (
            s.vault_dir.clone(),
            s.prefs.profile.workspace_name.clone(),
            s.registry.recent_vaults.clone(),
            s.new_ws_name.clone(),
            s.ws_rename_draft.clone(),
            s.ws_delete_confirm.clone(),
        )
    });
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            tool_header("Workspaces".into(), app, p, scale);
        })
        .item(move || {
            let active_dir = active_dir.clone();
            let active_name = active_name.clone();
            let vaults = vaults.clone();
            txt("Local vaults".into(), FS_SECTION, 600, p.text_muted, scale)
                .family("Inter")
                .single_line(true);
            spacer().modifier(Modifier::new().height(SPACE_6));
            grouped_list(p).children(move || {
                let len = vaults.len();
                for (idx, vpath) in vaults.iter().cloned().enumerate() {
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
                    list_row(lbl, false, false, idx + 1 < len, p, scale)
                        .subtitle(if is_act {
                            "Active workspace".into()
                        } else {
                            "Tap to switch".into()
                        })
                        .leading_svg(if is_act { icons::CHECK } else { icons::FOLDER })
                        .on_click(move || {
                            if !is_act {
                                app.with_mut(|s| s.switch_vault(vp.clone()));
                            }
                        });
                }
            });
        })
        .item(move || {
            let rename_draft = rename_draft.clone();
            txt(
                "Rename active workspace".into(),
                FS_SECTION,
                600,
                p.text_muted,
                scale,
            )
            .family("Inter")
            .single_line(true);
            spacer().modifier(Modifier::new().height(SPACE_6));
            clean_input(
                rename_draft.clone(),
                "New workspace name…".into(),
                false,
                true,
                false,
                FS_BODY,
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.ws_rename_draft = v.clone());
                v
            });
            spacer().modifier(Modifier::new().height(SPACE_6));
            compact_pill_button(
                "Save name".into(),
                !rename_draft.trim().is_empty(),
                p,
                scale,
            )
            .on_click(move || {
                app.with_mut(|s| {
                    let n = s.ws_rename_draft.clone();
                    s.rename_active_workspace(&n);
                })
            });
        })
        .item(move || {
            let new_name = new_name.clone();
            txt(
                "Create workspace".into(),
                FS_SECTION,
                600,
                p.text_muted,
                scale,
            )
            .family("Inter")
            .single_line(true);
            spacer().modifier(Modifier::new().height(SPACE_6));
            clean_input(
                new_name.clone(),
                "Workspace name…".into(),
                false,
                true,
                false,
                FS_BODY,
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.new_ws_name = v.clone());
                v
            });
            spacer().modifier(Modifier::new().height(SPACE_6));
            primary_button(
                "Create & switch".into(),
                !new_name.trim().is_empty(),
                p,
                scale,
            )
            .on_click(move || {
                app.with_mut(|s| {
                    let n = s.new_ws_name.clone();
                    s.create_local_workspace(&n);
                })
            });
        })
        .item(move || {
            let del_confirm = del_confirm.clone();
            txt(
                "Delete active workspace".into(),
                FS_SECTION,
                600,
                p.danger,
                scale,
            )
            .family("Inter")
            .single_line(true);
            spacer().modifier(Modifier::new().height(SPACE_6));
            clean_input(
                del_confirm,
                "Type exact workspace name…".into(),
                false,
                true,
                false,
                FS_BODY,
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.ws_delete_confirm = v.clone());
                v
            });
            spacer().modifier(Modifier::new().height(SPACE_6));
            destructive_button("Delete workspace".into(), p, scale).on_click(move || {
                app.with_mut(|s| s.delete_active_workspace_confirmed());
            });
            spacer().modifier(Modifier::new().height(SPACE_24));
        });
}
