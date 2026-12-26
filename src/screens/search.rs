//! S09 Search (full screen, floating bottom bar) and S10 Search filters sheet.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{Route, search::search_pages};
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

fn collect_hits(s: &AppState) -> Vec<(String, String, Option<String>)> {
    let mut results: Vec<(String, String, Option<String>, i64, i64)> =
        if s.search_query.trim().is_empty() {
            s.pages
                .iter()
                .filter(|pg| pg.is_live())
                .map(|pg| {
                    (
                        pg.id.clone(),
                        pg.display_title().to_string(),
                        pg.icon.clone(),
                        pg.updated_at,
                        pg.created_at,
                    )
                })
                .collect()
        } else {
            let q = s.search_query.to_lowercase();
            search_pages(&s.pages, &s.docs, &s.search_query)
                .into_iter()
                .filter_map(|h| {
                    let pg = s.pages.iter().find(|p| p.id == h.page_id)?;
                    if s.search_title_only && !pg.display_title().to_lowercase().contains(&q) {
                        return None;
                    }
                    Some((
                        pg.id.clone(),
                        pg.display_title().to_string(),
                        pg.icon.clone(),
                        pg.updated_at,
                        pg.created_at,
                    ))
                })
                .collect()
        };
    match s.search_sort {
        1 => results.sort_by_key(|x| std::cmp::Reverse(x.3)),
        2 => results.sort_by_key(|x| x.3),
        3 => results.sort_by_key(|x| std::cmp::Reverse(x.4)),
        4 => results.sort_by_key(|x| x.4),
        _ => {}
    }
    results
        .into_iter()
        .map(|(a, b, c, _, _)| (a, b, c))
        .collect()
}

#[tessera]
pub fn search_screen(app: State<AppState>, p: Palette, scale: f32) {
    let hit_count = app.with(|s| collect_hits(s).len());
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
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
                })
                .item(move || {
                    section_header("Today".into(), p, scale);
                })
                .items(hit_count, move |i| {
                    if let Some((id, title, em)) = app.with(|s| collect_hits(s).get(i).cloned()) {
                        list_row(title, false, false, true, p, scale)
                            .subtitle("in Private".into())
                            .leading_svg_optional(if em.is_none() {
                                Some(icons::FILE_TEXT)
                            } else {
                                None
                            })
                            .leading_emoji_optional(em)
                            .on_click(move || {
                                app.with_mut(|s| s.navigate(Route::Page(id.clone())))
                            });
                    }
                })
                .item(move || {
                    spacer().modifier(Modifier::new().height(Dp(96.0)));
                });

            column()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .align(Alignment::BottomCenter),
                )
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
