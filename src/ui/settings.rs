use crate::{
    app_state::AppState,
    design::tokens::*,
    ui::{action_pill, back_button, card_container, grouped_row, section_label},
};
use meteon_core::{Route, SettingsTab, ThemeMode};
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::{lazy_list::lazy_column, switch::switch, text::text, text_field::text_field},
    row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{CallbackWith, Dp, Modifier, State, tessera};

#[tessera]
fn setting_toggle(
    label: String,
    checked: bool,
    palette: Palette,
    on_toggle: Option<CallbackWith<bool, ()>>,
) {
    row()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(Dp(0.0), SPACE_XS),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            text(label.clone()).size(TEXT_UI).color(palette.text);
            switch(checked).on_toggle(move |v| {
                if let Some(cb) = on_toggle {
                    cb.call(v);
                }
            });
        });
}

#[tessera]
pub fn settings_screen(app: State<AppState>, tab: SettingsTab, palette: Palette) {
    let prefs = app.with(|s| s.prefs.clone());
    let vault_path = app.with(|s| s.vault_dir.to_string_lossy().to_string());
    let encrypted_count = app.with(|s| s.pages.iter().filter(|p| p.encrypted).count());
    let locked_count = app.with(|s| s.pages.iter().filter(|p| p.locked).count());

    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(SPACE_LG)
        .item_spacing(SPACE_MD)
        .item(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    back_button().on_click(move || app.with_mut(|s| { s.go_back(); }));
                    text(tab.title()).size(TEXT_TITLE).color(palette.text);
                });
        })
        .item(move || {
            let prefs = prefs.clone();
            let vault_path = vault_path.clone();
            match tab {
                SettingsTab::Index => {
                    let all = SettingsTab::ALL;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width()).children(move || {
                            for (i, t) in all.iter().copied().enumerate() {
                                grouped_row(t.title().to_string(), palette)
                                    .show_divider(i + 1 < all.len())
                                    .on_click(move || app.with_mut(|s| s.navigate(Route::Settings(t))));
                            }
                        });
                    });
                }
                SettingsTab::Profile => {
                    let dn = prefs.profile.display_name.clone();
                    let wn = prefs.profile.workspace_name.clone();
                    card_container(palette).child(move || {
                        let dn = dn.clone();
                        let wn = wn.clone();
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            section_label("Display name (stored locally)".to_string(), palette);
                            text_field()
                                .outlined()
                                .modifier(Modifier::new().fill_max_width())
                                .initial_text(dn.clone())
                                .placeholder("Your name")
                                .text_color(palette.text)
                                .on_change(move |v: String| {
                                    app.with_mut(|s| { s.prefs.profile.display_name = v.clone(); s.persist_prefs(); });
                                    v
                                });
                            spacer().modifier(Modifier::new().height(SPACE_MD));
                            section_label("Workspace name".to_string(), palette);
                            text_field()
                                .outlined()
                                .modifier(Modifier::new().fill_max_width())
                                .initial_text(wn.clone())
                                .placeholder("Personal")
                                .text_color(palette.text)
                                .on_change(move |v: String| {
                                    app.with_mut(|s| { s.prefs.profile.workspace_name = v.clone(); s.persist_prefs(); });
                                    v
                                });
                        });
                    });
                }
                SettingsTab::Appearance => {
                    let theme = prefs.theme;
                    let rm = prefs.reduced_motion;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            section_label("Theme".to_string(), palette);
                            row().children(move || {
                                for (m, lbl) in [(ThemeMode::Light, "Light"), (ThemeMode::Dark, "Dark"), (ThemeMode::System, "System")] {
                                    action_pill(lbl.to_string(), theme == m, palette).on_click(move || app.with_mut(|s| s.set_theme(m)));
                                    spacer().modifier(Modifier::new().width(SPACE_SM));
                                }
                            });
                            spacer().modifier(Modifier::new().height(SPACE_MD));
                            setting_toggle("Reduced motion".to_string(), rm, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.reduced_motion = v; s.persist_prefs(); });
                            });
                        });
                    });
                }
                SettingsTab::Editor => {
                    let auto = prefs.autosave;
                    let sp = prefs.spellcheck;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            setting_toggle("Autosave Markdown changes".to_string(), auto, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.autosave = v; s.persist_prefs(); });
                            });
                            setting_toggle("Spellcheck".to_string(), sp, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.spellcheck = v; s.persist_prefs(); });
                            });
                        });
                    });
                }
                SettingsTab::Language => {
                    let cur = prefs.language;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            for lang in meteon_core::AppLanguage::ALL {
                                action_pill(lang.label().to_string(), cur == *lang, palette).on_click(move || {
                                    app.with_mut(|s| s.set_language(*lang));
                                });
                                spacer().modifier(Modifier::new().height(SPACE_XS));
                            }
                        });
                    });
                }
                SettingsTab::Notifications => {
                    let lr = prefs.local_reminders;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            setting_toggle("Local reminders only".to_string(), lr, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.local_reminders = v; s.persist_prefs(); });
                            });
                        });
                    });
                }
                SettingsTab::Privacy => {
                    let al = prefs.app_lock_enabled;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            text("Offline-first · Zero accounts · Zero telemetry · Zero tracking").size(TEXT_SMALL).color(palette.accent);
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            text(format!("Encrypted pages: {encrypted_count} · Locked pages: {locked_count}")).size(TEXT_SMALL).color(palette.text);
                            let caps = crate::platform::android::capabilities();
                            text(format!("Key storage: {}", crate::platform::android::secure_storage_status())).size(TEXT_META).color(palette.text_muted);
                            text(format!(
                                "JNI status — Files: {} · SAF: {} · Photo: {} · Keystore: {} · Alarms: {} · Share: {} · TalkBack: {}",
                                if caps.app_files_dir { "ready" } else { "pending" },
                                if caps.saf_picker { "ready" } else { "pending" },
                                if caps.photo_picker { "ready" } else { "pending" },
                                if caps.keystore { "ready" } else { "pending" },
                                if caps.alarm_notifications { "ready" } else { "pending" },
                                if caps.share_intent { "ready" } else { "pending" },
                                if caps.talkback_accesskit { "ready" } else { "pending" },
                            )).size(TEXT_META).color(palette.text_muted);
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            setting_toggle("App lock".to_string(), al, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.app_lock_enabled = v; s.persist_prefs(); });
                            });
                            action_pill("Create verified backup".to_string(), false, palette).on_click(move || app.with_mut(|s| s.export_backup_to_disk()));
                        });
                    });
                }
                SettingsTab::Vault => {
                    card_container(palette).child(move || {
                        let vault_path = vault_path.clone();
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            section_label("Local vault path".to_string(), palette);
                            text(vault_path.clone()).size(TEXT_META).color(palette.text_muted);
                            spacer().modifier(Modifier::new().height(SPACE_MD));
                            action_pill("Export backup".to_string(), false, palette).on_click(move || app.with_mut(|s| s.export_backup_to_disk()));
                        });
                    });
                }
                SettingsTab::Assistant => {
                    let ae = prefs.assistant_enabled;
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            text("Optional AI is the only feature permitted to use the network, and only when you confirm each send.")
                                .size(TEXT_SMALL)
                                .color(palette.text_muted);
                            spacer().modifier(Modifier::new().height(SPACE_SM));
                            setting_toggle("Enable optional AI assistant".to_string(), ae, palette).on_toggle(move |v| {
                                app.with_mut(|s| { s.prefs.assistant_enabled = v; s.persist_prefs(); });
                            });
                        });
                    });
                }
                SettingsTab::About => {
                    card_container(palette).child(move || {
                        column().modifier(Modifier::new().fill_max_width().padding_all(SPACE_LG)).children(move || {
                            text("Meteon 4.0.0 — Android Rust Edition").size(TEXT_HEADING).color(palette.text);
                            text("Pure Rust · Tessera GPU UI · Zero WebView · Zero React · Apache-2.0").size(TEXT_SMALL).color(palette.text_muted);
                        });
                    });
                }
            }
        })
        .item(move || {
            spacer().modifier(Modifier::new().height(Dp(84.0)));
        });
}
