//! S29-S39 Databases: header bar with split "+ ⌄", all 11 real virtualized layouts
//! (smooth at 1,000+ rows), property/filter/sort/color/automation/CSV sheets,
//! and fully editable row detail peek supporting all 19 property types.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    clock::{month_grid, parse_iso_date, today_iso},
    database::{
        DatabaseDef, DatabaseRow, DatabaseViewKind, FilterOp, PropValue, PropertyDef, PropertyType,
        RollupOp, RowOpenMode, calendar_month_map, chart_buckets, compute_column_total,
        match_color_rule, parse_place_coords, resolve_property_display, timeline_items,
    },
};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::{lazy_column, lazy_row},
        scrollable::ScrollBarBehavior,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Color, Dp, Modifier, State, tessera};

type BoardCardItem = (String, String, Color);
type BoardGroup = (String, Vec<BoardCardItem>);
type RowFieldEntry = (PropertyDef, PropValue, String, Vec<(String, String)>);

fn find_db(s: &AppState, db_id: &str) -> Option<DatabaseDef> {
    s.databases
        .iter()
        .find(|d| d.id == db_id)
        .or_else(|| s.databases.first())
        .cloned()
}

fn color_tint(rule_color: Option<&str>, p: Palette) -> Color {
    match rule_color.map(|s| s.to_lowercase()).as_deref() {
        Some("green") => {
            if p.is_dark {
                Color::new(0.08, 0.16, 0.11, 1.0)
            } else {
                Color::new(0.92, 0.97, 0.93, 1.0)
            }
        }
        Some("blue") => {
            if p.is_dark {
                Color::new(0.08, 0.12, 0.19, 1.0)
            } else {
                Color::new(0.92, 0.95, 0.99, 1.0)
            }
        }
        Some("red") => {
            if p.is_dark {
                Color::new(0.19, 0.09, 0.09, 1.0)
            } else {
                Color::new(0.99, 0.92, 0.92, 1.0)
            }
        }
        Some("yellow") | Some("orange") => {
            if p.is_dark {
                Color::new(0.19, 0.15, 0.07, 1.0)
            } else {
                Color::new(0.99, 0.96, 0.89, 1.0)
            }
        }
        Some("purple") => {
            if p.is_dark {
                Color::new(0.14, 0.10, 0.19, 1.0)
            } else {
                Color::new(0.95, 0.92, 0.99, 1.0)
            }
        }
        _ => Color::TRANSPARENT,
    }
}

fn row_status_badge(
    db: &DatabaseDef,
    row: &DatabaseRow,
    all_dbs: &[DatabaseDef],
    profile: &str,
) -> Option<String> {
    let status_prop = db
        .properties
        .iter()
        .find(|p| p.prop_type == PropertyType::Status)
        .or_else(|| {
            db.properties
                .iter()
                .find(|p| p.prop_type == PropertyType::Select)
        });
    if let Some(sp) = status_prop {
        let s = resolve_property_display(db, row, sp, all_dbs, profile);
        if !s.trim().is_empty() {
            return Some(s);
        }
    }
    None
}

fn row_summary_line(
    db: &DatabaseDef,
    row: &DatabaseRow,
    all_dbs: &[DatabaseDef],
    profile: &str,
) -> String {
    let mut parts = Vec::new();
    for p in db.properties.iter().filter(|p| !p.hidden) {
        if matches!(p.prop_type, PropertyType::Status | PropertyType::Button) {
            continue;
        }
        let v = resolve_property_display(db, row, p, all_dbs, profile);
        if !v.trim().is_empty() {
            parts.push(v);
            if parts.len() >= 3 {
                break;
            }
        }
    }
    parts.join(" · ")
}

fn month_label(year: i32, month: u32) -> String {
    let name = match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Month",
    };
    format!("{name} {year}")
}

fn prop_icon(pt: PropertyType) -> &'static [u8] {
    match pt {
        PropertyType::Text => icons::TYPE_ICON,
        PropertyType::Number => icons::HASH,
        PropertyType::Select | PropertyType::MultiSelect => icons::LIST,
        PropertyType::Status => icons::LIST_CHECKS,
        PropertyType::Date | PropertyType::CreatedTime | PropertyType::LastEditedTime => {
            icons::CALENDAR
        }
        PropertyType::Checkbox => icons::CHECK_SQUARE,
        PropertyType::Url => icons::LINK,
        PropertyType::Email => icons::AT_SIGN,
        PropertyType::Phone => icons::HASH,
        PropertyType::Files => icons::PAPERCLIP,
        PropertyType::Relation => icons::ARROW_LEFT_RIGHT,
        PropertyType::Rollup => icons::SIGMA,
        PropertyType::Formula => icons::CODE,
        PropertyType::Button => icons::ZAP,
        PropertyType::Place => icons::MAP_PIN,
        PropertyType::Profile => icons::USER,
    }
}

#[tessera]
pub fn database_screen(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let has_db = app.with(|s| find_db(s, &db_id).is_some());
    if !has_db {
        column()
            .modifier(Modifier::new().fill_max_size().padding_all(EDGE))
            .children(move || {
                ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                    app.with_mut(|s| {
                        s.go_back();
                    });
                });
                empty_state(
                    icons::DATABASE,
                    "No database yet".into(),
                    "Create a database to organize structured notes.".into(),
                    p,
                    scale,
                );
                spacer().modifier(Modifier::new().height(SPACE_12));
                primary_button("Create database".into(), true, p, scale).on_click(move || {
                    app.with_mut(|s| {
                        let id = s.create_database("Database");
                        s.navigate(meteon_core::model::Route::Database(id));
                    });
                });
            });
        return;
    }

    let db_key = db_id.clone();
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let k_hdr = db_key.clone();
            let k_body = db_key.clone();
            let k_lay = db_key.clone();
            let k_set = db_key.clone();
            let k_prop = db_key.clone();
            let k_filt = db_key.clone();
            let k_sort = db_key.clone();
            let k_col = db_key.clone();
            let k_auto = db_key.clone();
            let k_csv = db_key.clone();
            let k_row = db_key.clone();

            let (current_layout, row_count, _rev) = app.with(|s| {
                let db = find_db(s, &k_body);
                let lay = db
                    .as_ref()
                    .map(|d| d.active_view)
                    .unwrap_or(DatabaseViewKind::Table);
                let cnt = db
                    .as_ref()
                    .map(|d| s.db_filtered_indices_readonly(&d.id).len())
                    .unwrap_or(0);
                (lay, cnt, s.db_rev)
            });

            column()
                .modifier(Modifier::new().fill_max_size())
                .children(move || {
                    database_header(app, k_hdr.clone(), p, scale);
                    match current_layout {
                        DatabaseViewKind::Table => {
                            table_view(app, k_body.clone(), row_count, p, scale);
                        }
                        DatabaseViewKind::Board => {
                            board_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Calendar => {
                            calendar_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::List => {
                            list_view(app, k_body.clone(), row_count, p, scale);
                        }
                        DatabaseViewKind::Gallery => {
                            gallery_view(app, k_body.clone(), row_count, p, scale);
                        }
                        DatabaseViewKind::Timeline => {
                            timeline_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Chart => {
                            chart_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Form => {
                            form_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Dashboard => {
                            dashboard_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Map => {
                            map_view(app, k_body.clone(), p, scale);
                        }
                        DatabaseViewKind::Feed => {
                            feed_view(app, k_body.clone(), row_count, p, scale);
                        }
                    }
                });

            if app.with(|s| s.db_layout_picker_open) {
                layout_picker_sheet(app, k_lay.clone(), p, scale);
            }
            if app.with(|s| s.db_view_settings_open) {
                view_settings_sheet(app, k_set.clone(), p, scale);
            }
            if app.with(|s| s.db_props_sheet_open) {
                properties_sheet(app, k_prop.clone(), p, scale);
            }
            if app.with(|s| s.db_filter_sheet_open) {
                filters_sheet(app, k_filt.clone(), p, scale);
            }
            if app.with(|s| s.db_sort_sheet_open) {
                sort_group_sheet(app, k_sort.clone(), p, scale);
            }
            if app.with(|s| s.db_color_rules_open) {
                color_rules_sheet(app, k_col.clone(), p, scale);
            }
            if app.with(|s| s.db_automations_open) {
                automations_sheet(app, k_auto.clone(), p, scale);
            }
            if app.with(|s| s.db_import_csv_open) {
                import_csv_sheet(app, k_csv.clone(), p, scale);
            }
            if app.with(|s| s.selected_db_row.is_some()) {
                row_detail_sheet(app, k_row.clone(), p, scale);
            }
        });
}

#[tessera]
fn database_header(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (
        title,
        desc,
        current_layout,
        search_open,
        filter_count,
        sort_count,
        total_count,
        shown_count,
    ) = app.with(|s| {
        let db = find_db(s, &db_id);
        let tc = db.as_ref().map(|d| d.rows.len()).unwrap_or(0);
        let sc = db
            .as_ref()
            .map(|d| s.db_filtered_indices_readonly(&d.id).len())
            .unwrap_or(0);
        let fc = db
            .as_ref()
            .map(|d| d.filters.len() + usize::from(d.filter_expr.is_some()))
            .unwrap_or(0);
        let soc = db.as_ref().map(|d| d.sorts.len()).unwrap_or(0);
        (
            db.as_ref().map(|d| d.name.clone()).unwrap_or_default(),
            db.as_ref()
                .map(|d| d.description.clone())
                .unwrap_or_default(),
            db.as_ref()
                .map(|d| d.active_view)
                .unwrap_or(DatabaseViewKind::Table),
            s.db_search_open,
            fc,
            soc,
            tc,
            sc,
        )
    });

    let k_add = db_id.clone();
    let k_tab = db_id.clone();
    let k_clr = db_id.clone();
    let k_q = db_id.clone();
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, SPACE_8),
        )
        .children(move || {
            let title = title.clone();
            let desc = desc.clone();
            let k_add = k_add.clone();
            let k_tab = k_tab.clone();
            let k_clr = k_clr.clone();
            let k_q = k_q.clone();

            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let k_add = k_add.clone();
                    let title = title.clone();
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                        app.with_mut(|s| {
                            s.go_back();
                        });
                    });
                    spacer().modifier(Modifier::new().width(SPACE_4));
                    txt(title, FS_H2, 700, p.text, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().weight(1.0));
                    ghost_icon(icons::SEARCH, p.text_muted, "Search".into())
                        .on_click(move || app.with_mut(|s| s.db_search_open = !s.db_search_open));
                    ghost_icon(
                        icons::FILTER,
                        if filter_count > 0 {
                            p.accent
                        } else {
                            p.text_muted
                        },
                        "Filter".into(),
                    )
                    .on_click(move || app.with_mut(|s| s.db_filter_sheet_open = true));
                    ghost_icon(icons::SLIDERS_HORIZONTAL, p.text_muted, "Settings".into())
                        .on_click(move || app.with_mut(|s| s.db_view_settings_open = true));
                    spacer().modifier(Modifier::new().width(SPACE_4));
                    split_blue_button(p)
                        .on_add(move || {
                            app.with_mut(|s| {
                                let _ = s.add_db_row_open_peek(&k_add, "");
                            });
                        })
                        .on_menu(move || app.with_mut(|s| s.db_layout_picker_open = true));
                });

            if !desc.trim().is_empty() {
                spacer().modifier(Modifier::new().height(Dp(2.0)));
                txt(desc, FS_CAPTION, 400, p.text_muted, scale)
                    .family("Inter")
                    .single_line(true);
            }

            if search_open {
                spacer().modifier(Modifier::new().height(SPACE_8));
                let q = app.with(|s| s.db_query.clone());
                clean_input(
                    q,
                    "Filter rows…".into(),
                    false,
                    true,
                    false,
                    FS_SECTION,
                    p,
                    scale,
                )
                .family("Inter")
                .on_change(move |v: String| {
                    app.with_mut(|s| s.set_db_query(&k_q, v.clone()));
                    v
                });
            }

            if filter_count > 0 || sort_count > 0 || shown_count != total_count {
                spacer().modifier(Modifier::new().height(SPACE_6));
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let k_clr2 = k_clr.clone();
                        txt(
                            format!("{shown_count} of {total_count}"),
                            FS_CAPTION,
                            500,
                            p.text_muted,
                            scale,
                        )
                        .family("Inter")
                        .single_line(true);
                        spacer().modifier(Modifier::new().width(SPACE_8));
                        if filter_count > 0 {
                            chip(format!("{filter_count} filter"), true, p, scale)
                                .on_click(move || app.with_mut(|s| s.db_filter_sheet_open = true));
                            spacer().modifier(Modifier::new().width(SPACE_6));
                        }
                        if sort_count > 0 {
                            chip(format!("{sort_count} sort"), true, p, scale)
                                .on_click(move || app.with_mut(|s| s.db_sort_sheet_open = true));
                            spacer().modifier(Modifier::new().width(SPACE_6));
                        }
                        text_action("Clear".into(), p.accent, scale).on_click(move || {
                            app.with_mut(|s| s.clear_db_filters_and_query(&k_clr2));
                        });
                    });
            }

            spacer().modifier(Modifier::new().height(SPACE_8));
            lazy_row()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width())
                .item_spacing(SPACE_6)
                .items(DatabaseViewKind::ALL.len(), move |i| {
                    let lay = DatabaseViewKind::ALL[i];
                    let k_t = k_tab.clone();
                    chip(lay.label().into(), lay == current_layout, p, scale)
                        .on_click(move || app.with_mut(|s| s.set_db_layout(&k_t, lay)));
                });
        });
}

#[tessera]
fn table_header_row(col2_name: String, col3_name: String, p: Palette, scale: f32) {
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, Dp(0.0)),
        )
        .children(move || {
            let c2 = col2_name.clone();
            let c3 = col3_name.clone();
            hline(p.divider);
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(Dp(36.0))
                        .padding_symmetric(SPACE_8, Dp(0.0)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    icon_vec(icons::TYPE_ICON, Dp(14.0), p.text_muted);
                    spacer().modifier(Modifier::new().width(SPACE_6));
                    txt("Title".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().weight(1.0));
                    if !c2.is_empty() {
                        txt(c2.clone(), FS_CAPTION, 600, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                    }
                    if !c3.is_empty() {
                        spacer().modifier(Modifier::new().width(SPACE_12));
                        txt(c3.clone(), FS_CAPTION, 600, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                    }
                });
            hline(p.divider);
        });
}

#[allow(clippy::too_many_arguments)]
#[tessera]
fn table_data_row(
    app: State<AppState>,
    rid: String,
    rtitle: String,
    is_sub: bool,
    tint: Color,
    col2_is_pill: bool,
    col2_text: String,
    col3_text: String,
    p: Palette,
    scale: f32,
) {
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, Dp(0.0)),
        )
        .children(move || {
            let rid_c = rid.clone();
            let rtitle = rtitle.clone();
            let col2_text = col2_text.clone();
            let col3_text = col3_text.clone();
            surface()
                .modifier(Modifier::new().fill_max_width().height(ROW_HEIGHT))
                .style(SurfaceStyle::Filled { color: tint })
                .on_click(move || {
                    app.with_mut(|s| s.selected_db_row = Some(rid_c.clone()));
                })
                .child(move || {
                    let rtitle = rtitle.clone();
                    let col2_text = col2_text.clone();
                    let col3_text = col3_text.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_size()
                                .padding_symmetric(SPACE_8, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            if is_sub {
                                spacer().modifier(Modifier::new().width(SPACE_12));
                            }
                            icon_vec(icons::FILE_TEXT, Dp(16.0), p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            txt(rtitle.clone(), FS_SECTION, 500, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            if !col2_text.trim().is_empty() {
                                if col2_is_pill {
                                    status_pill(col2_text.clone(), p, scale);
                                } else {
                                    txt(col2_text.clone(), FS_CAPTION, 500, p.text_muted, scale)
                                        .family("Inter")
                                        .single_line(true);
                                }
                            }
                            if !col3_text.trim().is_empty() {
                                spacer().modifier(Modifier::new().width(SPACE_12));
                                txt(col3_text.clone(), FS_CAPTION, 500, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                            }
                        });
                });
            hline(p.divider);
        });
}

#[tessera]
fn table_footer(
    app: State<AppState>,
    db_id: String,
    row_count: usize,
    summary: String,
    p: Palette,
    scale: f32,
) {
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(EDGE, Dp(0.0)),
        )
        .children(move || {
            let db_id = db_id.clone();
            let summary = summary.clone();
            if row_count == 0 {
                empty_state(
                    icons::TABLE,
                    "No matching rows".into(),
                    "Add a row or clear active filters.".into(),
                    p,
                    scale,
                );
            }
            if !summary.is_empty() {
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(Dp(34.0))
                            .padding_symmetric(SPACE_8, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        txt(summary.clone(), FS_CAPTION, 500, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                    });
                hline(p.divider);
            }
            surface()
                .modifier(Modifier::new().fill_max_width().height(Dp(44.0)))
                .style(SurfaceStyle::Filled {
                    color: Color::TRANSPARENT,
                })
                .on_click(move || {
                    app.with_mut(|s| {
                        let _ = s.add_db_row_open_peek(&db_id, "");
                    });
                })
                .child(move || {
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_size()
                                .padding_symmetric(SPACE_8, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon_vec(icons::PLUS, Dp(16.0), p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            txt("New item".into(), FS_SECTION, 400, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                        });
                });
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[tessera]
fn table_view(app: State<AppState>, db_id: String, row_count: usize, p: Palette, scale: f32) {
    let (second_prop, third_prop, totals_summary) = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return (None, None, String::new());
        };
        let vis: Vec<PropertyDef> = db
            .properties
            .iter()
            .filter(|pr| !pr.hidden && pr.prop_type != PropertyType::Button)
            .cloned()
            .collect();
        let p2 = vis.first().cloned();
        let p3 = vis.get(1).cloned();
        let mut parts = Vec::new();
        if row_count > 0 && !db.column_totals.is_empty() {
            let idx = s.db_filtered_indices_readonly(&db.id);
            for pr in [p2.as_ref(), p3.as_ref()].into_iter().flatten() {
                if let Some(&op) = db.column_totals.get(&pr.id) {
                    let val = compute_column_total(
                        &db,
                        &idx,
                        pr,
                        op,
                        &s.databases,
                        &s.prefs.profile.display_name,
                    );
                    parts.push(format!("{}: {} ({val})", pr.name, op.label()));
                }
            }
        }
        (p2, p3, parts.join("  ·  "))
    });

    let c2n = second_prop
        .as_ref()
        .map(|x| x.name.clone())
        .unwrap_or_default();
    let c3n = third_prop
        .as_ref()
        .map(|x| x.name.clone())
        .unwrap_or_default();
    let k_rows = db_id.clone();
    let k_foot = db_id.clone();

    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_width().weight(1.0))
        .item(move || {
            table_header_row(c2n.clone(), c3n.clone(), p, scale);
        })
        .items(row_count, move |pos| {
            let k_r = k_rows.clone();
            let p2r = second_prop.clone();
            let p3r = third_prop.clone();
            let info = app.with(|s| {
                let db = find_db(s, &k_r)?;
                let idx = *s.db_filtered_indices_readonly(&db.id).get(pos)?;
                let r = db.rows.get(idx)?;
                let tint = color_tint(match_color_rule(&db, r), p);
                let (is_pill, v2) = p2r
                    .as_ref()
                    .map(|pr| {
                        (
                            matches!(pr.prop_type, PropertyType::Status | PropertyType::Select),
                            resolve_property_display(
                                &db,
                                r,
                                pr,
                                &s.databases,
                                &s.prefs.profile.display_name,
                            ),
                        )
                    })
                    .unwrap_or((false, String::new()));
                let v3 = p3r
                    .as_ref()
                    .map(|pr| {
                        resolve_property_display(
                            &db,
                            r,
                            pr,
                            &s.databases,
                            &s.prefs.profile.display_name,
                        )
                    })
                    .unwrap_or_default();
                let title = if r.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    r.title.clone()
                };
                Some((
                    r.id.clone(),
                    title,
                    r.parent_row_id.is_some(),
                    tint,
                    is_pill,
                    v2,
                    v3,
                ))
            });
            if let Some((rid, rtitle, is_sub, tint, is_pill, v2, v3)) = info {
                table_data_row(app, rid, rtitle, is_sub, tint, is_pill, v2, v3, p, scale);
            }
        })
        .item(move || {
            table_footer(
                app,
                k_foot.clone(),
                row_count,
                totals_summary.clone(),
                p,
                scale,
            );
        });
}

#[tessera]
fn board_column_card(
    app: State<AppState>,
    db_id: String,
    group_prop_id: String,
    grp_name: String,
    cards: Vec<BoardCardItem>,
    p: Palette,
    scale: f32,
) {
    surface()
        .modifier(Modifier::new().width(Dp(246.0)).fill_max_height())
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.pill,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .child(move || {
            let db_id = db_id.clone();
            let group_prop_id = group_prop_id.clone();
            let grp_name = grp_name.clone();
            let cards = cards.clone();
            let len = cards.len();
            column()
                .modifier(Modifier::new().fill_max_size().padding_all(SPACE_12))
                .children(move || {
                    let db_id = db_id.clone();
                    let group_prop_id = group_prop_id.clone();
                    let grp_name = grp_name.clone();
                    let grp_hdr = grp_name.clone();
                    let cards = cards.clone();
                    row()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            status_pill(grp_hdr.clone(), p, scale);
                            spacer().modifier(Modifier::new().width(SPACE_6));
                            txt(format!("{len}"), FS_CAPTION, 500, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    lazy_column()
                        .scrollbar_behavior(ScrollBarBehavior::Hidden)
                        .modifier(Modifier::new().fill_max_width().weight(1.0))
                        .item_spacing(SPACE_8)
                        .items(cards.len(), move |ci| {
                            let (rid, rt, tint) = cards[ci].clone();
                            let fill = if tint == Color::TRANSPARENT {
                                p.card
                            } else {
                                tint
                            };
                            surface()
                                .modifier(Modifier::new().fill_max_width())
                                .style(SurfaceStyle::FilledOutlined {
                                    fill_color: fill,
                                    border_color: p.divider,
                                    border_width: Dp(1.0),
                                })
                                .shape(Shape::rounded_rectangle(RADIUS_8))
                                .on_click(move || {
                                    app.with_mut(|s| s.selected_db_row = Some(rid.clone()));
                                })
                                .child(move || {
                                    let rt = rt.clone();
                                    column()
                                        .modifier(
                                            Modifier::new().fill_max_width().padding_all(SPACE_12),
                                        )
                                        .children(move || {
                                            txt(rt.clone(), FS_SECTION, 500, p.text, scale)
                                                .family("Inter")
                                                .single_line(true);
                                        });
                                });
                        })
                        .item(move || {
                            let db_a = db_id.clone();
                            let gp_a = group_prop_id.clone();
                            let val_a = grp_name.clone();
                            text_action("+ New".into(), p.text_muted, scale).on_click(move || {
                                app.with_mut(|s| {
                                    let rid = s.add_db_row_open_peek(&db_a, "");
                                    if let Some(row_id) = rid
                                        && !gp_a.is_empty()
                                        && val_a != "Unassigned"
                                    {
                                        s.set_db_row_value(
                                            &db_a,
                                            &row_id,
                                            &gp_a,
                                            PropValue::Text(val_a.clone()),
                                        );
                                    }
                                });
                            });
                        });
                });
        });
}

#[tessera]
fn board_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (group_prop_id, groups) = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return (String::new(), Vec::new());
        };
        let gp = db
            .default_group_prop_id()
            .map(str::to_string)
            .unwrap_or_default();
        let idx = s.db_filtered_indices_readonly(&db.id);
        let raw_groups = db.group_indices_ordered(
            &idx,
            if gp.is_empty() {
                None
            } else {
                Some(gp.as_str())
            },
            &s.databases,
            &s.prefs.profile.display_name,
        );
        let mapped: Vec<BoardGroup> = raw_groups
            .into_iter()
            .map(|(lbl, idxs)| {
                let cards = idxs
                    .into_iter()
                    .filter_map(|i| db.rows.get(i))
                    .map(|r| {
                        let t = if r.title.trim().is_empty() {
                            "Untitled".into()
                        } else {
                            r.title.clone()
                        };
                        (r.id.clone(), t, color_tint(match_color_rule(&db, r), p))
                    })
                    .collect();
                (lbl, cards)
            })
            .collect();
        (gp, mapped)
    });

    if groups.is_empty() {
        empty_state(
            icons::KANBAN,
            "No columns yet".into(),
            "Add a Status or Select property to group board cards.".into(),
            p,
            scale,
        );
        return;
    }

    let g_len = groups.len();
    lazy_row()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_8),
        )
        .item_spacing(SPACE_12)
        .items(g_len, move |gi| {
            let (grp_name, cards) = groups[gi].clone();
            board_column_card(
                app,
                db_id.clone(),
                group_prop_id.clone(),
                grp_name,
                cards,
                p,
                scale,
            );
        });
}

#[tessera]
fn calendar_day_cell(
    app: State<AppState>,
    iso: String,
    day_num: String,
    count: usize,
    selected: bool,
    p: Palette,
    scale: f32,
) {
    surface()
        .modifier(Modifier::new().size(Dp(44.0), Dp(44.0)))
        .style(SurfaceStyle::Filled {
            color: if selected {
                p.accent_soft
            } else {
                Color::TRANSPARENT
            },
        })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .content_alignment(Alignment::Center)
        .on_click(move || {
            app.with_mut(|s| s.db_cal_selected_day = Some(iso.clone()));
        })
        .child(move || {
            let day_num = day_num.clone();
            column()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .main_axis_alignment(MainAxisAlignment::Center)
                .children(move || {
                    txt(
                        day_num.clone(),
                        FS_CAPTION,
                        if selected || count > 0 { 600 } else { 400 },
                        if selected { p.accent } else { p.text },
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    if count > 0 {
                        surface()
                            .modifier(Modifier::new().size(Dp(6.0), Dp(6.0)))
                            .style(SurfaceStyle::Filled { color: p.accent })
                            .shape(Shape::Ellipse);
                    }
                });
        });
}

#[tessera]
fn calendar_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (year, month, selected_day, date_prop_name, has_date_prop, month_map, unscheduled_count) =
        app.with(|s| {
            let Some(db) = find_db(s, &db_id) else {
                return (
                    2026,
                    12,
                    None,
                    String::new(),
                    false,
                    std::collections::BTreeMap::new(),
                    0,
                );
            };
            let dp = db.default_date_prop_id().map(str::to_string);
            let dp_name = dp
                .as_deref()
                .and_then(|id| db.properties.iter().find(|pr| pr.id == id))
                .map(|pr| pr.name.clone())
                .unwrap_or_default();
            let idx = s.db_filtered_indices_readonly(&db.id);
            let map = if let Some(dp_id) = dp.as_deref() {
                calendar_month_map(&db, &idx, dp_id, s.db_cal_year, s.db_cal_month)
            } else {
                std::collections::BTreeMap::new()
            };
            let unsched = if let Some(dp_id) = dp.as_deref() {
                idx.iter()
                    .filter(|&&i| {
                        let raw = db.rows[i]
                            .values
                            .get(dp_id)
                            .map(PropValue::as_display)
                            .unwrap_or_default();
                        parse_iso_date(&raw).is_none()
                    })
                    .count()
            } else {
                idx.len()
            };
            (
                s.db_cal_year,
                s.db_cal_month,
                s.db_cal_selected_day.clone(),
                dp_name,
                dp.is_some(),
                map,
                unsched,
            )
        });

    if !has_date_prop {
        empty_state(
            icons::CALENDAR,
            "Add a Date property".into(),
            "Calendar needs a Date property to place rows on days.".into(),
            p,
            scale,
        );
        return;
    }

    let grid = month_grid(year, month);
    let sel_iso = selected_day.unwrap_or_else(today_iso);
    let day_rows: Vec<(String, String, String)> = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return Vec::new();
        };
        month_map
            .get(&sel_iso)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|i| db.rows.get(i))
            .map(|r| {
                let st = row_status_badge(&db, r, &s.databases, &s.prefs.profile.display_name)
                    .unwrap_or_default();
                let t = if r.title.trim().is_empty() {
                    "Untitled".into()
                } else {
                    r.title.clone()
                };
                (r.id.clone(), t, st)
            })
            .collect()
    });

    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item(move || {
            let grid = grid.clone();
            let month_map = month_map.clone();
            let sel_iso = sel_iso.clone();
            let date_prop_name = date_prop_name.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            ghost_icon(icons::CHEVRON_LEFT, p.text, "Prev".into())
                                .on_click(move || app.with_mut(|s| s.shift_db_cal_month(-1)));
                            txt(month_label(year, month), FS_SHEET_TITLE, 600, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            ghost_icon(icons::CHEVRON_RIGHT, p.text, "Next".into())
                                .on_click(move || app.with_mut(|s| s.shift_db_cal_month(1)));
                            spacer().modifier(Modifier::new().weight(1.0));
                            chip("Today".into(), false, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    let t = today_iso();
                                    if let Some((y, m, _)) = parse_iso_date(&t) {
                                        s.db_cal_year = y;
                                        s.db_cal_month = m;
                                    }
                                    s.db_cal_selected_day = Some(t);
                                });
                            });
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .children(move || {
                            for d in ["M", "T", "W", "T", "F", "S", "S"] {
                                txt(d.into(), FS_CAPTION, 600, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                            }
                        });
                    spacer().modifier(Modifier::new().height(SPACE_6));
                    for wk in 0..6 {
                        let row_cells: Vec<Option<String>> = grid[wk * 7..(wk + 1) * 7].to_vec();
                        let month_map = month_map.clone();
                        let sel_iso = sel_iso.clone();
                        row()
                            .modifier(Modifier::new().fill_max_width())
                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                            .children(move || {
                                for cell in row_cells.iter().cloned() {
                                    if let Some(iso) = cell {
                                        let day_num = iso
                                            .split('-')
                                            .nth(2)
                                            .unwrap_or("1")
                                            .trim_start_matches('0')
                                            .to_string();
                                        let count =
                                            month_map.get(&iso).map(|v| v.len()).unwrap_or(0);
                                        let selected = iso == sel_iso;
                                        calendar_day_cell(
                                            app, iso, day_num, count, selected, p, scale,
                                        );
                                    } else {
                                        spacer().modifier(Modifier::new().size(Dp(44.0), Dp(44.0)));
                                    }
                                }
                            });
                    }
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt(
                        format!(
                            "{sel_iso} · by {date_prop_name} ({unscheduled_count} unscheduled)"
                        ),
                        FS_CAPTION,
                        600,
                        p.text_muted,
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_6));
                });
        })
        .item(move || {
            let day_rows = day_rows.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let day_rows = day_rows.clone();
                    grouped_list(p).children(move || {
                        let len = day_rows.len();
                        if len == 0 {
                            list_row(
                                "No entries on this day".into(),
                                false,
                                false,
                                false,
                                p,
                                scale,
                            )
                            .leading_svg(icons::CALENDAR);
                        } else {
                            for (idx, (rid, rt, st)) in day_rows.iter().cloned().enumerate() {
                                let mut lr = list_row(rt, true, false, idx + 1 < len, p, scale)
                                    .leading_svg(icons::FILE_TEXT)
                                    .on_click(move || {
                                        app.with_mut(|s| s.selected_db_row = Some(rid.clone()));
                                    });
                                if !st.is_empty() {
                                    lr = lr.trailing_text(st);
                                }
                                let _ = lr;
                            }
                        }
                    });
                    spacer().modifier(Modifier::new().height(Dp(80.0)));
                });
        });
}

#[tessera]
fn list_view(app: State<AppState>, db_id: String, row_count: usize, p: Palette, scale: f32) {
    if row_count == 0 {
        empty_state(
            icons::LAYOUT_LIST,
            "No rows yet".into(),
            "Tap + to add your first entry.".into(),
            p,
            scale,
        );
        return;
    }
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, Dp(0.0)),
        )
        .items(row_count, move |pos| {
            let k_r = db_id.clone();
            let info = app.with(|s| {
                let db = find_db(s, &k_r)?;
                let idx = *s.db_filtered_indices_readonly(&db.id).get(pos)?;
                let r = db.rows.get(idx)?;
                let title = if r.title.trim().is_empty() {
                    "Untitled".into()
                } else {
                    r.title.clone()
                };
                let st = row_status_badge(&db, r, &s.databases, &s.prefs.profile.display_name)
                    .unwrap_or_default();
                let sub = row_summary_line(&db, r, &s.databases, &s.prefs.profile.display_name);
                Some((r.id.clone(), title, sub, st))
            });
            if let Some((rid, title, sub, st)) = info {
                let mut lr = list_row(title, true, false, pos + 1 < row_count, p, scale)
                    .leading_svg(icons::FILE_TEXT)
                    .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())));
                if !sub.is_empty() {
                    lr = lr.subtitle(sub);
                }
                if !st.is_empty() {
                    lr = lr.trailing_text(st);
                }
                let _ = lr;
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[allow(clippy::too_many_arguments)]
#[tessera]
fn feed_card(
    app: State<AppState>,
    rid: String,
    title: String,
    sub: String,
    st: String,
    date_str: String,
    tint: Color,
    p: Palette,
    scale: f32,
) {
    let fill = if tint == Color::TRANSPARENT {
        p.card
    } else {
        tint
    };
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::FilledOutlined {
            fill_color: fill,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())))
        .child(move || {
            let title = title.clone();
            let sub = sub.clone();
            let st = st.clone();
            let date_str = date_str.clone();
            column()
                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
                .children(move || {
                    let title = title.clone();
                    let st = st.clone();
                    let date_str = date_str.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            txt(title.clone(), FS_SHEET_TITLE, 600, p.text, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            if !st.is_empty() {
                                status_pill(st.clone(), p, scale);
                            }
                        });
                    if !sub.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_6));
                        txt(sub.clone(), FS_SECTION, 400, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                    }
                    if !date_str.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_6));
                        row()
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                icon_vec(icons::CALENDAR, Dp(14.0), p.text_muted);
                                spacer().modifier(Modifier::new().width(SPACE_4));
                                txt(date_str.clone(), FS_CAPTION, 500, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                            });
                    }
                });
        });
}

#[tessera]
fn feed_view(app: State<AppState>, db_id: String, row_count: usize, p: Palette, scale: f32) {
    if row_count == 0 {
        empty_state(
            icons::LIST,
            "Empty feed".into(),
            "Add entries to see them as a chronological card stream.".into(),
            p,
            scale,
        );
        return;
    }
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item_spacing(SPACE_12)
        .items(row_count, move |pos| {
            let k_r = db_id.clone();
            let info = app.with(|s| {
                let db = find_db(s, &k_r)?;
                let idx = *s.db_filtered_indices_readonly(&db.id).get(pos)?;
                let r = db.rows.get(idx)?;
                let title = if r.title.trim().is_empty() {
                    "Untitled".into()
                } else {
                    r.title.clone()
                };
                let st = row_status_badge(&db, r, &s.databases, &s.prefs.profile.display_name)
                    .unwrap_or_default();
                let sub = row_summary_line(&db, r, &s.databases, &s.prefs.profile.display_name);
                let tint = color_tint(match_color_rule(&db, r), p);
                let date_str = db
                    .default_date_prop_id()
                    .and_then(|id| r.values.get(id))
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                Some((r.id.clone(), title, sub, st, date_str, tint))
            });
            if let Some((rid, title, sub, st, date_str, tint)) = info {
                feed_card(app, rid, title, sub, st, date_str, tint, p, scale);
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[allow(clippy::too_many_arguments)]
#[tessera]
fn gallery_card(
    app: State<AppState>,
    idx: usize,
    rid: String,
    rt: String,
    st: String,
    sub: String,
    p: Palette,
    scale: f32,
) {
    let tone = match idx % 3 {
        0 => Color::new(0.84, 0.88, 0.92, 1.0),
        1 => Color::new(0.90, 0.87, 0.82, 1.0),
        _ => Color::new(0.83, 0.89, 0.85, 1.0),
    };
    surface()
        .modifier(Modifier::new().weight(1.0))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())))
        .child(move || {
            let rt = rt.clone();
            let st = st.clone();
            let sub = sub.clone();
            column().children(move || {
                let rt = rt.clone();
                let st = st.clone();
                let sub = sub.clone();
                surface()
                    .modifier(Modifier::new().fill_max_width().height(Dp(72.0)))
                    .style(SurfaceStyle::Filled {
                        color: if p.is_dark { p.pill_active } else { tone },
                    });
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                    .children(move || {
                        txt(rt.clone(), FS_SECTION, 600, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        if !sub.is_empty() {
                            spacer().modifier(Modifier::new().height(Dp(2.0)));
                            txt(sub.clone(), FS_CAPTION, 400, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                        }
                        if !st.is_empty() {
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            status_pill(st.clone(), p, scale);
                        }
                    });
            });
        });
}

#[tessera]
fn gallery_view(app: State<AppState>, db_id: String, row_count: usize, p: Palette, scale: f32) {
    if row_count == 0 {
        empty_state(
            icons::LAYOUT_GRID,
            "No gallery cards".into(),
            "Tap + to add an entry.".into(),
            p,
            scale,
        );
        return;
    }
    let pairs = row_count.div_ceil(2);
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item_spacing(SPACE_12)
        .items(pairs, move |pair_idx| {
            let i0 = pair_idx * 2;
            let i1 = i0 + 1;
            let k_g = db_id.clone();
            let card_data = app.with(|s| {
                let db = find_db(s, &k_g)?;
                let idxs = s.db_filtered_indices_readonly(&db.id);
                let fetch = |pos: usize| {
                    let i = *idxs.get(pos)?;
                    let r = db.rows.get(i)?;
                    let title = if r.title.trim().is_empty() {
                        "Untitled".into()
                    } else {
                        r.title.clone()
                    };
                    let st = row_status_badge(&db, r, &s.databases, &s.prefs.profile.display_name)
                        .unwrap_or_default();
                    let sub = row_summary_line(&db, r, &s.databases, &s.prefs.profile.display_name);
                    Some((pos, r.id.clone(), title, st, sub))
                };
                Some((fetch(i0), fetch(i1)))
            });
            if let Some((c0, c1)) = card_data {
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .children(move || {
                        if let Some((idx, rid, rt, st, sub)) = c0.clone() {
                            gallery_card(app, idx, rid, rt, st, sub, p, scale);
                        }
                        spacer().modifier(Modifier::new().width(SPACE_12));
                        if let Some((idx, rid, rt, st, sub)) = c1.clone() {
                            gallery_card(app, idx, rid, rt, st, sub, p, scale);
                        } else {
                            spacer().modifier(Modifier::new().weight(1.0));
                        }
                    });
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[tessera]
fn timeline_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (has_date, items, unscheduled, min_iso, max_iso) = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return (false, Vec::new(), 0, None, None);
        };
        let Some(start_pid) = db.default_date_prop_id() else {
            return (false, Vec::new(), db.rows.len(), None, None);
        };
        let idx = s.db_filtered_indices_readonly(&db.id);
        let (tl, unsched, mn, mx) =
            timeline_items(&db, &idx, start_pid, db.timeline_end_prop_id.as_deref());
        let rows: Vec<(String, String, String, f32, f32)> = tl
            .into_iter()
            .filter_map(|it| {
                let r = db.rows.get(it.row_index)?;
                let t = if r.title.trim().is_empty() {
                    "Untitled".into()
                } else {
                    r.title.clone()
                };
                let span = if it.start_iso == it.end_iso {
                    it.start_iso
                } else {
                    format!("{} → {}", it.start_iso, it.end_iso)
                };
                Some((r.id.clone(), t, span, it.offset_frac, it.width_frac))
            })
            .collect();
        (true, rows, unsched.len(), mn, mx)
    });

    if !has_date {
        empty_state(
            icons::CLOCK,
            "Add a Date property".into(),
            "Timeline places rows along real dates.".into(),
            p,
            scale,
        );
        return;
    }

    let len = items.len();
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item_spacing(SPACE_8)
        .item(move || {
            let hdr = match (min_iso.as_deref(), max_iso.as_deref()) {
                (Some(a), Some(b)) => format!("{a}  →  {b}  ({unscheduled} unscheduled)"),
                _ => format!("No scheduled dates ({unscheduled} unscheduled)"),
            };
            txt(hdr, FS_CAPTION, 600, p.text_muted, scale)
                .family("Inter")
                .single_line(true);
        })
        .items(len, move |i| {
            let (rid, title, span, offset, width) = items[i].clone();
            let bar_track = 310.0_f64;
            let pad = Dp(bar_track * offset as f64);
            let bar_w = Dp((bar_track * width as f64).max(72.0));
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let rid = rid.clone();
                    let title = title.clone();
                    txt(span.clone(), FS_CAPTION, 400, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(2.0)));
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let rid = rid.clone();
                            let title = title.clone();
                            if pad.0 > 1.0 {
                                spacer().modifier(Modifier::new().width(pad));
                            }
                            surface()
                                .modifier(Modifier::new().width(bar_w).height(Dp(36.0)))
                                .style(SurfaceStyle::FilledOutlined {
                                    fill_color: p.accent_soft,
                                    border_color: p.accent,
                                    border_width: Dp(1.0),
                                })
                                .shape(Shape::rounded_rectangle(RADIUS_8))
                                .content_alignment(Alignment::CenterStart)
                                .on_click(move || {
                                    app.with_mut(|s| s.selected_db_row = Some(rid.clone()));
                                })
                                .child(move || {
                                    let title = title.clone();
                                    row()
                                        .modifier(
                                            Modifier::new().padding_symmetric(SPACE_8, Dp(0.0)),
                                        )
                                        .children(move || {
                                            txt(title.clone(), FS_CAPTION, 600, p.text, scale)
                                                .family("Inter")
                                                .single_line(true);
                                        });
                                });
                        });
                });
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[tessera]
fn chart_bars_card(heading: String, buckets: Vec<(String, usize)>, p: Palette, scale: f32) {
    let total: usize = buckets.iter().map(|x| x.1).sum::<usize>().max(1);
    let max_c: usize = buckets.iter().map(|x| x.1).max().unwrap_or(1).max(1);
    grouped_list(p).children(move || {
        let heading = heading.clone();
        let buckets = buckets.clone();
        column()
            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
            .children(move || {
                txt(heading.clone(), FS_SHEET_TITLE, 600, p.text, scale)
                    .family("Inter")
                    .single_line(true);
                spacer().modifier(Modifier::new().height(SPACE_12));
                for (lbl, cnt) in buckets.iter().cloned() {
                    let pct = (cnt * 100) / total;
                    let bar_w = Dp(260.0 * (cnt as f64 / max_c as f64).max(0.05));
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            let lbl = lbl.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .children(move || {
                                    txt(lbl.clone(), FS_CAPTION, 500, p.text, scale)
                                        .family("Inter")
                                        .single_line(true);
                                    spacer().modifier(Modifier::new().weight(1.0));
                                    txt(
                                        format!("{cnt} ({pct}%)"),
                                        FS_CAPTION,
                                        500,
                                        p.text_muted,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                });
                            spacer().modifier(Modifier::new().height(Dp(4.0)));
                            surface()
                                .modifier(Modifier::new().width(bar_w).height(Dp(16.0)))
                                .style(SurfaceStyle::Filled { color: p.accent })
                                .shape(Shape::rounded_rectangle(RADIUS_4));
                        });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                }
            });
    });
}

#[tessera]
fn chart_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (groupable_props, active_pid, active_name, buckets) = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return (Vec::new(), String::new(), String::new(), Vec::new());
        };
        let props: Vec<(String, String)> = db
            .properties
            .iter()
            .filter(|pr| {
                matches!(
                    pr.prop_type,
                    PropertyType::Status
                        | PropertyType::Select
                        | PropertyType::Checkbox
                        | PropertyType::Text
                        | PropertyType::Profile
                )
            })
            .map(|pr| (pr.id.clone(), pr.name.clone()))
            .collect();
        let pid = db
            .default_chart_prop_id()
            .map(str::to_string)
            .or_else(|| props.first().map(|x| x.0.clone()))
            .unwrap_or_default();
        let pname = db
            .properties
            .iter()
            .find(|pr| pr.id == pid)
            .map(|pr| pr.name.clone())
            .unwrap_or_else(|| "Value".into());
        let idx = s.db_filtered_indices_readonly(&db.id);
        let b = if pid.is_empty() {
            Vec::new()
        } else {
            chart_buckets(&db, &idx, &pid, &s.databases, &s.prefs.profile.display_name)
        };
        (props, pid, pname, b)
    });

    if buckets.is_empty() {
        empty_state(
            icons::BAR_CHART_3,
            "No chart data".into(),
            "Add a Status, Select, or Checkbox property to visualize counts.".into(),
            p,
            scale,
        );
        return;
    }

    let k_chip = db_id.clone();
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item(move || {
            let groupable_props = groupable_props.clone();
            let active_pid = active_pid.clone();
            let k_chip = k_chip.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let groupable_props = groupable_props.clone();
                    let active_pid = active_pid.clone();
                    let k_chip = k_chip.clone();
                    if groupable_props.len() > 1 {
                        lazy_row()
                            .scrollbar_behavior(ScrollBarBehavior::Hidden)
                            .modifier(Modifier::new().fill_max_width())
                            .item_spacing(SPACE_6)
                            .items(groupable_props.len(), move |i| {
                                let (pid, pname) = groupable_props[i].clone();
                                let k_c = k_chip.clone();
                                let active = pid == active_pid;
                                chip(pname, active, p, scale).on_click(move || {
                                    app.with_mut(|s| s.set_db_chart_prop(&k_c, Some(pid.clone())));
                                });
                            });
                        spacer().modifier(Modifier::new().height(SPACE_12));
                    }
                });
        })
        .item(move || {
            let active_name = active_name.clone();
            let buckets = buckets.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    chart_bars_card(format!("Rows by {active_name}"), buckets.clone(), p, scale);
                    spacer().modifier(Modifier::new().height(Dp(80.0)));
                });
        });
}

#[tessera]
fn dashboard_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (kpis, buckets) = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return (Vec::new(), Vec::new());
        };
        let idx = s.db_filtered_indices_readonly(&db.id);
        let mut cards = vec![
            ("Total rows".to_string(), db.rows.len().to_string()),
            ("Showing".to_string(), idx.len().to_string()),
            ("Properties".to_string(), db.properties.len().to_string()),
        ];
        if let Some(cb) = db
            .properties
            .iter()
            .find(|pr| pr.prop_type == PropertyType::Checkbox)
        {
            let pct = compute_column_total(
                &db,
                &idx,
                cb,
                RollupOp::PercentChecked,
                &s.databases,
                &s.prefs.profile.display_name,
            );
            cards.push((format!("{} %", cb.name), pct));
        }
        if let Some(np) = db
            .properties
            .iter()
            .find(|pr| pr.prop_type == PropertyType::Number)
        {
            let avg = compute_column_total(
                &db,
                &idx,
                np,
                RollupOp::Average,
                &s.databases,
                &s.prefs.profile.display_name,
            );
            let sum = compute_column_total(
                &db,
                &idx,
                np,
                RollupOp::Sum,
                &s.databases,
                &s.prefs.profile.display_name,
            );
            cards.push((format!("{} avg", np.name), avg));
            cards.push((format!("{} sum", np.name), sum));
        }
        let b = db
            .default_group_prop_id()
            .map(|pid| chart_buckets(&db, &idx, pid, &s.databases, &s.prefs.profile.display_name))
            .unwrap_or_default();
        (cards, b)
    });

    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item(move || {
            let kpis = kpis.clone();
            flow_row()
                .item_spacing(SPACE_12)
                .line_spacing(SPACE_12)
                .children(move || {
                    for (lbl, val) in kpis.iter() {
                        let lbl = lbl.clone();
                        let val = val.clone();
                        surface()
                            .modifier(Modifier::new().size(Dp(110.0), Dp(84.0)))
                            .style(SurfaceStyle::FilledOutlined {
                                fill_color: p.card,
                                border_color: p.divider,
                                border_width: Dp(1.0),
                            })
                            .shape(Shape::rounded_rectangle(RADIUS_12))
                            .child(move || {
                                let lbl = lbl.clone();
                                let val = val.clone();
                                column()
                                    .modifier(Modifier::new().fill_max_size().padding_all(SPACE_12))
                                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                    .children(move || {
                                        txt(lbl.clone(), FS_CAPTION, 500, p.text_muted, scale)
                                            .family("Inter")
                                            .single_line(true);
                                        txt(val.clone(), FS_H2, 700, p.text, scale)
                                            .family("Inter")
                                            .single_line(true);
                                    });
                            });
                    }
                });
        })
        .item(move || {
            let buckets = buckets.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    if !buckets.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_16));
                        chart_bars_card("Breakdown".into(), buckets.clone(), p, scale);
                    }
                    spacer().modifier(Modifier::new().height(Dp(80.0)));
                });
        });
}

#[tessera]
fn form_prop_field(
    app: State<AppState>,
    pr: PropertyDef,
    cur_val: PropValue,
    form_rev: u64,
    p: Palette,
    scale: f32,
) {
    let pname = pr.name.clone();
    let pid = pr.id.clone();
    let pt = pr.prop_type;
    let opts = pr.options.clone();
    spacer().modifier(Modifier::new().height(SPACE_12));
    txt(pname, FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    spacer().modifier(Modifier::new().height(Dp(4.0)));
    match pt {
        PropertyType::Checkbox => {
            let checked = matches!(cur_val, PropValue::Bool(true));
            toggle_switch(checked, p).on_toggle(move |v: bool| {
                app.with_mut(|s| {
                    s.db_form_values.insert(pid.clone(), PropValue::Bool(v));
                });
            });
        }
        PropertyType::Status | PropertyType::Select => {
            let cur_s = cur_val.as_display();
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    for opt in opts.iter().cloned() {
                        let pid_c = pid.clone();
                        let active = cur_s.eq_ignore_ascii_case(&opt.label);
                        let lbl = opt.label.clone();
                        chip(opt.label, active, p, scale).on_click(move || {
                            app.with_mut(|s| {
                                s.db_form_values
                                    .insert(pid_c.clone(), PropValue::Text(lbl.clone()));
                            });
                        });
                    }
                });
        }
        PropertyType::Number => {
            bare_input(
                cur_val.as_display(),
                "0".into(),
                false,
                FS_SECTION,
                400,
                p,
                scale,
            )
            .family("Inter")
            .sync_key(format!("form-{pid}"))
            .sync_rev(form_rev)
            .single_line(true)
            .on_change(move |v: String| {
                app.with_mut(|s| {
                    if let Ok(n) = v.trim().parse::<f64>() {
                        s.db_form_values.insert(pid.clone(), PropValue::Number(n));
                    } else if v.trim().is_empty() {
                        s.db_form_values.remove(&pid);
                    } else {
                        s.db_form_values
                            .insert(pid.clone(), PropValue::Text(v.clone()));
                    }
                });
                v
            });
            hline(p.divider);
        }
        _ => {
            let ph = match pt {
                PropertyType::Date => "YYYY-MM-DD",
                PropertyType::Place => "Label @ lat, lng",
                PropertyType::Url => "https://…",
                PropertyType::Email => "name@domain",
                _ => "Enter value…",
            };
            bare_input(
                cur_val.as_display(),
                ph.into(),
                false,
                FS_SECTION,
                400,
                p,
                scale,
            )
            .family("Inter")
            .sync_key(format!("form-{pid}"))
            .sync_rev(form_rev)
            .single_line(true)
            .on_change(move |v: String| {
                app.with_mut(|s| {
                    if v.trim().is_empty() {
                        s.db_form_values.remove(&pid);
                    } else {
                        s.db_form_values
                            .insert(pid.clone(), PropValue::Text(v.clone()));
                    }
                });
                v
            });
            hline(p.divider);
        }
    }
}

#[tessera]
fn form_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let props: Vec<PropertyDef> = app.with(|s| {
        find_db(s, &db_id)
            .map(|d| {
                d.properties
                    .into_iter()
                    .filter(|pr| !pr.hidden && !pr.prop_type.is_read_only())
                    .collect()
            })
            .unwrap_or_default()
    });
    let form_rev = app.with(|s| s.db_form_rev);
    let draft = app.with(|s| s.db_new_row_title.clone());
    let k_sub = db_id.clone();

    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item(move || {
            let props = props.clone();
            let k_sub = k_sub.clone();
            let draft = draft.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let props = props.clone();
                    let k_sub = k_sub.clone();
                    let draft = draft.clone();
                    grouped_list(p).children(move || {
                        let props = props.clone();
                        let k_sub = k_sub.clone();
                        let draft = draft.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
                            .children(move || {
                                let k_sub = k_sub.clone();
                                txt("New entry".into(), FS_SHEET_TITLE, 600, p.text, scale)
                                    .family("Inter")
                                    .single_line(true);
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                txt("Title".into(), FS_CAPTION, 600, p.text_muted, scale)
                                    .family("Inter")
                                    .single_line(true);
                                spacer().modifier(Modifier::new().height(Dp(4.0)));
                                bare_input(
                                    draft.clone(),
                                    "Entry title…".into(),
                                    false,
                                    FS_BODY,
                                    400,
                                    p,
                                    scale,
                                )
                                .family("Inter")
                                .sync_key(format!("db-form-title-{k_sub}"))
                                .sync_rev(form_rev)
                                .single_line(true)
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.db_new_row_title = v.clone());
                                    v
                                });
                                hline(p.divider);
                                for pr in props.iter().cloned() {
                                    let cur_val = app.with(|s| {
                                        s.db_form_values
                                            .get(&pr.id)
                                            .cloned()
                                            .unwrap_or(PropValue::Null)
                                    });
                                    form_prop_field(app, pr, cur_val, form_rev, p, scale);
                                }
                                spacer().modifier(Modifier::new().height(SPACE_16));
                                primary_button("Submit".into(), true, p, scale).on_click(
                                    move || {
                                        app.with_mut(|s| s.submit_db_form(&k_sub));
                                    },
                                );
                            });
                    });
                    spacer().modifier(Modifier::new().height(Dp(80.0)));
                });
        });
}

#[tessera]
fn map_canvas(app: State<AppState>, pins: Vec<(String, f64, f64)>, p: Palette) {
    surface()
        .modifier(Modifier::new().fill_max_width().height(Dp(180.0)))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: if p.is_dark {
                p.card
            } else {
                Color::new(0.93, 0.96, 0.98, 1.0)
            },
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_12))
        .child(move || {
            let pins = pins.clone();
            boxed()
                .modifier(Modifier::new().fill_max_size())
                .children(move || {
                    hline(p.divider);
                    for (rid, lat, lng) in pins.iter().cloned() {
                        let x_frac = ((lng + 180.0) / 360.0).clamp(0.06, 0.92);
                        let y_frac = ((90.0 - lat) / 180.0).clamp(0.10, 0.86);
                        boxed()
                            .modifier(
                                Modifier::new()
                                    .fill_max_size()
                                    .padding_symmetric(Dp(310.0 * x_frac), Dp(160.0 * y_frac)),
                            )
                            .children(move || {
                                let rid = rid.clone();
                                surface()
                                    .modifier(Modifier::new().size(Dp(16.0), Dp(16.0)))
                                    .style(SurfaceStyle::FilledOutlined {
                                        fill_color: p.accent,
                                        border_color: p.card,
                                        border_width: Dp(2.0),
                                    })
                                    .shape(Shape::Ellipse)
                                    .on_click(move || {
                                        app.with_mut(|s| s.selected_db_row = Some(rid.clone()));
                                    });
                            });
                    }
                });
        });
}

#[tessera]
fn map_view(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let pins: Vec<(String, String, String, f64, f64)> = app.with(|s| {
        let Some(db) = find_db(s, &db_id) else {
            return Vec::new();
        };
        let pid = db.default_place_prop_id();
        let idx = s.db_filtered_indices_readonly(&db.id);
        idx.into_iter()
            .filter_map(|i| {
                let r = db.rows.get(i)?;
                let raw = pid
                    .and_then(|id| r.values.get(id))
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                let (lbl, lat, lng) = parse_place_coords(&raw)?;
                let show_lbl = if lbl.is_empty() {
                    r.title.clone()
                } else {
                    format!("{} ({lbl})", r.title)
                };
                Some((
                    r.id.clone(),
                    show_lbl,
                    format!("{lat:.3}, {lng:.3}"),
                    lat,
                    lng,
                ))
            })
            .collect()
    });

    if pins.is_empty() {
        empty_state(
            icons::MAP,
            "No offline pins yet".into(),
            "Add a Place property like 'Kyoto @ 35.01, 135.76' (zero map tile requests).".into(),
            p,
            scale,
        );
        return;
    }

    let len = pins.len();
    let coords: Vec<(String, f64, f64)> = pins
        .iter()
        .map(|(id, _, _, la, ln)| (id.clone(), *la, *ln))
        .collect();
    lazy_column()
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .padding_symmetric(EDGE, SPACE_4),
        )
        .item(move || {
            let coords = coords.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let coords = coords.clone();
                    row()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon_vec(icons::MAP, Dp(16.0), p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_6));
                            txt(
                                format!("Offline coordinate map · {len} pins (no network tiles)"),
                                FS_CAPTION,
                                500,
                                p.text_muted,
                                scale,
                            )
                            .family("Inter")
                            .single_line(true);
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    map_canvas(app, coords.clone(), p);
                    spacer().modifier(Modifier::new().height(SPACE_12));
                });
        })
        .items(len, move |i| {
            let (rid, lbl, coord, _lat, _lng) = pins[i].clone();
            list_row(lbl, true, false, i + 1 < len, p, scale)
                .leading_svg(icons::MAP_PIN)
                .subtitle(coord)
                .on_click(move || app.with_mut(|s| s.selected_db_row = Some(rid.clone())));
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(80.0)));
        });
}

#[tessera]
fn layout_picker_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Layout".into())
        .on_dismiss(move || app.with_mut(|s| s.db_layout_picker_open = false))
        .children(move || {
            let k_p = db_id.clone();
            let cur = app.with(|s| {
                find_db(s, &k_p)
                    .map(|d| d.active_view)
                    .unwrap_or(DatabaseViewKind::Table)
            });
            layout_picker_grid(cur, p, scale).on_pick(move |lay: DatabaseViewKind| {
                app.with_mut(|s| {
                    s.set_db_layout(&k_p, lay);
                    s.db_layout_picker_open = false;
                });
            });
            spacer().modifier(Modifier::new().height(SPACE_16));
        });
}

#[tessera]
fn view_settings_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (cur, prop_cnt, filter_cnt, sort_cnt, open_mode, col_cnt, auto_cnt, db_name, db_desc) = app
        .with(|s| {
            let db = find_db(s, &db_id);
            (
                db.as_ref()
                    .map(|d| d.active_view)
                    .unwrap_or(DatabaseViewKind::Table),
                db.as_ref().map(|d| d.properties.len()).unwrap_or(0),
                db.as_ref().map(|d| d.filters.len()).unwrap_or(0),
                db.as_ref().map(|d| d.sorts.len()).unwrap_or(0),
                db.as_ref().map(|d| d.row_open_mode).unwrap_or_default(),
                db.as_ref().map(|d| d.color_rules.len()).unwrap_or(0),
                db.as_ref().map(|d| d.automations.len()).unwrap_or(0),
                db.as_ref().map(|d| d.name.clone()).unwrap_or_default(),
                db.as_ref()
                    .map(|d| d.description.clone())
                    .unwrap_or_default(),
            )
        });
    let k_name = db_id.clone();
    let k_desc = db_id.clone();
    let k_mode = db_id.clone();
    let k_exp = db_id.clone();

    txt("Name".into(), FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    bare_input(
        db_name,
        "Database name".into(),
        false,
        FS_SECTION,
        500,
        p,
        scale,
    )
    .family("Inter")
    .sync_key(format!("db-name-{k_name}"))
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.rename_database(&k_name, &v));
        v
    });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_6));
    txt("Description".into(), FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    bare_input(
        db_desc,
        "Optional description…".into(),
        false,
        FS_SECTION,
        400,
        p,
        scale,
    )
    .family("Inter")
    .sync_key(format!("db-desc-{k_desc}"))
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.set_db_description(&k_desc, &v));
        v
    });
    spacer().modifier(Modifier::new().height(SPACE_12));
    grouped_list(p).children(move || {
        let k_mode = k_mode.clone();
        let k_exp = k_exp.clone();
        list_row("Layout".into(), true, false, true, p, scale)
            .leading_svg(icons::LAYOUT_GRID)
            .trailing_text(cur.label().into())
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_layout_picker_open = true;
                });
            });
        list_row("Properties".into(), true, false, true, p, scale)
            .leading_svg(icons::LIST)
            .trailing_text(format!("{prop_cnt}"))
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_props_sheet_open = true;
                });
            });
        list_row("Filters".into(), true, false, true, p, scale)
            .leading_svg(icons::FILTER)
            .trailing_text(format!("{filter_cnt}"))
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_filter_sheet_open = true;
                });
            });
        list_row("Sort & group".into(), true, false, true, p, scale)
            .leading_svg(icons::ARROW_UP_DOWN)
            .trailing_text(format!("{sort_cnt}"))
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_sort_sheet_open = true;
                });
            });
        list_row("Color rules".into(), true, false, true, p, scale)
            .leading_svg(icons::PALETTE)
            .trailing_text(format!("{col_cnt}"))
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_color_rules_open = true;
                });
            });
        list_row("Automations".into(), true, false, true, p, scale)
            .leading_svg(icons::ZAP)
            .trailing_text(format!("{auto_cnt}"))
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_automations_open = true;
                });
            });
        list_row("Open rows as".into(), false, false, true, p, scale)
            .leading_svg(icons::MAXIMIZE_2)
            .trailing_text(open_mode.label().into())
            .on_click(move || {
                let next = match open_mode {
                    RowOpenMode::Peek => RowOpenMode::FullPage,
                    RowOpenMode::FullPage => RowOpenMode::Peek,
                };
                app.with_mut(|s| s.set_db_row_open_mode(&k_mode, next));
            });
        list_row("Import CSV".into(), true, false, true, p, scale)
            .leading_svg(icons::UPLOAD)
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.db_import_csv_open = true;
                });
            });
        list_row("Export CSV".into(), true, false, false, p, scale)
            .leading_svg(icons::DOWNLOAD)
            .on_click(move || {
                app.with_mut(|s| {
                    s.db_view_settings_open = false;
                    s.export_db_csv_to_disk(&k_exp);
                });
            });
    });
}

#[tessera]
fn view_settings_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("View settings".into())
        .on_dismiss(move || app.with_mut(|s| s.db_view_settings_open = false))
        .children(move || {
            let db_id = db_id.clone();
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(440.0)))
                .item(move || {
                    let db_id = db_id.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            view_settings_body(app, db_id.clone(), p, scale);
                        });
                });
        });
}

#[tessera]
fn property_config_row(
    app: State<AppState>,
    db_id: String,
    pr: PropertyDef,
    all_dbs_summary: Vec<(String, String)>,
    show_divider: bool,
    p: Palette,
    scale: f32,
) {
    let pt = pr.prop_type;
    let pid = pr.id.clone();
    let pname = pr.name.clone();
    let hidden = pr.hidden;
    let k_up = db_id.clone();
    let k_dn = db_id.clone();
    let k_vis = db_id.clone();
    let k_del = db_id.clone();
    let pid_up = pid.clone();
    let pid_dn = pid.clone();
    let pid_vis = pid.clone();
    let pid_del = pid.clone();

    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(Dp(46.0))
                .padding_symmetric(SPACE_12, Dp(0.0)),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let k_up = k_up.clone();
            let k_dn = k_dn.clone();
            let k_vis = k_vis.clone();
            let k_del = k_del.clone();
            let pid_up = pid_up.clone();
            let pid_dn = pid_dn.clone();
            let pid_vis = pid_vis.clone();
            let pid_del = pid_del.clone();
            icon_vec(prop_icon(pt), Dp(16.0), p.text_muted);
            spacer().modifier(Modifier::new().width(SPACE_8));
            txt(pname.clone(), FS_SECTION, 500, p.text, scale)
                .family("Inter")
                .single_line(true);
            spacer().modifier(Modifier::new().width(SPACE_6));
            txt(pt.label().into(), FS_CAPTION, 400, p.text_muted, scale)
                .family("Inter")
                .single_line(true);
            spacer().modifier(Modifier::new().weight(1.0));
            ghost_icon(icons::ARROW_UP, p.text_muted, "Up".into()).on_click(move || {
                app.with_mut(|s| s.move_db_property(&k_up, &pid_up, -1));
            });
            ghost_icon(icons::ARROW_DOWN, p.text_muted, "Down".into()).on_click(move || {
                app.with_mut(|s| s.move_db_property(&k_dn, &pid_dn, 1));
            });
            ghost_icon(
                if hidden { icons::EYE_OFF } else { icons::EYE },
                if hidden { p.text_muted } else { p.text },
                "Visibility".into(),
            )
            .on_click(move || {
                app.with_mut(|s| s.toggle_db_property_hidden(&k_vis, &pid_vis));
            });
            ghost_icon(icons::TRASH_2, p.danger, "Delete".into()).on_click(move || {
                app.with_mut(|s| s.delete_db_property(&k_del, &pid_del));
            });
        });

    if pt == PropertyType::Formula {
        let fx_cur = pr.formula.clone().unwrap_or_default();
        let k_fx = db_id.clone();
        let p_fx = pid.clone();
        column()
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(SPACE_12, Dp(4.0)),
            )
            .children(move || {
                let k_fx = k_fx.clone();
                let p_fx = p_fx.clone();
                bare_input(
                    fx_cur.clone(),
                    "Formula e.g. Rating * 20".into(),
                    false,
                    FS_CAPTION,
                    400,
                    p,
                    scale,
                )
                .family("JetBrains Mono")
                .sync_key(format!("fx-{p_fx}"))
                .single_line(true)
                .on_change(move |v: String| {
                    app.with_mut(|s| s.set_db_property_formula(&k_fx, &p_fx, &v));
                    v
                });
            });
    }

    if matches!(
        pt,
        PropertyType::Status | PropertyType::Select | PropertyType::MultiSelect
    ) {
        let draft_opt = app.with(|s| s.db_new_prop_option.clone());
        let k_opt = db_id.clone();
        let p_opt = pid.clone();
        row()
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(SPACE_12, Dp(4.0)),
            )
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                let draft_opt = draft_opt.clone();
                let k_opt = k_opt.clone();
                let p_opt = p_opt.clone();
                let p_key = p_opt.clone();
                column()
                    .modifier(Modifier::new().weight(1.0))
                    .children(move || {
                        bare_input(
                            draft_opt.clone(),
                            "Add option…".into(),
                            false,
                            FS_CAPTION,
                            400,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .sync_key(format!("opt-{p_key}"))
                        .single_line(true)
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.db_new_prop_option = v.clone());
                            v
                        });
                    });
                text_action("Add".into(), p.accent, scale).on_click(move || {
                    app.with_mut(|s| {
                        let lbl = s.db_new_prop_option.clone();
                        s.add_db_select_option(&k_opt, &p_opt, &lbl);
                        s.db_new_prop_option.clear();
                    });
                });
            });
    }

    if pt == PropertyType::Relation && all_dbs_summary.len() > 1 {
        let cur_target = pr.relation_db_id.clone().unwrap_or_default();
        let k_rel = db_id.clone();
        let p_rel = pid.clone();
        lazy_row()
            .scrollbar_behavior(ScrollBarBehavior::Hidden)
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(SPACE_12, Dp(4.0)),
            )
            .item_spacing(SPACE_6)
            .items(all_dbs_summary.len(), move |di| {
                let (tid, tname) = all_dbs_summary[di].clone();
                let k_r2 = k_rel.clone();
                let p_r2 = p_rel.clone();
                chip(tname, tid == cur_target, p, scale).on_click(move || {
                    app.with_mut(|s| s.set_db_property_relation(&k_r2, &p_r2, &tid));
                });
            });
    }

    if matches!(
        pt,
        PropertyType::Number | PropertyType::Formula | PropertyType::Checkbox
    ) {
        let k_tot = db_id.clone();
        let p_tot = pid.clone();
        let cur_op =
            app.with(|s| find_db(s, &k_tot).and_then(|d| d.column_totals.get(&p_tot).copied()));
        row()
            .modifier(
                Modifier::new()
                    .fill_max_width()
                    .padding_symmetric(SPACE_12, Dp(4.0)),
            )
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                let k_tot = k_tot.clone();
                let p_tot = p_tot.clone();
                txt("Total:".into(), FS_CAPTION, 500, p.text_muted, scale)
                    .family("Inter")
                    .single_line(true);
                spacer().modifier(Modifier::new().width(SPACE_6));
                for op in [
                    RollupOp::CountAll,
                    RollupOp::Sum,
                    RollupOp::Average,
                    RollupOp::PercentChecked,
                ] {
                    let k_t2 = k_tot.clone();
                    let p_t2 = p_tot.clone();
                    chip(op.label().into(), cur_op == Some(op), p, scale).on_click(move || {
                        let next = if cur_op == Some(op) { None } else { Some(op) };
                        app.with_mut(|s| s.set_db_column_total(&k_t2, &p_t2, next));
                    });
                    spacer().modifier(Modifier::new().width(Dp(4.0)));
                }
            });
    }

    if show_divider {
        hline(p.divider);
    }
}

#[tessera]
fn properties_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (props, all_dbs_summary, new_name, new_type) = app.with(|s| {
        let ps = find_db(s, &db_id).map(|d| d.properties).unwrap_or_default();
        let dbs: Vec<(String, String)> = s
            .databases
            .iter()
            .map(|d| (d.id.clone(), d.name.clone()))
            .collect();
        (ps, dbs, s.db_new_prop_name.clone(), s.db_new_prop_type)
    });
    let len = props.len();
    let k_list = db_id.clone();
    let k_add = db_id.clone();

    grouped_list(p).children(move || {
        for (idx, pr) in props.iter().cloned().enumerate() {
            property_config_row(
                app,
                k_list.clone(),
                pr,
                all_dbs_summary.clone(),
                idx + 1 < len,
                p,
                scale,
            );
        }
    });
    spacer().modifier(Modifier::new().height(SPACE_16));
    txt(
        "Add property (all 19 types)".into(),
        FS_CAPTION,
        600,
        p.text_muted,
        scale,
    )
    .family("Inter")
    .single_line(true);
    spacer().modifier(Modifier::new().height(SPACE_6));
    bare_input(
        new_name,
        "Property name…".into(),
        false,
        FS_SECTION,
        400,
        p,
        scale,
    )
    .family("Inter")
    .sync_key("db-new-prop-name".into())
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.db_new_prop_name = v.clone());
        v
    });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_8));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for &pt in PropertyType::ALL {
                chip(pt.label().into(), pt == new_type, p, scale).on_click(move || {
                    app.with_mut(|s| s.db_new_prop_type = pt);
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_12));
    primary_button("Add property".into(), true, p, scale).on_click(move || {
        app.with_mut(|s| s.add_db_property(&k_add));
    });
}

#[tessera]
fn properties_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Properties".into())
        .on_dismiss(move || app.with_mut(|s| s.db_props_sheet_open = false))
        .children(move || {
            let db_id = db_id.clone();
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(460.0)))
                .item(move || {
                    let db_id = db_id.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            properties_body(app, db_id.clone(), p, scale);
                        });
                });
        });
}

#[tessera]
fn filters_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (filters, props, sel_prop, sel_op, val_draft) = app.with(|s| {
        let db = find_db(s, &db_id);
        let mut ps = vec![("title".to_string(), "Title".to_string())];
        if let Some(d) = &db {
            for pr in &d.properties {
                ps.push((pr.id.clone(), pr.name.clone()));
            }
        }
        let sp = if s.db_new_filter_prop.is_empty() {
            "title".into()
        } else {
            s.db_new_filter_prop.clone()
        };
        (
            db.map(|d| d.filters).unwrap_or_default(),
            ps,
            sp,
            s.db_new_filter_op,
            s.db_new_filter_val.clone(),
        )
    });
    let k_rm = db_id.clone();
    let k_add = db_id.clone();

    if !filters.is_empty() {
        grouped_list(p).children(move || {
            let len = filters.len();
            for (idx, f) in filters.iter().cloned().enumerate() {
                let k_r = k_rm.clone();
                let lbl = format!("{} {} '{}'", f.property_id, f.op.label(), f.value);
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(Dp(44.0))
                            .padding_symmetric(SPACE_12, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let k_r = k_r.clone();
                        txt(lbl.clone(), FS_SECTION, 500, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        ghost_icon(icons::X, p.text_muted, "Remove".into()).on_click(move || {
                            app.with_mut(|s| s.remove_db_filter(&k_r, idx));
                        });
                    });
                if idx + 1 < len {
                    hline(p.divider);
                }
            }
        });
        spacer().modifier(Modifier::new().height(SPACE_12));
    }
    txt("Property".into(), FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    spacer().modifier(Modifier::new().height(Dp(4.0)));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for (pid, pname) in props.iter().cloned() {
                let active = pid == sel_prop;
                chip(pname, active, p, scale).on_click(move || {
                    app.with_mut(|s| s.db_new_filter_prop = pid.clone());
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_8));
    txt("Condition".into(), FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    spacer().modifier(Modifier::new().height(Dp(4.0)));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for &op in FilterOp::ALL {
                chip(op.label().into(), op == sel_op, p, scale).on_click(move || {
                    app.with_mut(|s| s.db_new_filter_op = op);
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_8));
    bare_input(val_draft, "Value…".into(), false, FS_SECTION, 400, p, scale)
        .family("Inter")
        .sync_key("db-filter-val".into())
        .single_line(true)
        .on_change(move |v: String| {
            app.with_mut(|s| s.db_new_filter_val = v.clone());
            v
        });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_12));
    primary_button("Add filter".into(), true, p, scale).on_click(move || {
        app.with_mut(|s| s.add_db_filter(&k_add));
    });
}

#[tessera]
fn filters_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Filters".into())
        .on_dismiss(move || app.with_mut(|s| s.db_filter_sheet_open = false))
        .children(move || {
            let db_id = db_id.clone();
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(420.0)))
                .item(move || {
                    let db_id = db_id.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            filters_body(app, db_id.clone(), p, scale);
                        });
                });
        });
}

#[tessera]
fn sort_group_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (sorts, group_by, props) = app.with(|s| {
        let db = find_db(s, &db_id);
        let mut ps = vec![("title".to_string(), "Title".to_string())];
        if let Some(d) = &db {
            for pr in &d.properties {
                ps.push((pr.id.clone(), pr.name.clone()));
            }
        }
        (
            db.as_ref().map(|d| d.sorts.clone()).unwrap_or_default(),
            db.as_ref().and_then(|d| d.group_by.clone()),
            ps,
        )
    });
    let props_g = props.clone();
    let k_s = db_id.clone();
    let k_g = db_id.clone();
    let k_add = db_id.clone();

    if !sorts.is_empty() {
        grouped_list(p).children(move || {
            let len = sorts.len();
            for (idx, sr) in sorts.iter().cloned().enumerate() {
                let k_tog = k_s.clone();
                let k_rm = k_s.clone();
                let dir = if sr.ascending { "Asc" } else { "Desc" };
                let lbl = format!("{} ({dir})", sr.property_id);
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(Dp(44.0))
                            .padding_symmetric(SPACE_12, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let k_tog = k_tog.clone();
                        let k_rm = k_rm.clone();
                        txt(lbl.clone(), FS_SECTION, 500, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        text_action("Flip".into(), p.accent, scale).on_click(move || {
                            app.with_mut(|s| s.toggle_db_sort_dir(&k_tog, idx));
                        });
                        ghost_icon(icons::X, p.text_muted, "Remove".into()).on_click(move || {
                            app.with_mut(|s| s.remove_db_sort(&k_rm, idx));
                        });
                    });
                if idx + 1 < len {
                    hline(p.divider);
                }
            }
        });
        spacer().modifier(Modifier::new().height(SPACE_12));
    }
    txt("Add sort by".into(), FS_CAPTION, 600, p.text_muted, scale)
        .family("Inter")
        .single_line(true);
    spacer().modifier(Modifier::new().height(Dp(4.0)));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for (pid, pname) in props.iter().cloned() {
                let k_a = k_add.clone();
                chip(pname, false, p, scale).on_click(move || {
                    app.with_mut(|s| s.add_db_sort(&k_a, &pid, true));
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_16));
    txt(
        "Group by (Board / Chart / Dashboard)".into(),
        FS_CAPTION,
        600,
        p.text_muted,
        scale,
    )
    .family("Inter")
    .single_line(true);
    spacer().modifier(Modifier::new().height(Dp(4.0)));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            let k_none = k_g.clone();
            chip("None".into(), group_by.is_none(), p, scale).on_click(move || {
                app.with_mut(|s| s.set_db_group_by(&k_none, None));
            });
            for (pid, pname) in props_g.iter().cloned() {
                if pid == "title" {
                    continue;
                }
                let k_gp = k_g.clone();
                let active = group_by.as_deref() == Some(pid.as_str());
                chip(pname, active, p, scale).on_click(move || {
                    app.with_mut(|s| s.set_db_group_by(&k_gp, Some(pid.clone())));
                });
            }
        });
}

#[tessera]
fn sort_group_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Sort & group".into())
        .on_dismiss(move || app.with_mut(|s| s.db_sort_sheet_open = false))
        .children(move || {
            let db_id = db_id.clone();
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(400.0)))
                .item(move || {
                    let db_id = db_id.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            sort_group_body(app, db_id.clone(), p, scale);
                        });
                });
        });
}

#[tessera]
fn color_rules_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (rules, props, prop_d, eq_d, col_d) = app.with(|s| {
        let db = find_db(s, &db_id);
        let ps: Vec<(String, String)> = db
            .as_ref()
            .map(|d| {
                d.properties
                    .iter()
                    .map(|x| (x.id.clone(), x.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let pd = if s.db_color_prop.is_empty() {
            ps.first().map(|x| x.0.clone()).unwrap_or_default()
        } else {
            s.db_color_prop.clone()
        };
        (
            db.map(|d| d.color_rules).unwrap_or_default(),
            ps,
            pd,
            s.db_color_eq.clone(),
            s.db_color_name.clone(),
        )
    });
    let k_rm = db_id.clone();
    let k_add = db_id.clone();

    if !rules.is_empty() {
        grouped_list(p).children(move || {
            let len = rules.len();
            for (idx, r) in rules.iter().cloned().enumerate() {
                let k_r = k_rm.clone();
                let lbl = format!("{} = '{}' → {}", r.property_id, r.equals, r.color);
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(Dp(44.0))
                            .padding_symmetric(SPACE_12, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let k_r = k_r.clone();
                        txt(lbl.clone(), FS_CAPTION, 500, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        ghost_icon(icons::X, p.text_muted, "Remove".into()).on_click(move || {
                            app.with_mut(|s| s.remove_db_color_rule(&k_r, idx));
                        });
                    });
                if idx + 1 < len {
                    hline(p.divider);
                }
            }
        });
        spacer().modifier(Modifier::new().height(SPACE_12));
    }
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for (pid, pname) in props.iter().cloned() {
                chip(pname, pid == prop_d, p, scale).on_click(move || {
                    app.with_mut(|s| s.db_color_prop = pid.clone());
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_8));
    bare_input(
        eq_d,
        "Matches value (e.g. Visited)…".into(),
        false,
        FS_SECTION,
        400,
        p,
        scale,
    )
    .family("Inter")
    .sync_key("db-col-eq".into())
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.db_color_eq = v.clone());
        v
    });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_8));
    flow_row()
        .item_spacing(SPACE_6)
        .line_spacing(SPACE_6)
        .children(move || {
            for c in ["green", "blue", "yellow", "red", "purple"] {
                chip(c.into(), col_d == c, p, scale).on_click(move || {
                    app.with_mut(|s| s.db_color_name = c.into());
                });
            }
        });
    spacer().modifier(Modifier::new().height(SPACE_12));
    primary_button("Add color rule".into(), true, p, scale).on_click(move || {
        app.with_mut(|s| s.add_db_color_rule(&k_add));
    });
    spacer().modifier(Modifier::new().height(SPACE_12));
}

#[tessera]
fn color_rules_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Color rules".into())
        .on_dismiss(move || app.with_mut(|s| s.db_color_rules_open = false))
        .children(move || {
            let db_id = db_id.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    color_rules_body(app, db_id.clone(), p, scale);
                });
        });
}

#[tessera]
fn automations_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let (rules, trig, set_p, set_v) = app.with(|s| {
        (
            find_db(s, &db_id)
                .map(|d| d.automations)
                .unwrap_or_default(),
            s.db_auto_trigger.clone(),
            s.db_auto_prop.clone(),
            s.db_auto_val.clone(),
        )
    });
    let k_t = db_id.clone();
    let k_add = db_id.clone();

    if !rules.is_empty() {
        grouped_list(p).children(move || {
            let len = rules.len();
            for (idx, a) in rules.iter().cloned().enumerate() {
                let k_tog = k_t.clone();
                let k_rm = k_t.clone();
                let lbl = format!(
                    "When status='{}' → {}='{}'",
                    a.trigger_status, a.set_property, a.set_value
                );
                row()
                    .modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(Dp(48.0))
                            .padding_symmetric(SPACE_12, Dp(0.0)),
                    )
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .children(move || {
                        let k_tog = k_tog.clone();
                        let k_rm = k_rm.clone();
                        txt(lbl.clone(), FS_CAPTION, 500, p.text, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().weight(1.0));
                        toggle_switch(a.enabled, p).on_toggle(move |v: bool| {
                            app.with_mut(|s| s.set_db_automation_enabled(&k_tog, idx, v));
                        });
                        ghost_icon(icons::X, p.text_muted, "Delete".into()).on_click(move || {
                            app.with_mut(|s| s.remove_db_automation(&k_rm, idx));
                        });
                    });
                if idx + 1 < len {
                    hline(p.divider);
                }
            }
        });
        spacer().modifier(Modifier::new().height(SPACE_12));
    }
    bare_input(
        trig,
        "Trigger status (e.g. Done)…".into(),
        false,
        FS_SECTION,
        400,
        p,
        scale,
    )
    .family("Inter")
    .sync_key("db-auto-trig".into())
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.db_auto_trigger = v.clone());
        v
    });
    hline(p.divider);
    bare_input(
        set_p,
        "Set property id (e.g. badge)…".into(),
        false,
        FS_SECTION,
        400,
        p,
        scale,
    )
    .family("Inter")
    .sync_key("db-auto-prop".into())
    .single_line(true)
    .on_change(move |v: String| {
        app.with_mut(|s| s.db_auto_prop = v.clone());
        v
    });
    hline(p.divider);
    bare_input(set_v, "Set value…".into(), false, FS_SECTION, 400, p, scale)
        .family("Inter")
        .sync_key("db-auto-val".into())
        .single_line(true)
        .on_change(move |v: String| {
            app.with_mut(|s| s.db_auto_val = v.clone());
            v
        });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_12));
    primary_button("Add rule".into(), true, p, scale).on_click(move || {
        app.with_mut(|s| s.add_db_automation(&k_add));
    });
    spacer().modifier(Modifier::new().height(SPACE_12));
}

#[tessera]
fn automations_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    bottom_sheet(p, scale)
        .title("Automations".into())
        .on_dismiss(move || app.with_mut(|s| s.db_automations_open = false))
        .children(move || {
            let db_id = db_id.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    automations_body(app, db_id.clone(), p, scale);
                });
        });
}

#[tessera]
fn import_csv_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let draft = app.with(|s| s.db_csv_draft.clone());
    bottom_sheet(p, scale)
        .title("Import CSV".into())
        .on_dismiss(move || app.with_mut(|s| s.db_import_csv_open = false))
        .children(move || {
            let draft = draft.clone();
            let k_imp = db_id.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let draft = draft.clone();
                    let k_imp = k_imp.clone();
                    txt(
                        "Paste CSV with header row (e.g. Title,Status,Rating)".into(),
                        FS_CAPTION,
                        400,
                        p.text_muted,
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    surface()
                        .modifier(Modifier::new().fill_max_width().height(Dp(140.0)))
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .child(move || {
                            bare_input(
                                draft.clone(),
                                "Title,Status\nEntry,Planned".into(),
                                false,
                                FS_CAPTION,
                                400,
                                p,
                                scale,
                            )
                            .family("JetBrains Mono")
                            .sync_key("db-csv-draft".into())
                            .on_change(move |v: String| {
                                app.with_mut(|s| s.db_csv_draft = v.clone());
                                v
                            });
                        });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    primary_button("Import rows".into(), true, p, scale).on_click(move || {
                        app.with_mut(|s| s.import_db_csv_draft(&k_imp));
                    });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                });
        });
}

#[allow(clippy::too_many_arguments)]
#[tessera]
fn row_prop_field(
    app: State<AppState>,
    db_id: String,
    row_id: String,
    pr: PropertyDef,
    stored_val: PropValue,
    resolved_display: String,
    relation_candidates: Vec<(String, String)>,
    p: Palette,
    scale: f32,
) {
    let pt = pr.prop_type;
    let pid = pr.id.clone();
    let pname = pr.name.clone();
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(Dp(0.0), SPACE_6),
        )
        .children(move || {
            let pname = pname.clone();
            let pid = pid.clone();
            let k_v = db_id.clone();
            let r_v = row_id.clone();
            let stored_val = stored_val.clone();
            let resolved_display = resolved_display.clone();
            let relation_candidates = relation_candidates.clone();
            let pr = pr.clone();
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    icon_vec(prop_icon(pt), Dp(14.0), p.text_muted);
                    spacer().modifier(Modifier::new().width(SPACE_6));
                    txt(pname.clone(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                });
            spacer().modifier(Modifier::new().height(Dp(4.0)));
            match pt {
                PropertyType::Checkbox => {
                    let checked = matches!(stored_val, PropValue::Bool(true));
                    toggle_switch(checked, p).on_toggle(move |v: bool| {
                        app.with_mut(|s| {
                            s.set_db_row_value(&k_v, &r_v, &pid, PropValue::Bool(v));
                        });
                    });
                }
                PropertyType::Status | PropertyType::Select => {
                    let opts = pr.options.clone();
                    let cur_s = stored_val.as_display();
                    if opts.is_empty() {
                        bare_input(cur_s, "Value…".into(), false, FS_SECTION, 400, p, scale)
                            .family("Inter")
                            .sync_key(format!("rv-{r_v}-{pid}"))
                            .single_line(true)
                            .on_change(move |v: String| {
                                app.with_mut(|s| {
                                    s.set_db_row_value(
                                        &k_v,
                                        &r_v,
                                        &pid,
                                        PropValue::Text(v.clone()),
                                    );
                                });
                                v
                            });
                    } else {
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                for opt in opts.iter().cloned() {
                                    let k_c = k_v.clone();
                                    let r_c = r_v.clone();
                                    let p_c = pid.clone();
                                    let active = cur_s.eq_ignore_ascii_case(&opt.label);
                                    let lbl = opt.label.clone();
                                    chip(opt.label, active, p, scale).on_click(move || {
                                        app.with_mut(|s| {
                                            s.set_db_row_value(
                                                &k_c,
                                                &r_c,
                                                &p_c,
                                                PropValue::Text(lbl.clone()),
                                            );
                                        });
                                    });
                                }
                            });
                    }
                }
                PropertyType::MultiSelect => {
                    let selected: Vec<String> = match stored_val {
                        PropValue::List(l) => l,
                        PropValue::Text(t) if !t.is_empty() => {
                            t.split(',').map(|s| s.trim().to_string()).collect()
                        }
                        _ => Vec::new(),
                    };
                    let opts = pr.options.clone();
                    if !opts.is_empty() {
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                for opt in opts.iter().cloned() {
                                    let k_c = k_v.clone();
                                    let r_c = r_v.clone();
                                    let p_c = pid.clone();
                                    let sel_c = selected.clone();
                                    let active =
                                        selected.iter().any(|x| x.eq_ignore_ascii_case(&opt.label));
                                    let lbl = opt.label.clone();
                                    chip(opt.label, active, p, scale).on_click(move || {
                                        let mut next_list = sel_c.clone();
                                        if let Some(pos) = next_list
                                            .iter()
                                            .position(|x| x.eq_ignore_ascii_case(&lbl))
                                        {
                                            next_list.remove(pos);
                                        } else {
                                            next_list.push(lbl.clone());
                                        }
                                        app.with_mut(|s| {
                                            s.set_db_row_value(
                                                &k_c,
                                                &r_c,
                                                &p_c,
                                                PropValue::List(next_list),
                                            );
                                        });
                                    });
                                }
                            });
                    } else {
                        bare_input(
                            selected.join(", "),
                            "tag1, tag2".into(),
                            false,
                            FS_SECTION,
                            400,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .sync_key(format!("rv-{r_v}-{pid}"))
                        .single_line(true)
                        .on_change(move |v: String| {
                            let items: Vec<String> = v
                                .split(',')
                                .map(|x| x.trim().to_string())
                                .filter(|x| !x.is_empty())
                                .collect();
                            app.with_mut(|s| {
                                s.set_db_row_value(&k_v, &r_v, &pid, PropValue::List(items));
                            });
                            v
                        });
                    }
                }
                PropertyType::Relation => {
                    let linked: Vec<String> = match stored_val {
                        PropValue::List(l) => l,
                        PropValue::Text(t) if !t.is_empty() => vec![t],
                        _ => Vec::new(),
                    };
                    if relation_candidates.is_empty() {
                        txt(
                            "Configure target database in Properties".into(),
                            FS_CAPTION,
                            400,
                            p.text_muted,
                            scale,
                        )
                        .family("Inter")
                        .single_line(true);
                    } else {
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                for (tr_id, tr_t) in relation_candidates.iter().cloned() {
                                    let k_c = k_v.clone();
                                    let r_c = r_v.clone();
                                    let p_c = pid.clone();
                                    let active = linked.contains(&tr_id);
                                    chip(tr_t, active, p, scale).on_click(move || {
                                        app.with_mut(|s| {
                                            s.toggle_db_relation(&k_c, &r_c, &p_c, &tr_id);
                                        });
                                    });
                                }
                            });
                    }
                }
                PropertyType::Button => {
                    let lbl = pr.button_label.clone().unwrap_or_else(|| "Run".into());
                    compact_pill_button(lbl, true, p, scale).on_click(move || {
                        app.with_mut(|s| s.run_db_button(&k_v, &r_v, &pid));
                    });
                }
                PropertyType::CreatedTime
                | PropertyType::LastEditedTime
                | PropertyType::Formula
                | PropertyType::Rollup => {
                    let is_err = resolved_display.starts_with("#ERR:");
                    txt(
                        if resolved_display.is_empty() {
                            "—".into()
                        } else {
                            resolved_display
                        },
                        FS_SECTION,
                        500,
                        if is_err { p.danger } else { p.text },
                        scale,
                    )
                    .family("JetBrains Mono")
                    .single_line(true);
                }
                PropertyType::Number => {
                    let raw = stored_val.as_display();
                    bare_input(raw, "0".into(), false, FS_SECTION, 400, p, scale)
                        .family("Inter")
                        .sync_key(format!("rv-{r_v}-{pid}"))
                        .single_line(true)
                        .on_change(move |v: String| {
                            app.with_mut(|s| {
                                let val = if v.trim().is_empty() {
                                    PropValue::Null
                                } else if let Ok(n) = v.trim().parse::<f64>() {
                                    PropValue::Number(n)
                                } else {
                                    PropValue::Text(v.clone())
                                };
                                s.set_db_row_value(&k_v, &r_v, &pid, val);
                            });
                            v
                        });
                }
                _ => {
                    let raw = stored_val.as_display();
                    bare_input(raw, "Empty".into(), false, FS_SECTION, 400, p, scale)
                        .family("Inter")
                        .sync_key(format!("rv-{r_v}-{pid}"))
                        .single_line(true)
                        .on_change(move |v: String| {
                            app.with_mut(|s| {
                                s.set_db_row_value(&k_v, &r_v, &pid, PropValue::Text(v.clone()));
                            });
                            v
                        });
                }
            }
            hline(p.divider);
        });
}

#[tessera]
fn row_detail_body(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let data = app.with(|s| {
        let rid = s.selected_db_row.clone()?;
        let db = find_db(s, &db_id)?;
        let r = db.rows.iter().find(|x| x.id == rid)?.clone();
        let profile = s.prefs.profile.display_name.clone();
        let fields: Vec<RowFieldEntry> = db
            .properties
            .iter()
            .cloned()
            .map(|pr| {
                let stored = r.values.get(&pr.id).cloned().unwrap_or(PropValue::Null);
                let res = resolve_property_display(&db, &r, &pr, &s.databases, &profile);
                let cands = if pr.prop_type == PropertyType::Relation {
                    let tid = pr.relation_db_id.as_deref().unwrap_or("");
                    s.databases
                        .iter()
                        .find(|d| d.id == tid)
                        .map(|td| {
                            td.rows
                                .iter()
                                .take(16)
                                .map(|tr| (tr.id.clone(), tr.title.clone()))
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                (pr, stored, res, cands)
            })
            .collect();
        let sub_items: Vec<(String, String)> = db
            .rows
            .iter()
            .filter(|x| x.parent_row_id.as_deref() == Some(rid.as_str()))
            .map(|x| {
                let t = if x.title.trim().is_empty() {
                    "Untitled".into()
                } else {
                    x.title.clone()
                };
                (x.id.clone(), t)
            })
            .collect();
        let confirm_del = s.db_row_confirm_delete.as_deref() == Some(rid.as_str());
        Some((db.id.clone(), rid, r.title, fields, sub_items, confirm_del))
    });
    let Some((real_db_id, rid, rtitle, fields, sub_items, confirm_del)) = data else {
        return;
    };
    let k_t = real_db_id.clone();
    let r_t = rid.clone();
    let k_sub = real_db_id.clone();
    let r_sub = rid.clone();
    let k_dup = real_db_id.clone();
    let r_dup = rid.clone();
    let k_del = real_db_id.clone();
    let r_del = rid.clone();
    let sub_len = sub_items.len();

    bare_input(rtitle, "Row title…".into(), false, FS_H2, 700, p, scale)
        .family("Inter")
        .sync_key(format!("row-title-{r_t}"))
        .single_line(true)
        .on_change(move |v: String| {
            app.with_mut(|s| s.set_db_row_title(&k_t, &r_t, &v));
            v
        });
    hline(p.divider);
    spacer().modifier(Modifier::new().height(SPACE_8));

    for (pr, stored, res, cands) in fields {
        row_prop_field(
            app,
            real_db_id.clone(),
            rid.clone(),
            pr,
            stored,
            res,
            cands,
            p,
            scale,
        );
    }

    spacer().modifier(Modifier::new().height(SPACE_12));
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let k_sub = k_sub.clone();
            let r_sub = r_sub.clone();
            txt(
                format!("Sub-items ({sub_len})"),
                FS_CAPTION,
                600,
                p.text_muted,
                scale,
            )
            .family("Inter")
            .single_line(true);
            spacer().modifier(Modifier::new().weight(1.0));
            text_action("+ Add sub-item".into(), p.accent, scale).on_click(move || {
                app.with_mut(|s| s.add_db_sub_row(&k_sub, &r_sub, "Sub-item"));
            });
        });
    for (sid, stitle) in sub_items {
        list_row(stitle, true, false, false, p, scale)
            .leading_svg(icons::FILE_TEXT)
            .on_click(move || app.with_mut(|s| s.selected_db_row = Some(sid.clone())));
    }

    spacer().modifier(Modifier::new().height(SPACE_16));
    secondary_button("Duplicate row".into(), p, scale).on_click(move || {
        app.with_mut(|s| s.duplicate_db_row(&k_dup, &r_dup));
    });
    spacer().modifier(Modifier::new().height(SPACE_8));
    if confirm_del {
        destructive_button("Confirm delete row".into(), p, scale).on_click(move || {
            app.with_mut(|s| s.delete_db_row(&k_del, &r_del));
        });
    } else {
        destructive_button("Delete row".into(), p, scale).on_click(move || {
            app.with_mut(|s| s.db_row_confirm_delete = Some(r_del.clone()));
        });
    }
    spacer().modifier(Modifier::new().height(SPACE_12));
}

#[tessera]
fn row_detail_sheet(app: State<AppState>, db_id: String, p: Palette, scale: f32) {
    let title_disp = app.with(|s| {
        let rid = s.selected_db_row.as_ref()?;
        let db = find_db(s, &db_id)?;
        let r = db.rows.iter().find(|x| &x.id == rid)?;
        Some(if r.title.trim().is_empty() {
            "Row".into()
        } else {
            r.title.clone()
        })
    });
    let Some(t) = title_disp else {
        return;
    };
    bottom_sheet(p, scale)
        .title(t)
        .on_dismiss(move || {
            app.with_mut(|s| {
                s.selected_db_row = None;
                s.db_row_confirm_delete = None;
            });
        })
        .children(move || {
            let db_id = db_id.clone();
            lazy_column()
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().height(Dp(480.0)))
                .item(move || {
                    let db_id = db_id.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width())
                        .children(move || {
                            row_detail_body(app, db_id.clone(), p, scale);
                        });
                });
        });
}
