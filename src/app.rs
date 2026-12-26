use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{
        assistant::assistant_sheet,
        databases::database_screen,
        extra_views::{
            import_export_screen, mindmap_screen, quick_capture_screen, tag_view_screen,
            tags_screen, vault_manager_screen,
        },
        home::home_screen,
        page::page_screen,
        settings::settings_screen,
        shell::{floating_bottom_dock, top_pill_bar, workspace_drawer},
        workspace_views::{
            calendar_screen, canvas_screen, files_screen, flashcards_screen, graph_screen,
            inbox_screen, journal_screen, search_screen, tasks_screen, templates_screen,
        },
    },
};
use meteon_core::Route;
use tessera_components::{
    alignment::Alignment,
    boxed::boxed,
    column::column,
    md3::{
        surface::{SurfaceStyle, surface},
        text::text,
        theme::material_theme,
    },
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Modifier, WindowInsets, remember, system_back::system_back_handler, tessera};

#[tessera]
pub fn app() {
    let state = remember(AppState::load_or_init);
    let in_flight = state.with(|s| s.assistant_in_flight);
    if in_flight {
        state.with_mut(|s| s.poll_ai_worker());
    }
    let theme_mode = state.with(|s| s.prefs.theme);
    let palette = Palette::for_mode(theme_mode);
    let can_go_back = state.with(|s| {
        s.drawer_open
            || s.slash_sheet_open
            || s.assistant_open
            || s.home_customize_open
            || s.preview_template_id.is_some()
            || s.selected_db_row.is_some()
            || !s.nav_stack.is_empty()
            || !matches!(s.route, Route::Home)
    });

    system_back_handler(can_go_back).on_back(move |_| {
        state.with_mut(|s| {
            s.go_back();
        });
    });

    material_theme()
        .theme(move || palette.to_material_theme())
        .child(move || {
            let route = state.with(|s| s.route.clone());
            let toast = state.with(|s| s.toast.clone());

            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: palette.bg })
                .child(move || {
                    let route = route.clone();
                    let toast = toast.clone();
                    boxed()
                        .modifier(
                            Modifier::new()
                                .fill_max_size()
                                .window_insets_padding(WindowInsets::SafeDrawing),
                        )
                        .children(move || {
                            let route = route.clone();
                            column().modifier(Modifier::new().fill_max_size()).children(
                                move || {
                                    let route = route.clone();
                                    if !matches!(route, Route::Page(_) | Route::Settings(_)) {
                                        top_pill_bar(state, palette);
                                    }
                                    match route {
                                        Route::Home => {
                                            home_screen(state, palette);
                                        }
                                        Route::Page(id) => {
                                            page_screen(state, id, palette);
                                        }
                                        Route::Database(id) => {
                                            database_screen(state, id, palette);
                                        }
                                        Route::Canvas(_) => {
                                            canvas_screen(state, palette);
                                        }
                                        Route::Tasks => {
                                            tasks_screen(state, palette);
                                        }
                                        Route::Calendar => {
                                            calendar_screen(state, palette);
                                        }
                                        Route::Journal => {
                                            journal_screen(state, palette);
                                        }
                                        Route::Inbox => {
                                            inbox_screen(state, palette);
                                        }
                                        Route::Templates => {
                                            templates_screen(state, palette);
                                        }
                                        Route::Search => {
                                            search_screen(state, palette);
                                        }
                                        Route::Graph(_) => {
                                            graph_screen(state, palette);
                                        }
                                        Route::Flashcards => {
                                            flashcards_screen(state, palette);
                                        }
                                        Route::Tags => {
                                            tags_screen(state, palette);
                                        }
                                        Route::TagView(tag) => {
                                            tag_view_screen(state, tag, palette);
                                        }
                                        Route::MindMap(_) => {
                                            mindmap_screen(state, palette);
                                        }
                                        Route::QuickCapture => {
                                            quick_capture_screen(state, palette);
                                        }
                                        Route::VaultManager => {
                                            vault_manager_screen(state, palette);
                                        }
                                        Route::ImportExport => {
                                            import_export_screen(state, palette);
                                        }
                                        Route::Files => {
                                            files_screen(state, "Files".to_string(), 0, palette);
                                        }
                                        Route::Archive => {
                                            files_screen(state, "Archive".to_string(), 1, palette);
                                        }
                                        Route::Trash => {
                                            files_screen(state, "Trash".to_string(), 2, palette);
                                        }
                                        Route::Settings(tab) => {
                                            settings_screen(state, tab, palette);
                                        }
                                    }
                                },
                            );

                            surface()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .align(Alignment::BottomCenter),
                                )
                                .style(SurfaceStyle::Filled {
                                    color: tessera_ui::Color::TRANSPARENT,
                                })
                                .child(move || {
                                    floating_bottom_dock(state, palette);
                                });

                            if let Some(msg) = toast.clone() {
                                column()
                                    .modifier(Modifier::new().align(Alignment::BottomCenter))
                                    .children(move || {
                                        let msg = msg.clone();
                                        surface()
                                            .style(SurfaceStyle::Filled {
                                                color: palette.elevated,
                                            })
                                            .shape(Shape::rounded_rectangle(RADIUS_MD))
                                            .on_click(move || {
                                                state.with_mut(|s| s.toast = None);
                                            })
                                            .child(move || {
                                                text(msg.clone())
                                                    .size(TEXT_SMALL)
                                                    .color(palette.text)
                                                    .modifier(
                                                        Modifier::new()
                                                            .padding_symmetric(SPACE_LG, SPACE_SM),
                                                    );
                                            });
                                        tessera_components::spacer::spacer()
                                            .modifier(Modifier::new().height(tessera_ui::Dp(84.0)));
                                    });
                            }

                            workspace_drawer(state, palette);
                            assistant_sheet(state, palette);
                        });
                });
        });
}
