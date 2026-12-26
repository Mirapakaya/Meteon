use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, card_container},
};
use meteon_core::{Route, SettingsTab};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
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
    let (open, enabled, draft, consent) = app.with(|s| {
        (
            s.assistant_open,
            s.prefs.assistant_enabled,
            s.assistant_draft.clone(),
            s.assistant.pending_consent_preview.clone(),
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
            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: tessera_ui::Color::from_rgba_u8(0, 0, 0, 150) })
                .on_click(move || app.with_mut(|s| s.assistant_open = false));

            surface()
                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG))
                .style(SurfaceStyle::Filled { color: palette.elevated })
                .shape(Shape::rounded_rectangle(RADIUS_SHEET))
                .child(move || {
                    let draft = draft.clone();
                    let consent = consent.clone();
                    column().modifier(Modifier::new().fill_max_width()).children(move || {
                        let draft = draft.clone();
                        let consent = consent.clone();
                        row()
                            .modifier(Modifier::new().fill_max_width())
                            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                text("Assistant (Optional)").size(TEXT_HEADING).color(palette.text);
                                icon_button()
                                    .icon(outlined::CLOSE_SVG)
                                    .accessibility_label("Close assistant")
                                    .on_click(move || app.with_mut(|s| s.assistant_open = false));
                            });

                        if !enabled {
                            text("Disabled by default for privacy. Enable in Settings to review context before every send.")
                                .size(TEXT_SMALL)
                                .color(palette.text_muted);
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            action_pill("Open Assistant Settings".to_string(), false, palette).on_click(move || {
                                app.with_mut(|s| {
                                    s.assistant_open = false;
                                    s.navigate(Route::Settings(SettingsTab::Assistant));
                                });
                            });
                        } else {
                            text_field()
                                .outlined()
                                .modifier(Modifier::new().fill_max_width())
                                .initial_text(draft.clone())
                                .placeholder("Ask about selected notes...")
                                .text_color(palette.text)
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.assistant_draft = v.clone());
                                    v
                                });
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            button()
                                .variant(ButtonVariant::Filled)
                                .color(palette.accent)
                                .on_click(move || app.with_mut(AppState::preview_assistant_share))
                                .child(|| { text("Preview context before sending").size(TEXT_SMALL); });

                            if let Some(preview) = consent.clone() {
                                spacer().modifier(Modifier::new().height(SPACE_SM));
                                card_container(palette).child(move || {
                                    let preview = preview.clone();
                                    column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_MD)).children(move || {
                                        text("Consent preview").size(TEXT_META).color(palette.accent);
                                        text(preview.clone()).size(TEXT_META).color(palette.text);
                                        action_pill("Cancel".to_string(), false, palette).on_click(move || {
                                            app.with_mut(|s| s.assistant.pending_consent_preview = None);
                                        });
                                    });
                                });
                            }
                        }
                        spacer().modifier(Modifier::new().height(Dp(12.0)));
                    });
                });
        });
}
