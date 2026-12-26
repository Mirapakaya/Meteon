use crate::{
    app_state::AppState,
    components::*,
    design::{icons, tokens::*},
    screens::{
        assistant::assistant_sheet,
        databases::database_screen,
        home::{home_overlays, home_screen},
        inbox::inbox_screen,
        onboarding::{
            create_profile_screen, preparing_overlay, splash_screen, tips_screen, use_case_screen,
        },
        page::page_screen,
        page_sheets::templates_screen,
        search::search_screen,
        settings::settings_screen,
        tools::{
            calendar_screen, canvas_screen, files_screen, flashcards_screen, graph_screen,
            journal_screen, quick_capture_screen, simple_tool_screen, tasks_screen,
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
        theme::{MaterialColorScheme, MaterialTheme, material_theme},
    },
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{
    Callback, Color, Modifier, WindowInsets, remember, system_back::system_back_handler, tessera,
};

/// Minimal invisible context carrier required by Tessera's `text` / `text_input` internals.
/// No Material widget appearance is used anywhere in Meteon.
fn neutral_theme_carrier(p: Palette) -> MaterialTheme {
    let mut scheme = if p.is_dark {
        MaterialColorScheme::dark_from_seed(p.accent)
    } else {
        MaterialColorScheme::light_from_seed(p.accent)
    };
    scheme.background = p.bg;
    scheme.on_background = p.text;
    scheme.surface = p.bg;
    scheme.on_surface = p.text;
    scheme.on_surface_variant = p.text_muted;
    scheme.surface_container_low = p.bg;
    scheme.surface_container = p.pill;
    scheme.surface_container_high = p.card;
    scheme.outline = p.divider;
    scheme.outline_variant = p.divider;
    scheme.primary = p.accent;
    scheme.error = p.danger;
    MaterialTheme::from_color_scheme(scheme)
}

#[tessera]
pub fn app() {
    let state = remember(AppState::load_or_init);
    let in_flight = state.with(|s| s.assistant_in_flight);
    if in_flight {
        state.with_mut(|s| s.poll_ai_worker());
    }

    let (theme_mode, scale, onboarding_step, show_gallery, preparing) = state.with(|s| {
        (
            s.prefs.theme,
            s.prefs.text_scale,
            s.onboarding_step,
            s.show_gallery,
            s.preparing_overlay,
        )
    });
    let p = Palette::for_mode(theme_mode);

    let can_go_back = state.with(|s| {
        s.show_gallery
            || s.new_menu_open
            || s.workspace_menu_open
            || s.workspaces_sheet_open
            || s.home_sort_menu_open
            || s.help_sheet_open
            || s.search_filters_open
            || s.page_actions_open
            || s.block_menu_open
            || s.page_format_open
            || s.icon_picker_open
            || s.cover_picker_open
            || s.move_sheet_open
            || s.export_sheet_open
            || s.history_sheet_open
            || s.comments_sheet_open
            || s.db_layout_picker_open
            || s.db_view_settings_open
            || s.assistant_open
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
        .theme(move || neutral_theme_carrier(p))
        .child(move || {
            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: p.bg })
                .child(move || {
                    boxed()
                        .modifier(
                            Modifier::new()
                                .fill_max_size()
                                .window_insets_padding(WindowInsets::SafeDrawing),
                        )
                        .children(move || {
                            if show_gallery {
                                component_gallery_screen(
                                    p,
                                    scale,
                                    Some(Callback::new(move || {
                                        state.with_mut(|s| s.show_gallery = false)
                                    })),
                                );
                                return;
                            }

                            match onboarding_step {
                                1 => {
                                    create_profile_screen(state, p, scale);
                                    return;
                                }
                                2 => {
                                    use_case_screen(state, p, scale);
                                    return;
                                }
                                3 => {
                                    tips_screen(state, p, scale);
                                    return;
                                }
                                99 => {
                                    splash_screen(p);
                                    return;
                                }
                                _ => {}
                            }

                            let (route, initial, unread, toast) = state.with(|s| {
                                let unread = s
                                    .notifications
                                    .iter()
                                    .filter(|n| !n.read && !n.archived)
                                    .count();
                                (
                                    s.route.clone(),
                                    s.prefs.profile.initial(),
                                    unread,
                                    s.toast.clone(),
                                )
                            });
                            let show_top_pills = matches!(route, Route::Home | Route::Inbox);
                            let show_dock = matches!(
                                route,
                                Route::Home
                                    | Route::Inbox
                                    | Route::Tasks
                                    | Route::Journal
                                    | Route::Database(_)
                            );

                            column().modifier(Modifier::new().fill_max_size()).children(
                                move || {
                                    let route = route.clone();
                                    let initial = initial.clone();
                                    if show_top_pills {
                                        top_pills(
                                            initial,
                                            route.clone(),
                                            unread,
                                            p,
                                            scale,
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| {
                                                    s.workspace_menu_open = !s.workspace_menu_open
                                                })
                                            })),
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| s.navigate(Route::Home))
                                            })),
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| {
                                                    s.assistant_open = true;
                                                    s.chats_sheet_open = true;
                                                })
                                            })),
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| s.navigate(Route::Inbox))
                                            })),
                                        );
                                    }

                                    match route {
                                        Route::Home => {
                                            home_screen(state, p, scale);
                                        }
                                        Route::Page(id) => {
                                            page_screen(state, id, p, scale);
                                        }
                                        Route::Database(id) => {
                                            database_screen(state, id, p, scale);
                                        }
                                        Route::Search => {
                                            search_screen(state, p, scale);
                                        }
                                        Route::Inbox => {
                                            inbox_screen(state, p, scale);
                                        }
                                        Route::Templates => {
                                            templates_screen(state, p, scale);
                                        }
                                        Route::Tasks => {
                                            tasks_screen(state, p, scale);
                                        }
                                        Route::Calendar => {
                                            calendar_screen(state, p, scale);
                                        }
                                        Route::Journal => {
                                            journal_screen(state, p, scale);
                                        }
                                        Route::Canvas(_) => {
                                            canvas_screen(state, p, scale);
                                        }
                                        Route::Graph(_) => {
                                            graph_screen(state, p, scale);
                                        }
                                        Route::Flashcards => {
                                            flashcards_screen(state, p, scale);
                                        }
                                        Route::QuickCapture => {
                                            quick_capture_screen(state, p, scale);
                                        }
                                        Route::Files => {
                                            files_screen(state, "Files".into(), 0, p, scale);
                                        }
                                        Route::Archive => {
                                            files_screen(state, "Archive".into(), 1, p, scale);
                                        }
                                        Route::Trash => {
                                            files_screen(state, "Trash".into(), 2, p, scale);
                                        }
                                        Route::Tags | Route::TagView(_) => simple_tool_screen(
                                            state,
                                            "Tags".into(),
                                            icons::TAGS,
                                            "Tag pages with #hashtags inside the editor.".into(),
                                            p,
                                            scale,
                                        ),
                                        Route::MindMap(_) => simple_tool_screen(
                                            state,
                                            "Mind map".into(),
                                            icons::NETWORK,
                                            "Outline connected ideas locally.".into(),
                                            p,
                                            scale,
                                        ),
                                        Route::VaultManager => simple_tool_screen(
                                            state,
                                            "Workspaces".into(),
                                            icons::FOLDER_OPEN,
                                            "Manage local vault folders on this device.".into(),
                                            p,
                                            scale,
                                        ),
                                        Route::ImportExport => simple_tool_screen(
                                            state,
                                            "Import & export".into(),
                                            icons::DOWNLOAD,
                                            "Export Markdown, HTML, CSV, or local backups.".into(),
                                            p,
                                            scale,
                                        ),
                                        Route::Settings(tab) => {
                                            settings_screen(state, tab, p, scale);
                                        }
                                    }
                                },
                            );

                            if show_dock {
                                surface()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .align(Alignment::BottomCenter),
                                    )
                                    .style(SurfaceStyle::Filled {
                                        color: Color::new(p.bg.r, p.bg.g, p.bg.b, 0.88),
                                    })
                                    .child(move || {
                                        floating_dock(
                                            p,
                                            scale,
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| s.navigate(Route::Search))
                                            })),
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| {
                                                    s.chats_sheet_open = false;
                                                    s.assistant_open = true;
                                                })
                                            })),
                                            Some(Callback::new(move || {
                                                state.with_mut(|s| {
                                                    s.new_menu_open = !s.new_menu_open
                                                })
                                            })),
                                        );
                                    });
                            }

                            home_overlays(state, p, scale);
                            assistant_sheet(state, p, scale);

                            if let Some(msg) = toast {
                                toast_bar(
                                    msg,
                                    p,
                                    scale,
                                    None,
                                    Some(Callback::new(move || state.with_mut(|s| s.toast = None))),
                                );
                            }

                            if preparing {
                                preparing_overlay(p, scale);
                            }
                        });
                });
        });
}
