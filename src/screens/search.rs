//! S09 Search (privacy-safe workspace index, snippets, filters, database rows) and S10 Filters.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{Route, search::search_workspace};
use tessera_components::md3::scrollable::ScrollBarBehavior;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment},
    boxed::boxed,
    column::column,
    md3::lazy_list::lazy_column,
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State, tessera};

#[derive(Clone)]
struct HitRow {
    id: String,
    title: String,
    subtitle: String,
    emoji: Option<String>,
    is_db: bool,
    locked: bool,
    updated_at: i64,
    created_at: i64,
}

fn collect_hits(s: &AppState) -> Vec<HitRow> {
    let mut results: Vec<HitRow> = if s.search_query.trim().is_empty() {
        s.pages
            .iter()
            .filter(|pg| pg.is_live())
            .map(|pg| HitRow {
                id: pg.id.clone(),
                title: pg.display_title().to_string(),
                subtitle: if pg.locked || pg.encrypted {
                    "Locked · content hidden from search".into()
                } else {
                    "in Private".into()
                },
                emoji: pg.icon.clone(),
                is_db: false,
                locked: pg.locked || pg.encrypted,
                updated_at: pg.updated_at,
                created_at: pg.created_at,
            })
            .collect()
    } else {
        let q = s.search_query.to_lowercase();
        search_workspace(&s.pages, &s.docs, &s.databases, &s.search_query)
            .into_iter()
            .filter_map(|h| {
                if s.search_title_only && !h.title.to_lowercase().contains(&q) {
                    return None;
                }
                let pg = s.pages.iter().find(|p| p.id == h.page_id);
                let subtitle = if h.locked_redacted {
                    "Locked · body excluded from search".into()
                } else if !h.snippet.is_empty() {
                    h.snippet
                } else {
                    format!("Matched in {}", h.match_source)
                };
                Some(HitRow {
                    id: h.page_id,
                    title: h.title,
                    subtitle,
                    emoji: pg.and_then(|p| p.icon.clone()),
                    is_db: h.is_database,
                    locked: h.locked_redacted,
                    updated_at: pg.map(|p| p.updated_at).unwrap_or(0),
                    created_at: pg.map(|p| p.created_at).unwrap_or(0),
                })
            })
            .collect()
    };
    match s.search_sort {
        1 => results.sort_by_key(|x| std::cmp::Reverse(x.updated_at)),
        2 => results.sort_by_key(|x| x.updated_at),
        3 => results.sort_by_key(|x| std::cmp::Reverse(x.created_at)),
        4 => results.sort_by_key(|x| x.created_at),
        _ => {}
    }
    results
}

#[tessera]
pub fn search_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (hit_count, recent_q) =
        app.with(|s| (collect_hits(s).len(), s.prefs.recent_searches.clone()));
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let recent_q = recent_q.clone();
            let _ = lazy_column()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_size())
                .item_spacing(SPACE_4)
                .item(move || {
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    list_row("Ask about your notes".into(), true, false, true, p, scale)
                        .leading_svg(icons::SPARKLES)
                        .on_click(move || app.with_mut(|s| s.assistant_open = true));
                    if !recent_q.is_empty() && app.with(|s| s.search_query.trim().is_empty()) {
                        let recent_q = recent_q.clone();
                        row()
                            .modifier(
                                Modifier::new()
                                    .fill_max_width()
                                    .padding_symmetric(EDGE, SPACE_4),
                            )
                            .children(move || {
                                for q_item in recent_q.iter().take(4).cloned() {
                                    let q_set = q_item.clone();
                                    compact_pill_button(q_item, false, p, scale).on_click(
                                        move || app.with_mut(|s| s.search_query = q_set.clone()),
                                    );
                                    spacer().modifier(Modifier::new().width(SPACE_6));
                                }
                            });
                    }
                })
                .item(move || {
                    let lbl = if app.with(|s| s.search_query.trim().is_empty()) {
                        "Pages".to_string()
                    } else {
                        format!("Results ({hit_count})")
                    };
                    section_header(lbl, p, scale);
                })
                .items(hit_count, move |i| {
                    if let Some(hit) = app.with(|s| collect_hits(s).get(i).cloned()) {
                        let svg = if hit.is_db {
                            Some(icons::DATABASE)
                        } else if hit.locked {
                            Some(icons::LOCK)
                        } else if hit.emoji.is_none() {
                            Some(icons::FILE_TEXT)
                        } else {
                            None
                        };
                        let id = hit.id.clone();
                        let is_db = hit.is_db;
                        list_row(hit.title, false, false, true, p, scale)
                            .subtitle(hit.subtitle)
                            .leading_svg_optional(svg)
                            .leading_emoji_optional(if hit.is_db || hit.locked {
                                None
                            } else {
                                hit.emoji
                            })
                            .on_click(move || {
                                app.with_mut(|s| {
                                    let q = s.search_query.trim().to_string();
                                    if !q.is_empty() {
                                        s.prefs.recent_searches.retain(|x| x != &q);
                                        s.prefs.recent_searches.insert(0, q);
                                        s.prefs.recent_searches.truncate(8);
                                        s.persist_prefs();
                                    }
                                    if is_db {
                                        s.navigate(Route::Database(id.clone()));
                                    } else {
                                        s.navigate(Route::Page(id.clone()));
                                    }
                                })
                            });
                    }
                })
                .item(move || {
                    if hit_count == 0 {
                        empty_state(
                            icons::SEARCH,
                            "No matches".into(),
                            "Try fewer words, #tag, or -exclude.".into(),
                            p,
                            scale,
                        );
                    }
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });

            column()
                .modifier(Modifier::new().align(Alignment::BottomCenter))
                .children(move || {
                    let query = app.with(|s| s.search_query.clone());
                    search_field_bar(query, p, scale)
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.search_query = v.clone());
                            v
                        })
                        .on_filter(move || app.with_mut(|s| s.search_filters_open = true))
                        .on_close(move || {
                            app.with_mut(|s| {
                                s.go_back();
                            });
                        });
                });

            if app.with(|s| s.search_filters_open) {
                bottom_sheet(p, scale)
                    .title("Search filters".into())
                    .on_dismiss(move || app.with_mut(|s| s.search_filters_open = false))
                    .children(move || {
                        const OPTS: [&str; 5] = [
                            "Best match",
                            "Last edited: newest",
                            "Last edited: oldest",
                            "Created: newest",
                            "Created: oldest",
                        ];
                        txt("Sort by".into(), FS_SECTION, 500, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        grouped_list(p).children(move || {
                            let sort_mode = app.with(|s| s.search_sort);
                            for (i, lbl) in OPTS.iter().enumerate() {
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .height(ROW_HEIGHT)
                                            .padding_symmetric(EDGE, Dp(0.0)),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        txt((*lbl).to_string(), FS_BODY, 400, p.text, scale)
                                            .family("Inter")
                                            .single_line(true);
                                        spacer().modifier(Modifier::new().weight(1.0));
                                        radio_dot(sort_mode == i, p)
                                            .on_click(move || app.with_mut(|s| s.search_sort = i));
                                    });
                                if i + 1 < OPTS.len() {
                                    hline_inset(p.divider, EDGE);
                                }
                            }
                        });
                        spacer().modifier(Modifier::new().height(SPACE_16));
                        grouped_list(p).children(move || {
                            let title_only = app.with(|s| s.search_title_only);
                            row()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .height(ROW_HEIGHT)
                                        .padding_symmetric(EDGE, Dp(0.0)),
                                )
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    txt("Title only".into(), FS_BODY, 400, p.text, scale)
                                        .family("Inter")
                                        .single_line(true);
                                    spacer().modifier(Modifier::new().weight(1.0));
                                    toggle_switch(title_only, p).on_toggle(move |val: bool| {
                                        app.with_mut(|s| s.search_title_only = val)
                                    });
                                });
                        });
                        spacer().modifier(Modifier::new().height(SPACE_16));
                    });
            }
        });
}
