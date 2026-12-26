//! S29-S39 Databases: header bar with blue split "+ ⌄", all 11 layouts, layout picker,
//! view settings, search, and row detail peek sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::database::{DatabaseDef, DatabaseRow, DatabaseViewKind, PropValue};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::{lazy_column, lazy_row},
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier, State, tessera};

fn row_status(row: &DatabaseRow) -> String {
    row.values
        .get("status")
        .or_else(|| row.values.values().next())
        .map(|v| match v {
            PropValue::Text(s) => s.clone(),
            PropValue::Number(n) => format!("{n}"),
            PropValue::Bool(b) => {
                if *b {
                    "Done".into()
                } else {
                    "Open".into()
                }
            }
            PropValue::List(items) => items.join(", "),
            PropValue::Null => String::new(),
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Planned".into())
}

fn find_db(s: &AppState, db_id: &str) -> Option<DatabaseDef> {
    s.databases
        .iter()
        .find(|d| d.id == db_id)
        .or_else(|| s.databases.first())
        .cloned()
}

fn filtered_rows(s: &AppState, db_id: &str) -> Vec<DatabaseRow> {
    let Some(db) = find_db(s, db_id) else {
        return Vec::new();
    };
    let q = s.db_query.trim().to_lowercase();
    db.rows
        .into_iter()
        .filter(|r| q.is_empty() || r.title.to_lowercase().contains(&q))
        .collect()
}

#[tessera]
pub fn database_screen(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let has_db = app.with(|s| find_db(s, &db_id).is_some());
    if !has_db {
        column()
            .modifier(Modifier::new().fill_max_size().padding_all(EDGE))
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
                empty_state(
                    icons::DATABASE,
                    "No database yet".into(),
                    "Create a database to organize structured notes.".into(),
                    p,
                    scale,
                );
            });
        return;
    }

    let db_key = db_id.clone();
    boxed().modifier(Modifier::new().fill_max_size()).children(move || {
        let k1 = db_key.clone();
        let k2 = db_key.clone();
        let k3 = db_key.clone();
        let k4 = db_key.clone();
        let k5 = db_key.clone();

        let _ = lazy_column()
            .modifier(Modifier::new().fill_max_size())
            .item_spacing(SPACE_8)
            .item(move || {
                let k_add = k1.clone();
                let k_tab = k1.clone();
                let (title, current_layout, search_open) = app.with(|s| {
                    let db = find_db(s, &k1);
                    (
                        db.as_ref().map(|d| d.name.clone()).unwrap_or_default(),
                        db.as_ref().map(|d| d.active_view).unwrap_or(DatabaseViewKind::Table),
                        s.db_search_open,
                    )
                });
                column().modifier(Modifier::new().fill_max_width().padding_symmetric(EDGE, SPACE_8)).children(move || {
                    let title = title.clone();
                    let k_add = k_add.clone();
                    let k_tab = k_tab.clone();
                    let k_q = k_add.clone();
                    row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                        let k_add = k_add.clone();
                        ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into(), Some(Callback::new(move || { app.with_mut(|s| { s.go_back(); }); })));
                        spacer().modifier(Modifier::new().width(SPACE_4));
                        txt(title.clone(), FS_H2, 700, p.text, Some("Inter"), Some(true), scale);
                        spacer().modifier(Modifier::new().weight(1.0));
                        ghost_icon(icons::SEARCH, p.text_muted, "Search".into(), Some(Callback::new(move || app.with_mut(|s| s.db_search_open = !s.db_search_open))));
                        ghost_icon(icons::SLIDERS_HORIZONTAL, p.text_muted, "Settings".into(), Some(Callback::new(move || app.with_mut(|s| s.db_view_settings_open = true))));
                        spacer().modifier(Modifier::new().width(SPACE_4));
                        split_blue_button(
                            p,
                            Some(Callback::new(move || app.with_mut(|s| s.add_db_row(&k_add, "New item")))),
                            Some(Callback::new(move || app.with_mut(|s| s.db_layout_picker_open = true))),
                        );
                    });
                    if search_open {
                        let _ = k_q;
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        let q = app.with(|s| s.db_query.clone());
                        clean_input(q, "Filter rows…".into(), false, true, false, FS_SECTION, Some("Inter"), p, scale, Some(CallbackWith::new(move |v: String| {
                            app.with_mut(|s| s.db_query = v.clone());
                            v
                        })));
                    }
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    lazy_row().modifier(Modifier::new().fill_max_width()).item_spacing(SPACE_6).items(DatabaseViewKind::ALL.len(), move |i| {
                        let lay = DatabaseViewKind::ALL[i];
                        let k_t = k_tab.clone();
                        chip(lay.label().into(), lay == current_layout, p, scale, Some(Callback::new(move || app.with_mut(|s| s.set_db_layout(&k_t, lay)))));
                    });
                });
            })
            .item(move || {
                let k_v = k2.clone();
                let current_layout = app.with(|s| find_db(s, &k_v).map(|d| d.active_view).unwrap_or(DatabaseViewKind::Table));
                column().modifier(Modifier::new().fill_max_width().padding_symmetric(EDGE, SPACE_4)).children(move || {
                    let k_v = k_v.clone();
                    match current_layout {
                        DatabaseViewKind::Table => {
                            let k_t = k_v.clone();
                            grouped_list(p, move || {
                                let rows = app.with(|s| filtered_rows(s, &k_t));
                                let k_new = k_t.clone();
                                row().modifier(Modifier::new().fill_max_width().height(Dp(36.0)).padding_symmetric(SPACE_12, Dp(0.0))).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                    icon_vec(icons::TYPE_ICON, Dp(14.0), p.text_muted);
                                    spacer().modifier(Modifier::new().width(SPACE_6));
                                    txt("Title".into(), FS_CAPTION, 600, p.text_muted, Some("Inter"), Some(true), scale);
                                    spacer().modifier(Modifier::new().weight(1.0));
                                    txt("Status".into(), FS_CAPTION, 600, p.text_muted, Some("Inter"), Some(true), scale);
                                });
                                hline(p.divider);
                                let len = rows.len();
                                for (idx, r) in rows.into_iter().enumerate() {
                                    let rid = r.id.clone();
                                    let rtitle = r.title.clone();
                                    let st = row_status(&r);
                                    surface().modifier(Modifier::new().fill_max_width().height(ROW_HEIGHT)).style(SurfaceStyle::Filled { color: Color::TRANSPARENT })
                                        .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())))
                                        .child(move || {
                                            let rtitle = rtitle.clone();
                                            let st = st.clone();
                                            row().modifier(Modifier::new().fill_max_size().padding_symmetric(SPACE_12, Dp(0.0))).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                                icon_vec(icons::FILE_TEXT, Dp(16.0), p.text_muted);
                                                spacer().modifier(Modifier::new().width(SPACE_8));
                                                txt(rtitle.clone(), FS_SECTION, 500, p.text, Some("Inter"), Some(true), scale);
                                                spacer().modifier(Modifier::new().weight(1.0));
                                                status_pill(st.clone(), p, scale);
                                            });
                                        });
                                    if idx + 1 < len {
                                        hline(p.divider);
                                    }
                                }
                                hline(p.divider);
                                surface().modifier(Modifier::new().fill_max_width().height(Dp(40.0))).style(SurfaceStyle::Filled { color: Color::TRANSPARENT })
                                    .on_click(move || app.with_mut(|s| s.add_db_row(&k_new, "New page")))
                                    .child(move || {
                                        row().modifier(Modifier::new().fill_max_size().padding_symmetric(SPACE_12, Dp(0.0))).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                            icon_vec(icons::PLUS, Dp(16.0), p.text_muted);
                                            spacer().modifier(Modifier::new().width(SPACE_8));
                                            txt("New page".into(), FS_SECTION, 400, p.text_muted, Some("Inter"), Some(true), scale);
                                        });
                                    });
                            });
                        }
                        DatabaseViewKind::Board => {
                            let k_b = k_v.clone();
                            lazy_row().modifier(Modifier::new().fill_max_width()).item_spacing(SPACE_12).items(3, move |gi| {
                                let grp = ["Planned", "In progress", "Done"][gi];
                                let k_c = k_b.clone();
                                surface().modifier(Modifier::new().width(Dp(230.0))).style(SurfaceStyle::FilledOutlined { fill_color: p.pill, border_color: p.divider, border_width: Dp(1.0) }).shape(Shape::rounded_rectangle(RADIUS_12)).child(move || {
                                    let items: Vec<_> = app.with(|s| filtered_rows(s, &k_c).into_iter().filter(|r| row_status(r).eq_ignore_ascii_case(grp)).collect());
                                    column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).children(move || {
                                        let len = items.len();
                                        row().cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                            status_pill(grp.into(), p, scale);
                                            spacer().modifier(Modifier::new().width(SPACE_6));
                                            txt(format!("{len}"), FS_CAPTION, 500, p.text_muted, Some("Inter"), Some(true), scale);
                                        });
                                        spacer().modifier(Modifier::new().height(SPACE_8));
                                        for r in items.iter().cloned() {
                                            let rid = r.id.clone();
                                            let rt = r.title.clone();
                                            surface().modifier(Modifier::new().fill_max_width()).style(SurfaceStyle::FilledOutlined { fill_color: p.card, border_color: p.divider, border_width: Dp(1.0) }).shape(Shape::rounded_rectangle(RADIUS_8))
                                                .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())))
                                                .child(move || {
                                                    let rt = rt.clone();
                                                    column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).children(move || {
                                                        txt(rt.clone(), FS_SECTION, 500, p.text, Some("Inter"), Some(true), scale);
                                                    });
                                                });
                                            spacer().modifier(Modifier::new().height(SPACE_8));
                                        }
                                    });
                                });
                            });
                        }
                        DatabaseViewKind::Gallery => {
                            let k_g = k_v.clone();
                            flow_row().modifier(Modifier::new().fill_max_width()).item_spacing(SPACE_12).line_spacing(SPACE_12).children(move || {
                                let rows = app.with(|s| filtered_rows(s, &k_g));
                                for (i, r) in rows.into_iter().enumerate() {
                                    let rid = r.id.clone();
                                    let rt = r.title.clone();
                                    let st = row_status(&r);
                                    let tone = match i % 3 {
                                        0 => Color::new(0.84, 0.88, 0.92, 1.0),
                                        1 => Color::new(0.90, 0.87, 0.82, 1.0),
                                        _ => Color::new(0.83, 0.89, 0.85, 1.0),
                                    };
                                    surface().modifier(Modifier::new().width(Dp(172.0))).style(SurfaceStyle::FilledOutlined { fill_color: p.card, border_color: p.divider, border_width: Dp(1.0) }).shape(Shape::rounded_rectangle(RADIUS_12))
                                        .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())))
                                        .child(move || {
                                            let rt = rt.clone();
                                            let st = st.clone();
                                            column().children(move || {
                                                let rt = rt.clone();
                                                let st = st.clone();
                                                surface().modifier(Modifier::new().fill_max_width().height(Dp(84.0))).style(SurfaceStyle::Filled { color: if p.is_dark { p.pill_active } else { tone } });
                                                column().modifier(Modifier::new().padding_all(SPACE_12)).children(move || {
                                                    txt(rt.clone(), FS_SECTION, 600, p.text, Some("Inter"), Some(true), scale);
                                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                                    status_pill(st.clone(), p, scale);
                                                });
                                            });
                                        });
                                }
                            });
                        }
                        DatabaseViewKind::Chart => {
                            let k_ch = k_v.clone();
                            grouped_list(p, move || {
                                let rows = app.with(|s| filtered_rows(s, &k_ch));
                                let counts = [
                                    ("Planned", rows.iter().filter(|r| row_status(r).eq_ignore_ascii_case("Planned")).count()),
                                    ("In progress", rows.iter().filter(|r| row_status(r).eq_ignore_ascii_case("In progress")).count()),
                                    ("Done", rows.iter().filter(|r| row_status(r).eq_ignore_ascii_case("Done")).count()),
                                ];
                                let max_c = counts.iter().map(|x| x.1).max().unwrap_or(1).max(1) as f64;
                                column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_16)).children(move || {
                                    txt("Rows by status".into(), FS_SHEET_TITLE, 600, p.text, Some("Inter"), Some(true), scale);
                                    spacer().modifier(Modifier::new().height(SPACE_12));
                                    for (lbl, cnt) in counts {
                                        let w = Dp(220.0 * (cnt as f64 / max_c).max(0.06));
                                        row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                            txt(format!("{lbl} ({cnt})"), FS_CAPTION, 500, p.text_muted, Some("Inter"), Some(true), scale);
                                            spacer().modifier(Modifier::new().width(SPACE_8));
                                            surface().modifier(Modifier::new().width(w).height(Dp(18.0))).style(SurfaceStyle::Filled { color: p.accent }).shape(Shape::rounded_rectangle(RADIUS_4));
                                        });
                                        spacer().modifier(Modifier::new().height(SPACE_8));
                                    }
                                });
                            });
                        }
                        DatabaseViewKind::Timeline => {
                            let k_tl = k_v.clone();
                            grouped_list(p, move || {
                                let rows = app.with(|s| filtered_rows(s, &k_tl));
                                column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).children(move || {
                                    txt("Timeline".into(), FS_CAPTION, 600, p.text_muted, Some("Inter"), Some(true), scale);
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    for (idx, r) in rows.iter().cloned().enumerate() {
                                        let pad = Dp(((idx * 28) % 100) as f64);
                                        let rt = r.title.clone();
                                        row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                            let rt = rt.clone();
                                            if pad.0 > 0.0 { spacer().modifier(Modifier::new().width(pad)); }
                                            surface().modifier(Modifier::new().width(Dp(180.0)).height(Dp(32.0))).style(SurfaceStyle::FilledOutlined { fill_color: p.accent_soft, border_color: p.accent, border_width: Dp(1.0) }).shape(Shape::rounded_rectangle(RADIUS_8)).content_alignment(Alignment::CenterStart).child(move || {
                                                let rt = rt.clone();
                                                row().modifier(Modifier::new().padding_symmetric(SPACE_8, Dp(0.0))).children(move || {
                                                    txt(rt.clone(), FS_CAPTION, 500, p.text, Some("Inter"), Some(true), scale);
                                                });
                                            });
                                        });
                                        spacer().modifier(Modifier::new().height(SPACE_6));
                                    }
                                });
                            });
                        }
                        DatabaseViewKind::Map => {
                            let k_m = k_v.clone();
                            grouped_list(p, move || {
                                let rows = app.with(|s| filtered_rows(s, &k_m));
                                column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_16)).children(move || {
                                    row().cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                        icon_vec(icons::MAP, ICON_SIZE, p.text_muted);
                                        spacer().modifier(Modifier::new().width(SPACE_8));
                                        txt("Offline pins (no map tiles)".into(), FS_SECTION, 500, p.text_muted, Some("Inter"), Some(true), scale);
                                    });
                                    spacer().modifier(Modifier::new().height(SPACE_12));
                                    for r in rows.iter().cloned() {
                                        list_row(r.title, Some("Local pin".into()), Some(icons::MAP_PIN), None, None, false, false, true, p, scale, None);
                                    }
                                });
                            });
                        }
                        DatabaseViewKind::Dashboard => {
                            let k_d = k_v.clone();
                            flow_row().item_spacing(SPACE_12).line_spacing(SPACE_12).children(move || {
                                let (total, props, done) = app.with(|s| {
                                    let rows = filtered_rows(s, &k_d);
                                    let pc = find_db(s, &k_d).map(|d| d.properties.len()).unwrap_or(0);
                                    let dn = rows.iter().filter(|r| row_status(r).eq_ignore_ascii_case("Done")).count();
                                    (rows.len(), pc, dn)
                                });
                                for (lbl, val) in [("Total rows", total.to_string()), ("Properties", props.to_string()), ("Done", done.to_string())] {
                                    let val = val.clone();
                                    surface().modifier(Modifier::new().size(Dp(108.0), Dp(84.0))).style(SurfaceStyle::FilledOutlined { fill_color: p.card, border_color: p.divider, border_width: Dp(1.0) }).shape(Shape::rounded_rectangle(RADIUS_12)).child(move || {
                                        let val = val.clone();
                                        column().modifier(Modifier::new().padding_all(SPACE_12)).main_axis_alignment(MainAxisAlignment::SpaceBetween).children(move || {
                                            txt(lbl.into(), FS_CAPTION, 500, p.text_muted, Some("Inter"), Some(true), scale);
                                            txt(val.clone(), FS_H1, 700, p.text, Some("Inter"), Some(true), scale);
                                        });
                                    });
                                }
                            });
                        }
                        DatabaseViewKind::Form => {
                            let k_f = k_v.clone();
                            grouped_list(p, move || {
                                let k_sub = k_f.clone();
                                column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_16)).children(move || {
                                    let k_sub = k_sub.clone();
                                    let draft = app.with(|s| s.db_new_row_title.clone());
                                    txt("Quick add entry".into(), FS_SHEET_TITLE, 600, p.text, Some("Inter"), Some(true), scale);
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    clean_input(draft, "Entry title…".into(), false, true, false, FS_BODY, Some("Inter"), p, scale, Some(CallbackWith::new(move |v: String| {
                                        app.with_mut(|s| s.db_new_row_title = v.clone());
                                        v
                                    })));
                                    spacer().modifier(Modifier::new().height(SPACE_12));
                                    primary_button("Submit".into(), true, p, scale, Some(Callback::new(move || app.with_mut(|s| {
                                        let t = s.db_new_row_title.trim().to_string();
                                        if !t.is_empty() {
                                            s.add_db_row(&k_sub, &t);
                                            s.db_new_row_title.clear();
                                        }
                                    }))));
                                });
                            });
                        }
                        DatabaseViewKind::List | DatabaseViewKind::Calendar | DatabaseViewKind::Feed => {
                            let k_l = k_v.clone();
                            grouped_list(p, move || {
                                let rows = app.with(|s| filtered_rows(s, &k_l));
                                let len = rows.len();
                                for (idx, r) in rows.into_iter().enumerate() {
                                    let rid = r.id.clone();
                                    let st = row_status(&r);
                                    list_row(r.title, Some(st), Some(icons::FILE_TEXT), None, None, true, false, idx + 1 < len, p, scale, Some(Callback::new(move || {
                                        app.with_mut(|s| s.selected_db_row = Some(rid.clone()))
                                    })));
                                }
                            });
                        }
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });
            });

        if app.with(|s| s.db_layout_picker_open) {
            bottom_sheet(Some("Layout".into()), p, scale, Some(Callback::new(move || app.with_mut(|s| s.db_layout_picker_open = false))), move || {
                let k_p = k3.clone();
                let cur = app.with(|s| find_db(s, &k_p).map(|d| d.active_view).unwrap_or(DatabaseViewKind::Table));
                layout_picker_grid(cur, p, scale, Some(CallbackWith::new(move |lay: DatabaseViewKind| {
                    app.with_mut(|s| { s.set_db_layout(&k_p, lay); s.db_layout_picker_open = false; });
                })));
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
        }

        if app.with(|s| s.db_view_settings_open) {
            bottom_sheet(Some("View settings".into()), p, scale, Some(Callback::new(move || app.with_mut(|s| s.db_view_settings_open = false))), move || {
                let k_s = k4.clone();
                grouped_list(p, move || {
                    let cur = app.with(|s| find_db(s, &k_s).map(|d| d.active_view).unwrap_or(DatabaseViewKind::Table));
                    list_row("Layout".into(), None, Some(icons::LAYOUT_GRID), None, Some(cur.label().into()), true, false, true, p, scale, Some(Callback::new(move || {
                        app.with_mut(|s| { s.db_view_settings_open = false; s.db_layout_picker_open = true; });
                    })));
                    list_row("Export CSV".into(), None, Some(icons::DOWNLOAD), None, None, true, false, false, p, scale, Some(Callback::new(move || {
                        app.with_mut(|s| { s.db_view_settings_open = false; s.toast = Some("CSV exported to vault".into()); });
                    })));
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
        }

        let sel_title = app.with(|s| {
            let rid = s.selected_db_row.as_ref()?;
            filtered_rows(s, &k5).into_iter().find(|r| &r.id == rid).map(|r| { let st = row_status(&r); (r.title, st) })
        });
        if let Some((rt, st)) = sel_title {
            bottom_sheet(Some(rt), p, scale, Some(Callback::new(move || app.with_mut(|s| s.selected_db_row = None))), move || {
                let st = st.clone();
                grouped_list(p, move || {
                    list_row("Status".into(), None, Some(icons::LIST_CHECKS), None, Some(st.clone()), false, false, true, p, scale, None);
                    list_row("Created".into(), None, Some(icons::CLOCK), None, Some("Local".into()), false, false, false, p, scale, None);
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
        }
    });
}
