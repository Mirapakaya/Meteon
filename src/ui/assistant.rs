use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, card_container},
};
use meteon_core::{Route, SettingsTab, assistant::AiProvider};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::lazy_list::lazy_row,
    md3::{
        button::{ButtonVariant, button},
        icon_button::icon_button,
        material_icons::outlined,
        surface::{SurfaceStyle, surface},
        text::text,
        text_field::text_field,
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn assistant_sheet(app: State<AppState>, palette: Palette) {
    let (open, enabled, draft, consent, provider, messages, in_flight) = app.with(|s| {
        (
            s.assistant_open,
            s.prefs.assistant_enabled,
            s.assistant_draft.clone(),
            s.assistant.pending_consent.clone(),
            s.selected_ai_provider,
            s.assistant.messages.clone(),
            s.assistant_in_flight,
        )
    });
    if !open {
        return;
    }

    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            let draft = draft.clone();
            let consent = consent.clone();
            let messages = messages.clone();
            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled {
                    color: tessera_ui::Color::from_rgba_u8(0, 0, 0, 150),
                })
                .on_click(move || app.with_mut(|s| s.assistant_open = false));

            surface()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .align(Alignment::BottomCenter)
                        .padding_all(SPACE_MD),
                )
                .style(SurfaceStyle::Filled {
                    color: palette.elevated,
                })
                .shape(Shape::rounded_rectangle(RADIUS_SHEET))
                .child(move || {
                    let draft = draft.clone();
                    let consent = consent.clone();
                    let messages = messages.clone();
                    column()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                        .children(move || {
                            let draft = draft.clone();
                            let consent = consent.clone();
                            let messages = messages.clone();
                            row()
                                .modifier(Modifier::new().fill_max_width())
                                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text("Assistant (Optional)")
                                        .size(TEXT_HEADING)
                                        .color(palette.text);
                                    icon_button()
                                        .icon(outlined::CLOSE_SVG)
                                        .accessibility_label("Close assistant")
                                        .on_click(move || {
                                            app.with_mut(|s| s.assistant_open = false)
                                        });
                                });

                            if !enabled {
                                text("Disabled by default for privacy. Enable in Settings to review context before every send.")
                                    .size(TEXT_SMALL)
                                    .color(palette.text_muted);
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                action_pill("Open Assistant Settings".to_string(), false, palette)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.assistant_open = false;
                                            s.navigate(Route::Settings(SettingsTab::Assistant));
                                        });
                                    });
                            } else {
                                let providers = AiProvider::ALL;
                                lazy_row()
                                    .modifier(Modifier::new().fill_max_width())
                                    .item_spacing(SPACE_XS)
                                    .items(providers.len(), move |i| {
                                        let p = providers[i];
                                        action_pill(p.label().to_string(), p == provider, palette)
                                            .on_click(move || {
                                                app.with_mut(|s| s.selected_ai_provider = p)
                                            });
                                    });
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                for msg in messages.iter().rev().take(4).rev().cloned() {
                                    let is_user = msg.role == "user";
                                    text(format!(
                                        "{}: {}",
                                        if is_user { "You" } else { "Assistant" },
                                        msg.content
                                    ))
                                    .size(TEXT_SMALL)
                                    .color(if is_user {
                                        palette.accent
                                    } else {
                                        palette.text_muted
                                    });
                                    spacer().modifier(Modifier::new().height(SPACE_XS));
                                }
                                text_field()
                                    .outlined()
                                    .modifier(Modifier::new().fill_max_width())
                                    .initial_text(draft.clone())
                                    .placeholder("Ask about unlocked notes...")
                                    .text_color(palette.text)
                                    .on_change(move |v: String| {
                                        app.with_mut(|s| s.assistant_draft = v.clone());
                                        v
                                    });
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                button()
                                    .variant(ButtonVariant::Filled)
                                    .color(palette.accent)
                                    .content_color(palette.bg)
                                    .on_click(move || {
                                        app.with_mut(|s| s.preview_assistant_share())
                                    })
                                    .child(move || {
                                        text(if in_flight { "Waiting for reply..." } else { "Review context & confirm" })
                                            .size(TEXT_SMALL)
                                            .color(palette.bg);
                                    });

                                spacer().modifier(Modifier::new().height(SPACE_XS));
                                row().children(move || {
                                    if in_flight {
                                        action_pill("Check reply".to_string(), true, palette).on_click(move || {
                                            app.with_mut(|s| s.poll_ai_worker())
                                        });
                                        spacer().modifier(Modifier::new().width(SPACE_XS));
                                        action_pill("Cancel".to_string(), false, palette).on_click(move || {
                                            app.with_mut(|s| s.cancel_ai_worker())
                                        });
                                    } else {
                                        action_pill("Clear history".to_string(), false, palette).on_click(move || {
                                            app.with_mut(|s| s.clear_ai_history())
                                        });
                                    }
                                });
                                if let Some(preview) = consent {
                                    spacer().modifier(Modifier::new().height(SPACE_SM));
                                    card_container(palette).child(move || {
                                        let preview = preview.clone();
                                        column()
                                            .modifier(
                                                Modifier::new()
                                                    .fill_max_width()
                                                    .padding_all(SPACE_MD),
                                            )
                                            .children(move || {
                                                let preview = preview.clone();
                                                text(format!(
                                                    "Provider: {} ({} chars)",
                                                    preview.provider, preview.char_count
                                                ))
                                                .size(TEXT_SMALL)
                                                .color(palette.text);
                                                text(format!(
                                                    "Eligible pages: {} · Excluded sensitive: {}",
                                                    preview.page_titles.len(),
                                                    preview.excluded_sensitive_count
                                                ))
                                                .size(TEXT_META)
                                                .color(palette.text_muted);
                                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                                row().children(move || {
                                                    action_pill(
                                                        "Confirm".to_string(),
                                                        true,
                                                        palette,
                                                    )
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.confirm_assistant_local_log()
                                                        })
                                                    });
                                                    spacer()
                                                        .modifier(Modifier::new().width(SPACE_SM));
                                                    action_pill(
                                                        "Cancel".to_string(),
                                                        false,
                                                        palette,
                                                    )
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.assistant.pending_consent = None
                                                        })
                                                    });
                                                });
                                            });
                                    });
                                }
                            }
                            spacer().modifier(Modifier::new().height(Dp(4.0)));
                        });
                });
        });
}
