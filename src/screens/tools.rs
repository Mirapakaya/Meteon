//! S49 Tools using only the custom component kit:
//! Tasks (filters, priority, recurrence, subtasks, AlarmManager reminders, detail sheet),
//! Calendar (unified day agenda: tasks + journal + databases), Journal (search + newest-first),
//! Canvas, Graph, Flashcards, Files/Archive/Trash, Quick Capture, and Workspaces.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::icons::SvgBytes;
use crate::design::tokens::*;
use meteon_core::{
    Route,
    clock::{shift_iso_days, today_iso},
    tasks::{
        Priority, Recurrence, TaskFilter, TaskItem, calendar_day_agenda, filter_and_sort_tasks,
    },
};
use tessera_components::{
    alignment::CrossAxisAlignment,
    boxed::boxed,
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
fn task_row_item(
    app: State<AppState>,
    t: TaskItem,
    is_overdue: bool,
    show_divider: bool,
    p: Palette,
    scale: f32,
) {
    let tid_chk = t.id.clone();
    let tid_open = t.id.clone();
    let title = t.title.clone();
    let done = t.done;
    let (sub_done, sub_total) = t.subtask_progress();
    let mut meta_parts = Vec::new();
    if let Some(d) = &t.due_date
        && !d.is_empty()
    {
        meta_parts.push(d.clone());
    }
    if t.priority != Priority::Medium {
        meta_parts.push(t.priority.label().to_string());
    }
    if t.repeat != Recurrence::None {
        meta_parts.push(t.repeat.label().to_string());
    }
    if sub_total > 0 {
        meta_parts.push(format!("{sub_done}/{sub_total}"));
    }
    let meta = meta_parts.join(" · ");
    let has_rem = t.reminder_at.is_some();

    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let tid_chk = tid_chk.clone();
            let tid_open = tid_open.clone();
            let title = title.clone();
            let meta = meta.clone();
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(TOUCH_MIN)
                        .padding_symmetric(EDGE, SPACE_8),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let tid_chk = tid_chk.clone();
                    let tid_open = tid_open.clone();
                    let title = title.clone();
                    let meta = meta.clone();
                    check_box(done, p).on_click(move || {
                        app.with_mut(|s| s.toggle_task_done(&tid_chk));
                    });
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    surface()
                        .modifier(Modifier::new().weight(1.0))
                        .style(SurfaceStyle::Filled {
                            color: tessera_ui::Color::TRANSPARENT,
                        })
                        .on_click(move || {
                            app.with_mut(|s| {
                                s.selected_task_id = Some(tid_open.clone());
                                s.task_confirm_delete = None;
                            });
                        })
                        .child(move || {
                            let title = title.clone();
                            let meta = meta.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    txt(
                                        title.clone(),
                                        FS_BODY,
                                        400,
                                        if done { p.text_muted } else { p.text },
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                    if !meta.is_empty() {
                                        txt(
                                            meta.clone(),
                                            FS_CAPTION,
                                            400,
                                            if is_overdue { p.danger } else { p.text_muted },
                                            scale,
                                        )
                                        .family("Inter")
                                        .single_line(true);
                                    }
                                });
                        });
                    if has_rem {
                        icon_vec(icons::BELL, Dp(16.0), p.accent);
                    }
                });
            if show_divider {
                hline_inset(p.divider, Dp(48.0));
            }
        });
}

#[tessera]
pub fn tasks_screen(app: State<AppState>, p: Palette, scale: f32) {
    let today = today_iso();
    let (filter, tasks_filtered) = app.with(|s| {
        let f = s.task_filter;
        let list: Vec<TaskItem> = filter_and_sort_tasks(&s.tasks, f, &today)
            .into_iter()
            .cloned()
            .collect();
        (f, list)
    });

    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let today_c = today.clone();
            let tasks_c = tasks_filtered.clone();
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
                            ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.go_back();
                                    });
                                },
                            );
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
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| s.new_task_text = v.clone());
                                            v
                                        },
                                    );
                                });
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            compact_pill_button("Add".into(), true, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    let t = s.new_task_text.clone();
                                    s.add_task(&t);
                                });
                            });
                        });
                })
                .item(move || {
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            for &f in TaskFilter::ALL {
                                chip(f.label().into(), f == filter, p, scale)
                                    .on_click(move || app.with_mut(|s| s.task_filter = f));
                            }
                        });
                })
                .item(move || {
                    let tasks_c = tasks_c.clone();
                    let today_c = today_c.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let tasks_c = tasks_c.clone();
                            let today_c = today_c.clone();
                            if tasks_c.is_empty() {
                                empty_state(
                                    icons::CHECK_SQUARE,
                                    "No tasks here".into(),
                                    "Add a task above or switch filter.".into(),
                                    p,
                                    scale,
                                );
                            } else {
                                grouped_list(p).children(move || {
                                    let len = tasks_c.len();
                                    for (idx, t) in tasks_c.iter().cloned().enumerate() {
                                        let ov = t.is_overdue(&today_c);
                                        task_row_item(app, t, ov, idx + 1 < len, p, scale);
                                    }
                                });
                            }
                            spacer().modifier(Modifier::new().height(Dp(96.0)));
                        });
                });
        });
}

#[tessera]
fn task_detail_body(app: State<AppState>, p: Palette, scale: f32) {
    let data = app.with(|s| {
        let tid = s.selected_task_id.clone()?;
        let t = s.tasks.iter().find(|x| x.id == tid)?.clone();
        let confirm = s.task_confirm_delete.as_deref() == Some(tid.as_str());
        let sub_draft = s.task_subtask_draft.clone();
        Some((t, confirm, sub_draft))
    });
    let Some((t, confirm_del, sub_draft)) = data else {
        return;
    };
    let tid = t.id.clone();
    let tid_notes = tid.clone();
    let tid_due = tid.clone();
    let tid_q = tid.clone();
    let tid_prio = tid.clone();
    let tid_rep = tid.clone();
    let tid_rem = tid.clone();
    let tid_sub = tid.clone();
    let tid_sub_add = tid.clone();
    let tid_del = tid.clone();
    let due_str = t.due_date.clone().unwrap_or_default();
    let subtasks = t.subtasks.clone();
    let cur_prio = t.priority;
    let cur_rep = t.repeat;
    let has_rem = t.reminder_at.is_some();

    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let tid = tid.clone();
            let tid_notes = tid_notes.clone();
            let tid_due = tid_due.clone();
            let tid_q = tid_q.clone();
            let tid_prio = tid_prio.clone();
            let tid_rep = tid_rep.clone();
            let tid_rem = tid_rem.clone();
            let tid_sub = tid_sub.clone();
            let tid_sub_add = tid_sub_add.clone();
            let tid_del = tid_del.clone();
            let due_str = due_str.clone();
            let subtasks = subtasks.clone();
            let sub_draft = sub_draft.clone();
            let title = t.title.clone();
            let notes = t.notes.clone();

            bare_input(title, "Task title…".into(), false, FS_H2, 700, p, scale)
                .family("Inter")
                .sync_key(format!("task-t-{tid}"))
                .single_line(true)
                .on_change(move |v: String| {
                    app.with_mut(|s| s.update_task_title(&tid, &v));
                    v
                });
            hline(p.divider);
            spacer().modifier(Modifier::new().height(SPACE_8));
            bare_input(notes, "Notes…".into(), false, FS_SECTION, 400, p, scale)
                .family("Inter")
                .sync_key(format!("task-n-{tid_notes}"))
                .on_change(move |v: String| {
                    app.with_mut(|s| s.update_task_notes(&tid_notes, &v));
                    v
                });
            hline(p.divider);
            spacer().modifier(Modifier::new().height(SPACE_12));

            txt("Priority".into(), FS_CAPTION, 600, p.text_muted, scale)
                .family("Inter")
                .single_line(true);
            spacer().modifier(Modifier::new().height(Dp(4.0)));
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    for &pr in Priority::ALL {
                        let tid_p = tid_prio.clone();
                        chip(pr.label().into(), pr == cur_prio, p, scale).on_click(move || {
                            app.with_mut(|s| s.set_task_priority(&tid_p, pr));
                        });
                    }
                });
            spacer().modifier(Modifier::new().height(SPACE_12));

            txt(
                "Due date (YYYY-MM-DD)".into(),
                FS_CAPTION,
                600,
                p.text_muted,
                scale,
            )
            .family("Inter")
            .single_line(true);
            bare_input(
                due_str,
                "YYYY-MM-DD".into(),
                false,
                FS_SECTION,
                400,
                p,
                scale,
            )
            .family("Inter")
            .sync_key(format!("task-d-{tid_due}"))
            .single_line(true)
            .on_change(move |v: String| {
                app.with_mut(|s| s.set_task_due_date(&tid_due, &v));
                v
            });
            hline(p.divider);
            spacer().modifier(Modifier::new().height(Dp(6.0)));
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    let td = today_iso();
                    let tm = shift_iso_days(&td, 1).unwrap_or_else(|| td.clone());
                    let wk = shift_iso_days(&td, 7).unwrap_or_else(|| td.clone());
                    for (lbl, val) in [
                        ("Today", td),
                        ("Tomorrow", tm),
                        ("+1 week", wk),
                        ("Clear", String::new()),
                    ] {
                        let tq = tid_q.clone();
                        chip(lbl.into(), false, p, scale).on_click(move || {
                            app.with_mut(|s| s.set_task_due_date(&tq, &val));
                        });
                    }
                });
            spacer().modifier(Modifier::new().height(SPACE_12));

            txt("Repeat".into(), FS_CAPTION, 600, p.text_muted, scale)
                .family("Inter")
                .single_line(true);
            spacer().modifier(Modifier::new().height(Dp(4.0)));
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    for &rep in Recurrence::ALL {
                        let tr = tid_rep.clone();
                        chip(rep.label().into(), rep == cur_rep, p, scale).on_click(move || {
                            app.with_mut(|s| s.set_task_repeat(&tr, rep));
                        });
                    }
                });
            spacer().modifier(Modifier::new().height(SPACE_12));

            txt(
                if has_rem {
                    "Local reminder (scheduled)"
                } else {
                    "Local reminder (AlarmManager)"
                }
                .into(),
                FS_CAPTION,
                600,
                if has_rem { p.accent } else { p.text_muted },
                scale,
            )
            .family("Inter")
            .single_line(true);
            spacer().modifier(Modifier::new().height(Dp(4.0)));
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    for (lbl, secs) in [
                        ("In 1 min", 60_i64),
                        ("In 15 min", 900_i64),
                        ("In 1 hr", 3600_i64),
                        ("In 1 day", 86_400_i64),
                        ("Clear", 0_i64),
                    ] {
                        let tr = tid_rem.clone();
                        chip(lbl.into(), false, p, scale).on_click(move || {
                            app.with_mut(|s| s.set_task_reminder_in(&tr, secs));
                        });
                    }
                });
            spacer().modifier(Modifier::new().height(SPACE_12));

            txt(
                format!("Subtasks ({})", subtasks.len()),
                FS_CAPTION,
                600,
                p.text_muted,
                scale,
            )
            .family("Inter")
            .single_line(true);
            for (idx, (stitle, sdone)) in subtasks.iter().cloned().enumerate() {
                let ts_t = tid_sub.clone();
                let ts_d = tid_sub.clone();
                row()
                    .modifier(Modifier::new().fill_max_width().height(Dp(40.0)))
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let ts_t = ts_t.clone();
                        let ts_d = ts_d.clone();
                        check_box(sdone, p).on_click(move || {
                            app.with_mut(|s| s.toggle_task_subtask(&ts_t, idx));
                        });
                        spacer().modifier(Modifier::new().width(SPACE_8));
                        txt(
                            stitle.clone(),
                            FS_SECTION,
                            400,
                            if sdone { p.text_muted } else { p.text },
                            scale,
                        )
                        .family("Inter")
                        .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        ghost_icon(icons::X, p.text_muted, "Remove".into()).on_click(move || {
                            app.with_mut(|s| s.delete_task_subtask(&ts_d, idx));
                        });
                    });
            }
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let sub_draft = sub_draft.clone();
                    let tid_sub_add = tid_sub_add.clone();
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .children(move || {
                            bare_input(
                                sub_draft.clone(),
                                "Add subtask…".into(),
                                false,
                                FS_SECTION,
                                400,
                                p,
                                scale,
                            )
                            .family("Inter")
                            .sync_key("task-sub-draft".into())
                            .single_line(true)
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.task_subtask_draft = v.clone());
                                v
                            });
                        });
                    text_action("Add".into(), p.accent, scale).on_click(move || {
                        app.with_mut(|s| s.add_task_subtask(&tid_sub_add));
                    });
                });
            hline(p.divider);
            spacer().modifier(Modifier::new().height(SPACE_16));

            if confirm_del {
                destructive_button("Confirm delete task".into(), p, scale).on_click(move || {
                    app.with_mut(|s| s.delete_task_cmd(&tid_del));
                });
            } else {
                destructive_button("Delete task".into(), p, scale).on_click(move || {
                    app.with_mut(|s| s.task_confirm_delete = Some(tid_del.clone()));
                });
            }
            spacer().modifier(Modifier::new().height(SPACE_12));
        });
}

#[tessera]
fn task_detail_sheet(app: State<AppState>, p: Palette, scale: f32) {
    let title = app.with(|s| {
        let tid = s.selected_task_id.as_ref()?;
        s.tasks
            .iter()
            .find(|t| &t.id == tid)
            .map(|t| t.title.clone())
    });
    let Some(t) = title else {
        return;
    };
    bottom_sheet(p, scale)
        .title(if t.trim().is_empty() {
            "Task".into()
        } else {
            t
        })
        .on_dismiss(move || {
            app.with_mut(|s| {
                s.selected_task_id = None;
                s.task_confirm_delete = None;
            });
        })
        .children(move || {
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(480.0)))
                .item(move || {
                    task_detail_body(app, p, scale);
                });
        });
}

#[tessera]
pub fn calendar_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (y, m, sel, agenda) = app.with(|s| {
        let ag = calendar_day_agenda(&s.calendar_selected_date, &s.tasks, &s.pages, &s.databases);
        (
            s.calendar_year,
            s.calendar_month,
            s.calendar_selected_date.clone(),
            ag,
        )
    });
    let sel_hdr = sel.clone();
    let sel_j = sel.clone();
    let sel_t = sel.clone();

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || tool_header("Calendar".into(), app, p, scale))
        .item(move || {
            let sel = sel.clone();
            grouped_list(p).children(move || {
                let sel = sel.clone();
                column()
                    .modifier(Modifier::new().padding_all(SPACE_16))
                    .children(move || {
                        date_picker_grid(y, m, sel.clone(), today_iso(), p, scale)
                            .on_prev(move || app.with_mut(|s| s.shift_calendar_month(-1)))
                            .on_next(move || app.with_mut(|s| s.shift_calendar_month(1)))
                            .on_pick(move |iso: String| {
                                app.with_mut(|s| s.calendar_selected_date = iso);
                            });
                    });
            });
        })
        .item(move || {
            let sel_hdr = sel_hdr.clone();
            let sel_j = sel_j.clone();
            let sel_t = sel_t.clone();
            let agenda = agenda.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let sel_hdr = sel_hdr.clone();
                    let sel_j = sel_j.clone();
                    let sel_t = sel_t.clone();
                    let agenda = agenda.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let sel_j = sel_j.clone();
                            let sel_t = sel_t.clone();
                            txt(sel_hdr.clone(), FS_SHEET_TITLE, 600, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            text_action("Journal".into(), p.accent, scale).on_click(move || {
                                app.with_mut(|s| s.open_or_create_journal_for(&sel_j));
                            });
                            text_action("+ Task".into(), p.accent, scale).on_click(move || {
                                app.with_mut(|s| {
                                    s.calendar_selected_date = sel_t.clone();
                                    s.navigate(Route::Tasks);
                                });
                            });
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    let has_any = !agenda.tasks.is_empty()
                        || !agenda.journal_pages.is_empty()
                        || !agenda.db_rows.is_empty();
                    if !has_any {
                        empty_state(
                            icons::CALENDAR,
                            "Nothing scheduled".into(),
                            "Tasks, journal entries, and dated database rows appear here.".into(),
                            p,
                            scale,
                        );
                    } else {
                        grouped_list(p).children(move || {
                            let agenda = agenda.clone();
                            let total = agenda.tasks.len()
                                + agenda.journal_pages.len()
                                + agenda.db_rows.len();
                            let mut seen = 0usize;
                            for t in agenda.tasks.iter().cloned() {
                                seen += 1;
                                task_row_item(app, t, false, seen < total, p, scale);
                            }
                            for (pid, ptitle) in agenda.journal_pages.iter().cloned() {
                                seen += 1;
                                list_row(ptitle, true, false, seen < total, p, scale)
                                    .leading_svg(icons::BOOK_OPEN)
                                    .subtitle("Journal".into())
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(pid.clone())));
                                    });
                            }
                            for (db_id, db_name, rtitle) in agenda.db_rows.iter().cloned() {
                                seen += 1;
                                list_row(rtitle, true, false, seen < total, p, scale)
                                    .leading_svg(icons::DATABASE)
                                    .subtitle(db_name)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.navigate(Route::Database(db_id.clone()));
                                        });
                                    });
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });
        });
}

#[tessera]
pub fn journal_screen(app: State<AppState>, p: Palette, scale: f32) {
    let entries: Vec<(String, String, String)> = app.with(|s| {
        let q = s.journal_query.trim().to_lowercase();
        let mut list: Vec<(String, String, String)> = s
            .pages
            .iter()
            .filter(|pg| pg.daily_date.is_some() && pg.is_live())
            .filter(|pg| {
                if q.is_empty() {
                    return true;
                }
                pg.display_title().to_lowercase().contains(&q)
                    || pg
                        .daily_date
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&q)
            })
            .map(|pg| {
                (
                    pg.id.clone(),
                    pg.display_title().to_string(),
                    pg.daily_date.clone().unwrap_or_default(),
                )
            })
            .collect();
        list.sort_by(|a, b| b.2.cmp(&a.2));
        list
    });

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
            let today = today_iso();
            primary_button(format!("Open today ({today})"), true, p, scale).on_click(move || {
                app.with_mut(|s| {
                    s.open_or_create_today_journal();
                });
            });
        })
        .item(move || {
            let entries = entries.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let entries = entries.clone();
                    if entries.is_empty() {
                        empty_state(
                            icons::BOOK_OPEN,
                            "No matching entries".into(),
                            "Start writing today's reflection.".into(),
                            p,
                            scale,
                        );
                    } else {
                        grouped_list(p).children(move || {
                            let len = entries.len();
                            for (idx, (id, t, date)) in entries.iter().cloned().enumerate() {
                                list_row(t, true, false, idx + 1 < len, p, scale)
                                    .leading_svg(icons::CALENDAR)
                                    .subtitle(date)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(id.clone())));
                                    });
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });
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
                    });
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
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())));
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
                            });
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
                                            });
                                        });
                                });
                            if idx + 1 < len {
                                hline_inset(p.divider, EDGE);
                            }
                        } else {
                            list_row(t, true, false, idx + 1 < len, p, scale)
                                .leading_svg(icons::FILE_TEXT)
                                .on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(id.clone())));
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
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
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
                });
        })
        .item(move || {
            let rename_draft = rename_draft.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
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
                        });
                    });
                });
        })
        .item(move || {
            let new_name = new_name.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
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
                        });
                    });
                });
        })
        .item(move || {
            let del_confirm = del_confirm.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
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
        });
}

#[tessera]
pub fn task_overlays(app: State<AppState>, p: Palette, scale: f32) {
    if app.with(|s| s.selected_task_id.is_some()) {
        task_detail_sheet(app, p, scale);
    }
}
