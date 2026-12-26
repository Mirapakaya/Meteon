//! S40 Full-height Assistant sheet, S41 Persona, S42 Chats history list.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{Route, SettingsTab, assistant::AiProvider};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::{
        lazy_list::{lazy_column, lazy_row},
        scrollable::ScrollBarBehavior,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn assistant_sheet(app: State<AppState>, p: Palette, scale: f32) {
    let open = app.with(|s| s.assistant_open);
    if !open {
        return;
    }

    boxed().modifier(Modifier::new().fill_max_size()).children(move || {
        surface()
            .modifier(Modifier::new().fill_max_size())
            .style(SurfaceStyle::Filled { color: p.scrim })
            .on_click(move || app.with_mut(|s| s.assistant_open = false));

        surface()
            .modifier(Modifier::new().fill_max_size().align(Alignment::BottomCenter))
            .style(SurfaceStyle::Filled { color: p.bg })
            .shape(Shape::rounded_rectangle(RADIUS_16))
            .child(move || {
                column().modifier(Modifier::new().fill_max_size()).children(move || {
                    let (enabled, provider, in_flight, persona_name, show_chats) = app.with(|s| {
                        (
                            s.prefs.assistant_enabled,
                            s.selected_ai_provider,
                            s.assistant_in_flight,
                            if s.assistant_persona_name.trim().is_empty() {
                                "Assistant".to_string()
                            } else {
                                s.assistant_persona_name.clone()
                            },
                            s.chats_sheet_open,
                        )
                    });

                    row()
                        .modifier(Modifier::new().fill_max_width().padding_symmetric(Dp(0.0), SPACE_8))
                        .main_axis_alignment(MainAxisAlignment::Center)
                        .children(move || {
                            surface()
                                .modifier(Modifier::new().size(HANDLE_W, HANDLE_H))
                                .style(SurfaceStyle::Filled { color: p.divider })
                                .shape(Shape::rounded_rectangle(Dp(18.0)));
                        });

                    row()
                        .modifier(Modifier::new().fill_max_width().padding_symmetric(EDGE, SPACE_8))
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let persona_name = persona_name.clone();
                            ghost_icon(icons::CLOCK, p.text, "History".into()).on_click(move || {
                                app.with_mut(|s| s.chats_sheet_open = !s.chats_sheet_open)
                            });
                            spacer().modifier(Modifier::new().weight(1.0));
                            icon_vec(icons::SPARKLES, Dp(18.0), p.accent);
                            spacer().modifier(Modifier::new().width(SPACE_6));
                            txt(persona_name, FS_SHEET_TITLE, 600, p.text, scale).family("Inter").single_line(true);
                            spacer().modifier(Modifier::new().weight(1.0));
                            ghost_icon(icons::SQUARE_PEN, p.text, "New chat".into()).on_click(move || {
                                app.with_mut(|s| s.start_new_chat())
                            });
                            ghost_icon(icons::X, p.text_muted, "Close".into()).on_click(move || {
                                app.with_mut(|s| s.assistant_open = false)
                            });
                        });
                    hline(p.divider);

                    if show_chats {
                        column().modifier(Modifier::new().fill_max_width().weight(1.0).padding_all(EDGE)).children(move || {
                            let chats = app.with(|s| s.local_chats.clone());
                            txt("Chats".into(), FS_H2, 700, p.text, scale).family("Inter").single_line(true);
                            spacer().modifier(Modifier::new().height(SPACE_12));
                            if chats.is_empty() {
                                empty_state(icons::MESSAGE_CIRCLE, "No chats yet".into(), "Start a new conversation above.".into(), p, scale);
                            } else {
                                grouped_list(p).children(move || {
                                    let chats = app.with(|s| s.local_chats.clone());
                                    let len = chats.len();
                                    for (idx, c) in chats.into_iter().enumerate() {
                                        list_row(c, true, false, idx + 1 < len, p, scale).subtitle("Local thread".into()).leading_svg(icons::MESSAGE_CIRCLE).on_click(move || {
                                            app.with_mut(|s| s.chats_sheet_open = false)
                                        });
                                    }
                                });
                            }
                        });
                    } else if !enabled {
                        column()
                            .modifier(Modifier::new().fill_max_width().weight(1.0).padding_all(EDGE))
                            .main_axis_alignment(MainAxisAlignment::Center)
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                icon_vec(icons::SHIELD, Dp(40.0), p.text_muted);
                                spacer().modifier(Modifier::new().height(SPACE_12));
                                txt("Assistant is off by default".into(), FS_H2, 600, p.text, scale).family("Inter").single_line(true);
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                txt("Enable in Settings to use your own API key. Every send asks for explicit consent and excludes locked notes.".into(), FS_SECTION, 400, p.text_muted, scale).family("Inter").single_line(false);
                                spacer().modifier(Modifier::new().height(SPACE_20));
                                primary_button("Open Assistant Settings".into(), true, p, scale).on_click(move || {
                                    app.with_mut(|s| {
                                        s.assistant_open = false;
                                        s.navigate(Route::Settings(SettingsTab::Assistant));
                                    });
                                });
                            });
                    } else {
                        let msg_count = app.with(|s| s.assistant.messages.len());
                        let _ = lazy_column().cross_axis_alignment(CrossAxisAlignment::Start).scrollbar_behavior(ScrollBarBehavior::Hidden)
                            .modifier(Modifier::new().fill_max_width().weight(1.0))
                            .content_padding(EDGE)
                            .item_spacing(SPACE_12)
                            .items(msg_count, move |i| {
                                if let Some(msg) = app.with(|s| s.assistant.messages.get(i).cloned()) {
                                    let is_user = msg.role == "user";
                                    surface()
                                        .modifier(Modifier::new().fill_max_width())
                                        .style(SurfaceStyle::FilledOutlined {
                                            fill_color: if is_user { p.pill } else { p.card },
                                            border_color: p.divider,
                                            border_width: Dp(1.0),
                                        })
                                        .shape(Shape::rounded_rectangle(RADIUS_12))
                                        .child(move || {
                                            let content = msg.content.clone();
                                            column().modifier(Modifier::new().padding_all(SPACE_12)).children(move || {
                                                txt(if is_user { "You".into() } else { "Assistant".into() }, FS_CAPTION, 600, if is_user { p.text_muted } else { p.accent }, scale).family("Inter").single_line(true);
                                                spacer().modifier(Modifier::new().height(SPACE_4));
                                                txt(content.clone(), FS_BODY, 400, p.text, scale).family("Inter").single_line(false);
                                            });
                                        });
                                }
                            });

                        if app.with(|s| s.assistant.pending_consent.is_some()) {
                            column().modifier(Modifier::new().fill_max_width().padding_symmetric(EDGE, SPACE_8)).children(move || {
                                grouped_list(p).children(move || {
                                    column().modifier(Modifier::new().padding_all(SPACE_12)).children(move || {
                                        if let Some(preview) = app.with(|s| s.assistant.pending_consent.clone()) {
                                            txt(format!("Confirm send to {} ({} chars)", preview.provider, preview.char_count), FS_SECTION, 600, p.text, scale).family("Inter").single_line(false);
                                            spacer().modifier(Modifier::new().height(SPACE_4));
                                            txt(format!("Pages: {} · Excluded sensitive: {}", preview.page_titles.len(), preview.excluded_sensitive_count), FS_CAPTION, 400, p.text_muted, scale).family("Inter").single_line(false);
                                        }
                                        spacer().modifier(Modifier::new().height(SPACE_8));
                                        row().children(move || {
                                            compact_pill_button("Send".into(), true, p, scale).on_click(move || app.with_mut(|s| s.send_assistant_confirmed()));
                                            spacer().modifier(Modifier::new().width(SPACE_8));
                                            compact_pill_button("Cancel".into(), false, p, scale).on_click(move || app.with_mut(|s| s.assistant.pending_consent = None));
                                        });
                                    });
                                });
                            });
                        }

                        column().modifier(Modifier::new().fill_max_width().padding_all(EDGE)).children(move || {
                            lazy_row().scrollbar_behavior(ScrollBarBehavior::Hidden)
                                .modifier(Modifier::new().fill_max_width())
                                .item_spacing(SPACE_6)
                                .items(AiProvider::ALL.len(), move |i| {
                                    let pr = AiProvider::ALL[i];
                                    chip(pr.label().into(), pr == provider, p, scale).on_click(move || app.with_mut(|s| s.selected_ai_provider = pr));
                                });
                            spacer().modifier(Modifier::new().height(SPACE_8));
                            surface()
                                .modifier(Modifier::new().fill_max_width())
                                .style(SurfaceStyle::FilledOutlined { fill_color: p.card, border_color: p.divider, border_width: Dp(1.0) })
                                .shape(Shape::rounded_rectangle(RADIUS_16))
                                .child(move || {
                                    column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_12)).children(move || {
                                        let draft = app.with(|s| s.assistant_draft.clone());
                                        bare_input(draft, "Ask anything about unlocked notes…".into(), false, FS_BODY, 400, p, scale).family("Inter").on_change(move |v: String| {
                                            app.with_mut(|s| s.assistant_draft = v.clone());
                                            v
                                        });
                                        spacer().modifier(Modifier::new().height(SPACE_8));
                                        row().modifier(Modifier::new().fill_max_width()).cross_axis_alignment(CrossAxisAlignment::Center).children(move || {
                                            ghost_icon(icons::PLUS, p.text_muted, "Attach".into());
                                            ghost_icon(icons::SLIDERS_HORIZONTAL, p.text_muted, "Options".into()).on_click(move || app.with_mut(|s| { s.assistant_open = false; s.navigate(Route::Settings(SettingsTab::Assistant)); }));
                                            spacer().modifier(Modifier::new().weight(1.0));
                                            if in_flight {
                                                compact_pill_button("Stop".into(), false, p, scale).on_click(move || app.with_mut(|s| s.cancel_ai_worker()));
                                            } else {
                                                icon_circle(icons::ARROW_UP, Dp(34.0), p.accent, p.on_accent, "Send".into()).on_click(move || app.with_mut(|s| s.preview_assistant_share()));
                                            }
                                        });
                                    });
                                });
                        });
                    }
                });
            });
    });
}
