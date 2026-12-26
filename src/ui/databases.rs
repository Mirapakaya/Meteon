#![allow(clippy::unnecessary_to_owned)]
use crate::{app_state::AppState, design::tokens::*, ui::*};
use meteon_core::{
    clock::month_grid,
    database::{DatabaseViewKind, PropValue, RollupOp, compute_rollup},
};
use tessera_components::{
    alignment::MainAxisAlignment,
    column::column,
    md3::lazy_list::{lazy_column, lazy_row},
    md3::{
        button::{ButtonVariant, button},
        surface::{SurfaceStyle, surface},
        text::text,
        text_field::text_field,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

type DbGroupItem = (String, String, String);
type DbGroup = (String, Vec<DbGroupItem>);

#[tessera]
pub fn database_screen(app: State<AppState>, db_id: String, palette: Palette) {
    let (
        db_idx,
        name,
        active_view,
        query,
        new_row,
        selected_row,
        headers,
        rows,
        groups,
        rating_sum,
        checked_pct,
        year,
        month,
        form_status,
    ) = app.with(|s| {
        let idx = s.databases.iter().position(|d| d.id == db_id).unwrap_or(0);
        let Some(db) = s.databases.get(idx) else {
            return (
                0,
                "Database".into(),
                DatabaseViewKind::Table,
                String::new(),
                String::new(),
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                "0".into(),
                "0%".into(),
                s.calendar_year,
                s.calendar_month,
                s.db_form_status.clone(),
            );
        };
        let filtered = db.filtered_sorted_rows(&s.db_query);
        let headers: Vec<(String, String)> = db
            .properties
            .iter()
            .filter(|p| !p.hidden)
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        let rows: Vec<(String, String, String, String, Vec<String>)> = filtered
            .iter()
            .map(|r| {
                let st = r
                    .values
                    .get("status")
                    .map(PropValue::as_display)
                    .unwrap_or_else(|| "Planned".into());
                let dt = r
                    .values
                    .get("date")
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                let cells: Vec<String> = headers
                    .iter()
                    .map(|(pid, _)| {
                        r.values
                            .get(pid)
                            .map(PropValue::as_display)
                            .unwrap_or_else(|| "—".into())
                    })
                    .collect();
                (r.id.clone(), r.title.clone(), st, dt, cells)
            })
            .collect();
        let mut gmap: std::collections::BTreeMap<String, Vec<DbGroupItem>> =
            std::collections::BTreeMap::new();
        for (id, title, st, dt, _) in &rows {
            gmap.entry(st.clone())
                .or_default()
                .push((id.clone(), title.clone(), dt.clone()));
        }
        let groups: Vec<DbGroup> = gmap.into_iter().collect();
        let rating_vals: Vec<PropValue> = db
            .rows
            .iter()
            .filter_map(|r| r.values.get("rating").cloned())
            .collect();
        let rating_sum = compute_rollup(RollupOp::Sum, &rating_vals);
        let done_vals: Vec<PropValue> = db
            .rows
            .iter()
            .map(|r| {
                let st = r
                    .values
                    .get("status")
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                PropValue::Bool(
                    st.eq_ignore_ascii_case("visited") || st.eq_ignore_ascii_case("done"),
                )
            })
            .collect();
        let checked_pct = compute_rollup(RollupOp::PercentChecked, &done_vals);
        (
            idx,
            db.name.clone(),
            db.active_view,
            s.db_query.clone(),
            s.db_new_row_title.clone(),
            s.selected_db_row.clone(),
            headers,
            rows,
            groups,
            rating_sum,
            checked_pct,
            s.calendar_year,
            s.calendar_month,
            s.db_form_status.clone(),
        )
    });

    lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_SM)
        .item(move || {
            let name = name.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .children(move || {
                    text(name.clone()).size(TEXT_TITLE).color(palette.text);
                    button()
                        .variant(ButtonVariant::Filled)
                        .color(palette.accent)
                        .content_color(palette.bg)
                        .on_click(move || {
                            app.with_mut(|s| {
                                let t = s.db_new_row_title.clone();
                                s.add_database_row(db_idx, &t, "Planned");
                            })
                        })
                        .child(move || {
                            text("New").size(TEXT_UI).color(palette.bg);
                        });
                });
        })
        .item(move || {
            let views = DatabaseViewKind::ALL;
            lazy_row()
                .modifier(Modifier::new().fill_max_width())
                .item_spacing(SPACE_XS)
                .items(views.len(), move |i| {
                    let v = views[i];
                    action_pill(v.label().to_string(), v == active_view, palette).on_click(
                        move || {
                            app.with_mut(|s| {
                                if let Some(db) = s.databases.get_mut(db_idx) {
                                    db.active_view = v;
                                }
                                s.persist_workspace();
                            });
                        },
                    );
                });
        })
        .item(move || {
            let query = query.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().weight(1.0))
                        .initial_text(query.clone())
                        .placeholder("Filter rows...")
                        .text_color(palette.text)
                        .on_change(move |val: String| {
                            app.with_mut(|s| s.db_query = val.clone());
                            val
                        });
                    spacer().modifier(Modifier::new().width(SPACE_SM));
                    action_pill("Import CSV".to_string(), false, palette).on_click(move || {
                        app.with_mut(|s| {
                            let path = s.vault_dir.join(".meteon").join("import.csv");
                            match std::fs::read_to_string(&path) {
                                Ok(raw) => {
                                    let now = meteon_core::clock::now_unix();
                                    let added = s
                                        .databases
                                        .get_mut(db_idx)
                                        .map(|db| db.import_csv(&raw, now))
                                        .unwrap_or(0);
                                    s.persist_workspace();
                                    s.toast = Some(format!("Imported {added} CSV rows"));
                                }
                                Err(_) => {
                                    s.toast = Some("Place CSV at .meteon/import.csv first".into());
                                }
                            }
                        });
                    });
                    spacer().modifier(Modifier::new().width(SPACE_XS));
                    action_pill("Export CSV".to_string(), false, palette).on_click(move || {
                        app.with_mut(|s| {
                            if let Some(db) = s.databases.get(db_idx) {
                                let csv = db.export_csv();
                                let target =
                                    s.vault_dir.join(".meteon").join(format!("{}.csv", db.id));
                                let _ = meteon_core::storage::atomic_write_bytes(
                                    &target,
                                    csv.as_bytes(),
                                );
                                s.toast = Some("Exported CSV locally".into());
                            }
                        });
                    });
                });
        })
        .item({
            let rows_sel = rows.clone();
            move || {
                if let Some(sel_id) = &selected_row
                    && let Some((rid, title, st, dt, _)) = rows_sel
                        .iter()
                        .find(|(id, _, _, _, _)| id == sel_id)
                        .cloned()
                {
                    card_container(palette).child(move || {
                        let rid = rid.clone();
                        let rid_del = rid.clone();
                        let title = title.clone();
                        let st = st.clone();
                        let dt = dt.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .children(move || {
                                let rid_st = rid.clone();
                                let rid_del = rid_del.clone();
                                text("Row details").size(TEXT_META).color(palette.accent);
                                text(title.clone()).size(TEXT_HEADING).color(palette.text);
                                text(format!("Status: {st}  ·  Date: {dt}"))
                                    .size(TEXT_SMALL)
                                    .color(palette.text_muted);
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                let st_row = st.clone();
                                row().children(move || {
                                    let rid_st = rid_st.clone();
                                    let rid_del = rid_del.clone();
                                    let next_st = if st_row == "Visited" {
                                        "Planned"
                                    } else {
                                        "Visited"
                                    };
                                    action_pill(format!("Mark {next_st}"), true, palette).on_click(
                                        move || {
                                            app.with_mut(|s| {
                                                if let Some(db) = s.databases.get_mut(db_idx)
                                                    && let Some(r) =
                                                        db.rows.iter_mut().find(|r| r.id == rid_st)
                                                {
                                                    r.values.insert(
                                                        "status".into(),
                                                        PropValue::Text(next_st.into()),
                                                    );
                                                }
                                                s.persist_workspace();
                                            });
                                        },
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_SM));
                                    action_pill("Delete".to_string(), false, palette).on_click(
                                        move || {
                                            app.with_mut(|s| {
                                                if let Some(db) = s.databases.get_mut(db_idx) {
                                                    db.rows.retain(|r| r.id != rid_del);
                                                }
                                                s.selected_db_row = None;
                                                s.persist_workspace();
                                            });
                                        },
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_SM));
                                    action_pill("Close".to_string(), false, palette).on_click(
                                        move || app.with_mut(|s| s.selected_db_row = None),
                                    );
                                });
                            });
                    });
                }
            }
        })
        .item(move || {
            let rows = rows.clone();
            let headers = headers.clone();
            let groups = groups.clone();
            let rating_sum = rating_sum.clone();
            let checked_pct = checked_pct.clone();
            let new_row = new_row.clone();
            let form_status = form_status.clone();
            section_label(
                format!("{} · {} rows", active_view.label(), rows.len()),
                palette,
            );

            match active_view {
                DatabaseViewKind::Table => {
                    card_container(palette).child(move || {
                        let headers = headers.clone();
                        let rows = rows.clone();
                        lazy_row()
                            .modifier(Modifier::new().fill_max_width())
                            .item(move || {
                                let headers = headers.clone();
                                let rows = rows.clone();
                                column().children(move || {
                                    // Header row
                                    let headers_r = headers.clone();
                                    row()
                                        .modifier(Modifier::new().padding_all(SPACE_SM))
                                        .children(move || {
                                            let headers = headers_r.clone();
                                            text("Title")
                                                .size(TEXT_META)
                                                .color(palette.text_muted)
                                                .modifier(Modifier::new().width(Dp(160.0)));
                                            for (_, hname) in headers {
                                                text(hname)
                                                    .size(TEXT_META)
                                                    .color(palette.text_muted)
                                                    .modifier(Modifier::new().width(Dp(110.0)));
                                            }
                                        });
                                    for (id, title, _, _, cells) in rows.iter().cloned() {
                                        let id_click = id.clone();
                                        surface()
                                            .on_click(move || {
                                                app.with_mut(|s| {
                                                    s.selected_db_row = Some(id_click.clone())
                                                })
                                            })
                                            .style(SurfaceStyle::Filled {
                                                color: palette.surface,
                                            })
                                            .child(move || {
                                                let title = title.clone();
                                                let cells = cells.clone();
                                                row()
                                                    .modifier(Modifier::new().padding_all(SPACE_SM))
                                                    .children(move || {
                                                        text(title.clone())
                                                            .size(TEXT_SMALL)
                                                            .color(palette.text)
                                                            .modifier(
                                                                Modifier::new().width(Dp(160.0)),
                                                            );
                                                        for c in cells.iter().cloned() {
                                                            text(c)
                                                                .size(TEXT_SMALL)
                                                                .color(palette.text_muted)
                                                                .modifier(
                                                                    Modifier::new()
                                                                        .width(Dp(110.0)),
                                                                );
                                                        }
                                                    });
                                            });
                                    }
                                });
                            });
                    });
                }
                DatabaseViewKind::Board => {
                    lazy_row()
                        .modifier(Modifier::new().fill_max_width())
                        .item_spacing(SPACE_SM)
                        .items(groups.len(), move |gi| {
                            if let Some((gname, items)) = groups.get(gi).cloned() {
                                surface()
                                    .modifier(Modifier::new().width(Dp(230.0)))
                                    .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                    .style(SurfaceStyle::Filled {
                                        color: palette.surface,
                                    })
                                    .child(move || {
                                        let gname = gname.clone();
                                        let items = items.clone();
                                        column()
                                            .modifier(Modifier::new().padding_all(SPACE_MD))
                                            .children(move || {
                                                text(format!("{gname} ({})", items.len()))
                                                    .size(TEXT_SMALL)
                                                    .color(palette.accent);
                                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                                for (id, title, dt) in items.iter().cloned() {
                                                    let id_c = id.clone();
                                                    surface()
                                                        .modifier(
                                                            Modifier::new()
                                                                .fill_max_width()
                                                                .padding_all(SPACE_XS),
                                                        )
                                                        .shape(Shape::rounded_rectangle(RADIUS_SM))
                                                        .style(SurfaceStyle::Filled {
                                                            color: palette.elevated,
                                                        })
                                                        .on_click(move || {
                                                            app.with_mut(|s| {
                                                                s.selected_db_row =
                                                                    Some(id_c.clone())
                                                            })
                                                        })
                                                        .child(move || {
                                                            let title = title.clone();
                                                            let dt = dt.clone();
                                                            column()
                                                                .modifier(
                                                                    Modifier::new()
                                                                        .padding_all(SPACE_SM),
                                                                )
                                                                .children(move || {
                                                                    text(title.clone())
                                                                        .size(TEXT_SMALL)
                                                                        .color(palette.text);
                                                                    if !dt.is_empty() {
                                                                        text(dt.clone())
                                                                            .size(TEXT_META)
                                                                            .color(
                                                                                palette.text_muted,
                                                                            );
                                                                    }
                                                                });
                                                        });
                                                }
                                            });
                                    });
                            }
                        });
                }
                DatabaseViewKind::Calendar => {
                    let grid = month_grid(year, month);
                    card_container(palette).child(move || {
                        let rows = rows.clone();
                        let grid = grid.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                            .children(move || {
                                text(format!("{year:04}-{month:02}"))
                                    .size(TEXT_HEADING)
                                    .color(palette.text);
                                row().modifier(Modifier::new().fill_max_width()).children(
                                    move || {
                                        for d in ["M", "T", "W", "T", "F", "S", "S"] {
                                            text(d)
                                                .size(TEXT_META)
                                                .color(palette.text_muted)
                                                .modifier(Modifier::new().weight(1.0));
                                        }
                                    },
                                );
                                for week in 0..6 {
                                    let rows = rows.clone();
                                    let grid = grid.clone();
                                    row()
                                        .modifier(Modifier::new().fill_max_width().height(Dp(40.0)))
                                        .children(move || {
                                            for col in 0..7 {
                                                let cell =
                                                    grid.get(week * 7 + col).cloned().flatten();
                                                let has_entry = cell.as_ref().is_some_and(|iso| {
                                                    rows.iter().any(|(_, _, _, dt, _)| dt == iso)
                                                });
                                                let label = cell
                                                    .as_ref()
                                                    .and_then(|iso| iso.split('-').nth(2))
                                                    .unwrap_or("")
                                                    .to_string();
                                                surface()
                                                    .modifier(Modifier::new().weight(1.0))
                                                    .style(SurfaceStyle::Filled {
                                                        color: if has_entry {
                                                            palette.elevated
                                                        } else {
                                                            palette.surface
                                                        },
                                                    })
                                                    .child(move || {
                                                        text(label.clone()).size(TEXT_META).color(
                                                            if has_entry {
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
                }
                DatabaseViewKind::Gallery => {
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for chunk in rows.chunks(2) {
                                let pair = chunk.to_vec();
                                row().modifier(Modifier::new().fill_max_width()).children(
                                    move || {
                                        for (id, title, st, dt, _) in pair.iter().cloned() {
                                            let id_c = id.clone();
                                            surface()
                                                .modifier(
                                                    Modifier::new()
                                                        .weight(1.0)
                                                        .height(Dp(120.0))
                                                        .padding_all(SPACE_XS),
                                                )
                                                .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                                .style(SurfaceStyle::Filled {
                                                    color: palette.surface,
                                                })
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.selected_db_row = Some(id_c.clone())
                                                    })
                                                })
                                                .child(move || {
                                                    let title = title.clone();
                                                    let st = st.clone();
                                                    let dt = dt.clone();
                                                    column()
                                                        .modifier(
                                                            Modifier::new().padding_all(SPACE_MD),
                                                        )
                                                        .children(move || {
                                                            text(st.clone())
                                                                .size(TEXT_META)
                                                                .color(palette.accent);
                                                            text(title.clone())
                                                                .size(TEXT_UI)
                                                                .color(palette.text);
                                                            text(dt.clone())
                                                                .size(TEXT_META)
                                                                .color(palette.text_muted);
                                                        });
                                                });
                                        }
                                    },
                                );
                            }
                        });
                }
                DatabaseViewKind::Timeline => {
                    card_container(palette).child(move || {
                        let rows = rows.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD))
                            .children(move || {
                                for (i, (id, title, st, dt, _)) in rows.iter().cloned().enumerate()
                                {
                                    let id_c = id.clone();
                                    let offset = (i as f32 * 24.0).min(120.0);
                                    column().children(move || {
                                        let id_c = id_c.clone();
                                        text(format!("{title} · {dt}"))
                                            .size(TEXT_META)
                                            .color(palette.text_muted);
                                        let st_row = st.clone();
                                        row().children(move || {
                                            let id_c = id_c.clone();
                                            let st_bar = st_row.clone();
                                            spacer()
                                                .modifier(Modifier::new().width(Dp(offset as f64)));
                                            surface()
                                                .modifier(
                                                    Modifier::new()
                                                        .width(Dp(160.0))
                                                        .height(Dp(24.0)),
                                                )
                                                .shape(Shape::rounded_rectangle(RADIUS_SM))
                                                .style(SurfaceStyle::Filled {
                                                    color: palette.accent,
                                                })
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.selected_db_row = Some(id_c.clone())
                                                    })
                                                })
                                                .child(move || {
                                                    text(st_bar.clone())
                                                        .size(TEXT_META)
                                                        .color(palette.bg);
                                                });
                                        });
                                        spacer().modifier(Modifier::new().height(SPACE_SM));
                                    });
                                }
                            });
                    });
                }
                DatabaseViewKind::Chart => {
                    let max_n = groups
                        .iter()
                        .map(|(_, v)| v.len())
                        .max()
                        .unwrap_or(1)
                        .max(1);
                    card_container(palette).child(move || {
                        let groups = groups.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .children(move || {
                                for (gname, items) in groups.iter().cloned() {
                                    let w = (items.len() as f64 / max_n as f64) * 240.0;
                                    column().children(move || {
                                        text(format!("{gname}: {}", items.len()))
                                            .size(TEXT_SMALL)
                                            .color(palette.text);
                                        surface()
                                            .modifier(
                                                Modifier::new()
                                                    .width(Dp(w.max(20.0)))
                                                    .height(Dp(18.0)),
                                            )
                                            .shape(Shape::rounded_rectangle(RADIUS_SM))
                                            .style(SurfaceStyle::Filled {
                                                color: palette.accent,
                                            })
                                            .child(|| {});
                                        spacer().modifier(Modifier::new().height(SPACE_SM));
                                    });
                                }
                            });
                    });
                }
                DatabaseViewKind::Dashboard => {
                    let row_count_str = rows.len().to_string();
                    let checked_pct_d = checked_pct.clone();
                    let rating_sum_d = rating_sum.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let rc = row_count_str.clone();
                            let cp = checked_pct_d.clone();
                            let rs = rating_sum_d.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    let rc = rc.clone();
                                    let cp = cp.clone();
                                    surface()
                                        .modifier(Modifier::new().weight(1.0).padding_all(SPACE_XS))
                                        .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                        .style(SurfaceStyle::Filled {
                                            color: palette.surface,
                                        })
                                        .child(move || {
                                            let rc = rc.clone();
                                            column()
                                                .modifier(Modifier::new().padding_all(SPACE_LG))
                                                .children(move || {
                                                    text("Total rows")
                                                        .size(TEXT_META)
                                                        .color(palette.text_muted);
                                                    text(rc.clone())
                                                        .size(TEXT_TITLE)
                                                        .color(palette.text);
                                                });
                                        });
                                    surface()
                                        .modifier(Modifier::new().weight(1.0).padding_all(SPACE_XS))
                                        .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                        .style(SurfaceStyle::Filled {
                                            color: palette.surface,
                                        })
                                        .child(move || {
                                            let cp = cp.clone();
                                            column()
                                                .modifier(Modifier::new().padding_all(SPACE_LG))
                                                .children(move || {
                                                    text("Done %")
                                                        .size(TEXT_META)
                                                        .color(palette.text_muted);
                                                    text(cp.clone())
                                                        .size(TEXT_TITLE)
                                                        .color(palette.accent);
                                                });
                                        });
                                });
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            card_container(palette).child(move || {
                                let rs = rs.clone();
                                column()
                                    .modifier(Modifier::new().padding_all(SPACE_LG))
                                    .children(move || {
                                        text("Rating sum")
                                            .size(TEXT_META)
                                            .color(palette.text_muted);
                                        text(rs.clone()).size(TEXT_HEADING).color(palette.text);
                                    });
                            });
                        });
                }
                DatabaseViewKind::Map => {
                    card_container(palette).child(move || {
                        let rows = rows.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .children(move || {
                                text("Offline place pins (no external map tiles requested)")
                                    .size(TEXT_META)
                                    .color(palette.text_muted);
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                for (id, title, st, _, _) in rows.iter().cloned() {
                                    let id_c = id.clone();
                                    grouped_row(title, palette)
                                        .subtitle(format!("Pin · {st} (local coordinates)"))
                                        .on_click(move || {
                                            app.with_mut(|s| s.selected_db_row = Some(id_c.clone()))
                                        });
                                }
                            });
                    });
                }
                DatabaseViewKind::Form => {
                    card_container(palette).child(move || {
                        let new_row = new_row.clone();
                        let form_status = form_status.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                            .children(move || {
                                text("Local entry form")
                                    .size(TEXT_HEADING)
                                    .color(palette.text);
                                text("Submissions save directly into this local database.")
                                    .size(TEXT_SMALL)
                                    .color(palette.text_muted);
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                text_field()
                                    .outlined()
                                    .modifier(Modifier::new().fill_max_width())
                                    .initial_text(new_row.clone())
                                    .placeholder("Entry title...")
                                    .text_color(palette.text)
                                    .on_change(move |val: String| {
                                        app.with_mut(|s| s.db_new_row_title = val.clone());
                                        val
                                    });
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                let fs_row = form_status.clone();
                                row().children(move || {
                                    let fs = fs_row.clone();
                                    for opt in ["Planned", "In progress", "Visited"] {
                                        action_pill(opt.to_string(), fs == opt, palette).on_click(
                                            move || app.with_mut(|s| s.db_form_status = opt.into()),
                                        );
                                        spacer().modifier(Modifier::new().width(SPACE_XS));
                                    }
                                });
                                spacer().modifier(Modifier::new().height(SPACE_MD));
                                button()
                                    .variant(ButtonVariant::Filled)
                                    .color(palette.accent)
                                    .content_color(palette.bg)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            let t = s.db_new_row_title.clone();
                                            let st = s.db_form_status.clone();
                                            s.add_database_row(db_idx, &t, &st);
                                        })
                                    })
                                    .child(move || {
                                        text("Submit entry").size(TEXT_UI).color(palette.bg);
                                    });
                            });
                    });
                }
                DatabaseViewKind::Feed => {
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            for (id, title, st, dt, _) in rows.iter().cloned() {
                                let id_c = id.clone();
                                surface()
                                    .modifier(
                                        Modifier::new().fill_max_width().padding_all(SPACE_XS),
                                    )
                                    .shape(Shape::rounded_rectangle(RADIUS_CARD))
                                    .style(SurfaceStyle::Filled {
                                        color: palette.surface,
                                    })
                                    .on_click(move || {
                                        app.with_mut(|s| s.selected_db_row = Some(id_c.clone()))
                                    })
                                    .child(move || {
                                        let title = title.clone();
                                        let st = st.clone();
                                        let dt = dt.clone();
                                        column()
                                            .modifier(Modifier::new().padding_all(SPACE_LG))
                                            .children(move || {
                                                text(format!("{dt} · {st}"))
                                                    .size(TEXT_META)
                                                    .color(palette.accent);
                                                text(title.clone())
                                                    .size(TEXT_HEADING)
                                                    .color(palette.text);
                                            });
                                    });
                            }
                        });
                }
                DatabaseViewKind::List => {
                    let count = rows.len();
                    card_container(palette).child(move || {
                        let rows = rows.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                for (i, (id, title, st, dt, _)) in rows.iter().cloned().enumerate()
                                {
                                    grouped_row(title, palette)
                                        .subtitle(format!("{st} · {dt}"))
                                        .show_divider(i + 1 < count)
                                        .on_click(move || {
                                            app.with_mut(|s| s.selected_db_row = Some(id.clone()))
                                        });
                                }
                            });
                    });
                }
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}
