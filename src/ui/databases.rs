use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, card_container, grouped_row, section_label},
};
use meteon_core::database::DatabaseViewKind;
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::{
        button::{ButtonVariant, button},
        lazy_list::{lazy_column, lazy_row},
        text::text,
        text_field::text_field,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn database_screen(app: State<AppState>, db_id: String, palette: Palette) {
    let snapshot = app.with(|s| {
        let idx = s.databases.iter().position(|d| d.id == db_id).unwrap_or(0);
        let db = s.databases.get(idx)?;
        let query = s.db_query.clone();
        let rows: Vec<(String, String, String)> = db
            .filtered_sorted_rows(&query)
            .into_iter()
            .map(|r| {
                let status = r
                    .values
                    .get("status")
                    .map(|v| v.as_display())
                    .unwrap_or_default();
                let date = r
                    .values
                    .get("date")
                    .map(|v| v.as_display())
                    .unwrap_or_default();
                (r.id.clone(), r.title.clone(), format!("{status} · {date}"))
            })
            .collect();
        let groups: Vec<(String, usize)> = db
            .group_rows(&db.filtered_sorted_rows(&query))
            .into_iter()
            .map(|(k, v)| (k, v.len()))
            .collect();
        Some((
            idx,
            db.name.clone(),
            db.active_view,
            query,
            rows,
            groups,
            s.selected_db_row.clone(),
        ))
    });

    let Some((db_idx, name, active_view, query, rows, groups, selected_row)) = snapshot else {
        text("Database not found").color(palette.text);
        return;
    };

    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            let name = name.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    text(name.clone()).size(TEXT_TITLE).color(palette.text);
                    button()
                        .variant(ButtonVariant::Filled)
                        .color(palette.accent)
                        .on_click(move || app.with_mut(|s| s.add_database_row(db_idx, "New entry")))
                        .child(|| {
                            text("+ New").size(TEXT_SMALL);
                        });
                });
        })
        .item(move || {
            let views = DatabaseViewKind::ALL;
            let _ = lazy_row()
                .modifier(Modifier::new().fill_max_width())
                .item_spacing(SPACE_XS)
                .items(views.len(), move |i| {
                    let v = views[i];
                    action_pill(v.label().to_string(), active_view == v, palette).on_click(
                        move || {
                            app.with_mut(|s| {
                                if let Some(db) = s.databases.get_mut(db_idx) {
                                    db.active_view = v;
                                }
                            });
                        },
                    );
                });
        })
        .item(move || {
            let query = query.clone();
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    text_field()
                        .outlined()
                        .modifier(Modifier::new().weight(1.0))
                        .initial_text(query.clone())
                        .placeholder("Search rows...")
                        .text_color(palette.text)
                        .on_change(move |val: String| {
                            app.with_mut(|s| s.db_query = val.clone());
                            val
                        });
                    spacer().modifier(Modifier::new().width(SPACE_SM));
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
                                s.toast = Some("Exported CSV locally.".into());
                            }
                        });
                    });
                });
        })
        .item({
            let rows_sel = rows.clone();
            move || {
                if let Some(sel_id) = &selected_row {
                    if let Some((_, title, meta)) =
                        rows_sel.iter().find(|(id, _, _)| id == sel_id).cloned()
                    {
                        card_container(palette).child(move || {
                            let title = title.clone();
                            let meta = meta.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                                .children(move || {
                                    text("Row detail").size(TEXT_META).color(palette.accent);
                                    text(title.clone()).size(TEXT_HEADING).color(palette.text);
                                    text(meta.clone())
                                        .size(TEXT_SMALL)
                                        .color(palette.text_muted);
                                    action_pill("Close".to_string(), false, palette).on_click(
                                        move || app.with_mut(|s| s.selected_db_row = None),
                                    );
                                });
                        });
                    }
                }
            }
        })
        .item(move || {
            let rows = rows.clone();
            let groups = groups.clone();
            section_label(
                format!("{} view · {} rows", active_view.label(), rows.len()),
                palette,
            );
            match active_view {
                DatabaseViewKind::Board | DatabaseViewKind::Chart | DatabaseViewKind::Dashboard => {
                    let count = groups.len();
                    card_container(palette).child(move || {
                        let groups = groups.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                for (i, (group, n)) in groups.iter().cloned().enumerate() {
                                    grouped_row(group, palette)
                                        .subtitle(format!("{n} items"))
                                        .show_divider(i + 1 < count);
                                }
                            });
                    });
                }
                _ => {
                    let count = rows.len();
                    card_container(palette).child(move || {
                        let rows = rows.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                for (i, (id, title, meta)) in rows.iter().cloned().enumerate() {
                                    grouped_row(title, palette)
                                        .subtitle(meta)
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
