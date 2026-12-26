//! S44 Settings, S45 Lock/Password notice, S46 Trash & Help.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{AppLanguage, Route, SettingsTab, ThemeMode};
use tessera_components::{
    alignment::CrossAxisAlignment, column::column, md3::lazy_list::lazy_column, row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Callback, CallbackWith, Dp, Modifier, State, tessera};

#[tessera]
pub fn settings_screen(app: State<AppState>, tab: SettingsTab, p: Palette, scale: f32) {
    column()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(Dp(52.0))
                        .padding_symmetric(SPACE_8, Dp(0.0)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(
                        icons::CHEVRON_LEFT,
                        p.text,
                        "Back".into(),
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.go_back();
                            });
                        })),
                    );
                    spacer().modifier(Modifier::new().weight(1.0));
                    txt(
                        match tab {
                            SettingsTab::Index => "Settings",
                            SettingsTab::Profile => "Profile",
                            SettingsTab::Appearance => "Appearance",
                            SettingsTab::Editor => "Editor",
                            SettingsTab::Language => "Language",
                            SettingsTab::Notifications => "Notifications",
                            SettingsTab::Privacy => "Privacy & security",
                            SettingsTab::Vault => "Storage & backup",
                            SettingsTab::Assistant => "Assistant",
                            SettingsTab::About => "About",
                        }
                        .into(),
                        FS_SHEET_TITLE,
                        600,
                        p.text,
                        Some("Inter"),
                        Some(true),
                        scale,
                    );
                    spacer().modifier(Modifier::new().weight(1.0));
                    spacer().modifier(Modifier::new().width(Dp(36.0)));
                });
            hline(p.divider);

            let _ = lazy_column()
                .modifier(Modifier::new().fill_max_width().weight(1.0))
                .content_padding(EDGE)
                .item_spacing(SPACE_16)
                .item(move || match tab {
                    SettingsTab::Index => {
                        column()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                grouped_list(p, move || {
                                    let (theme, lang) =
                                        app.with(|s| (s.prefs.theme, s.prefs.language));
                                    list_row(
                                        "Profile".into(),
                                        None,
                                        Some(icons::USER),
                                        None,
                                        None,
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Profile))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Appearance".into(),
                                        None,
                                        Some(icons::SUN),
                                        None,
                                        Some(
                                            match theme {
                                                ThemeMode::System => "System",
                                                ThemeMode::Light => "Light",
                                                ThemeMode::Dark => "Dark",
                                            }
                                            .into(),
                                        ),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Appearance))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Notifications".into(),
                                        None,
                                        Some(icons::BELL),
                                        None,
                                        None,
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(
                                                    SettingsTab::Notifications,
                                                ))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Language".into(),
                                        None,
                                        Some(icons::LANGUAGES),
                                        None,
                                        Some(lang.label().into()),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Language))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Editor".into(),
                                        None,
                                        Some(icons::TYPE_ICON),
                                        None,
                                        None,
                                        true,
                                        false,
                                        false,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Editor))
                                            })
                                        })),
                                    );
                                });
                                spacer().modifier(Modifier::new().height(SPACE_16));
                                grouped_list(p, move || {
                                    let ai_enabled = app.with(|s| s.prefs.assistant_enabled);
                                    list_row(
                                        "Assistant".into(),
                                        Some("Optional, off by default".into()),
                                        Some(icons::SPARKLES),
                                        None,
                                        Some(if ai_enabled { "On" } else { "Off" }.into()),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Assistant))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Privacy & security".into(),
                                        None,
                                        Some(icons::SHIELD),
                                        None,
                                        None,
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Privacy))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Storage & backup".into(),
                                        None,
                                        Some(icons::DATABASE),
                                        None,
                                        None,
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Vault))
                                            })
                                        })),
                                    );
                                    list_row(
                                        "Component Gallery".into(),
                                        Some("Design system inspector".into()),
                                        Some(icons::PALETTE),
                                        None,
                                        None,
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| s.show_gallery = true)
                                        })),
                                    );
                                    list_row(
                                        "About".into(),
                                        None,
                                        Some(icons::INFO),
                                        None,
                                        Some("4.0".into()),
                                        true,
                                        false,
                                        false,
                                        p,
                                        scale,
                                        Some(Callback::new(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::About))
                                            })
                                        })),
                                    );
                                });
                            });
                    }
                    SettingsTab::Appearance => {
                        grouped_list(p, move || {
                            let theme = app.with(|s| s.prefs.theme);
                            for (idx, (m, lbl, svg)) in [
                                (ThemeMode::System, "System default", icons::MONITOR),
                                (ThemeMode::Light, "Light", icons::SUN),
                                (ThemeMode::Dark, "Dark", icons::MOON),
                            ]
                            .iter()
                            .copied()
                            .enumerate()
                            {
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .height(TOUCH_MIN)
                                            .padding_symmetric(EDGE, Dp(0.0)),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        icon_vec(svg, ICON_SIZE, p.text_muted);
                                        spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                                        txt(
                                            lbl.into(),
                                            FS_BODY,
                                            400,
                                            p.text,
                                            Some("Inter"),
                                            Some(true),
                                            scale,
                                        );
                                        spacer().modifier(Modifier::new().weight(1.0));
                                        radio_dot(
                                            theme == m,
                                            p,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| {
                                                    s.prefs.theme = m;
                                                    s.persist_prefs();
                                                })
                                            })),
                                        );
                                    });
                                if idx < 2 {
                                    hline_inset(p.divider, Dp(54.0));
                                }
                            }
                        });
                    }
                    SettingsTab::Profile => {
                        column().children(move || {
                            let (dn, wn) = app.with(|s| {
                                (
                                    s.prefs.profile.display_name.clone(),
                                    s.prefs.profile.workspace_name.clone(),
                                )
                            });
                            txt(
                                "Display name".into(),
                                FS_SECTION,
                                500,
                                p.text_muted,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            clean_input(
                                dn,
                                "Your name".into(),
                                false,
                                true,
                                false,
                                FS_BODY,
                                Some("Inter"),
                                p,
                                scale,
                                Some(CallbackWith::new(move |v: String| {
                                    app.with_mut(|s| {
                                        s.prefs.profile.display_name = v.clone();
                                        s.persist_prefs();
                                    });
                                    v
                                })),
                            );
                            spacer().modifier(Modifier::new().height(SPACE_16));
                            txt(
                                "Workspace name".into(),
                                FS_SECTION,
                                500,
                                p.text_muted,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            clean_input(
                                wn,
                                "Personal".into(),
                                false,
                                true,
                                false,
                                FS_BODY,
                                Some("Inter"),
                                p,
                                scale,
                                Some(CallbackWith::new(move |v: String| {
                                    app.with_mut(|s| {
                                        s.prefs.profile.workspace_name = v.clone();
                                        s.persist_prefs();
                                    });
                                    v
                                })),
                            );
                        });
                    }
                    SettingsTab::Language => {
                        grouped_list(p, move || {
                            let lang = app.with(|s| s.prefs.language);
                            for (idx, l) in AppLanguage::ALL.iter().copied().enumerate() {
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .height(TOUCH_MIN)
                                            .padding_symmetric(EDGE, Dp(0.0)),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        txt(
                                            l.label().into(),
                                            FS_BODY,
                                            400,
                                            p.text,
                                            Some("Inter"),
                                            Some(true),
                                            scale,
                                        );
                                        spacer().modifier(Modifier::new().weight(1.0));
                                        radio_dot(
                                            lang == l,
                                            p,
                                            Some(Callback::new(move || {
                                                app.with_mut(|s| {
                                                    s.prefs.language = l;
                                                    s.persist_prefs();
                                                })
                                            })),
                                        );
                                    });
                                if idx + 1 < AppLanguage::ALL.len() {
                                    hline_inset(p.divider, EDGE);
                                }
                            }
                        });
                    }
                    SettingsTab::Assistant => {
                        grouped_list(p, move || {
                            let ai_enabled = app.with(|s| s.prefs.assistant_enabled);
                            row()
                                .modifier(
                                    Modifier::new()
                                        .fill_max_width()
                                        .height(TOUCH_MIN)
                                        .padding_symmetric(EDGE, Dp(0.0)),
                                )
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    column().modifier(Modifier::new().weight(1.0)).children(
                                        move || {
                                            txt(
                                                "Enable assistant".into(),
                                                FS_BODY,
                                                500,
                                                p.text,
                                                Some("Inter"),
                                                Some(true),
                                                scale,
                                            );
                                            txt(
                                                "Off by default; asks consent before every send"
                                                    .into(),
                                                FS_CAPTION,
                                                400,
                                                p.text_muted,
                                                Some("Inter"),
                                                Some(true),
                                                scale,
                                            );
                                        },
                                    );
                                    toggle_switch(
                                        ai_enabled,
                                        p,
                                        Some(CallbackWith::new(move |v: bool| {
                                            app.with_mut(|s| {
                                                s.prefs.assistant_enabled = v;
                                                s.persist_prefs();
                                            })
                                        })),
                                    );
                                });
                        });
                    }
                    SettingsTab::Privacy => {
                        grouped_list(p, move || {
                            list_row(
                                "Cloud backup".into(),
                                Some("Disabled (allowBackup=false)".into()),
                                Some(icons::SHIELD),
                                None,
                                Some("Off".into()),
                                false,
                                false,
                                true,
                                p,
                                scale,
                                None,
                            );
                            list_row(
                                "Key storage".into(),
                                Some(crate::platform::android::secure_storage_status().into()),
                                Some(icons::LOCK),
                                None,
                                None,
                                false,
                                false,
                                false,
                                p,
                                scale,
                                None,
                            );
                        });
                    }
                    SettingsTab::Vault => {
                        column().children(move || {
                            primary_button(
                                "Create local backup".into(),
                                true,
                                p,
                                scale,
                                Some(Callback::new(move || {
                                    app.with_mut(|s| s.export_backup_now())
                                })),
                            );
                            spacer().modifier(Modifier::new().height(SPACE_12));
                            grouped_list(p, move || {
                                list_row(
                                    "Vault manager".into(),
                                    None,
                                    Some(icons::FOLDER_OPEN),
                                    None,
                                    None,
                                    true,
                                    false,
                                    true,
                                    p,
                                    scale,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| s.navigate(Route::VaultManager))
                                    })),
                                );
                                list_row(
                                    "Import & export".into(),
                                    None,
                                    Some(icons::DOWNLOAD),
                                    None,
                                    None,
                                    true,
                                    false,
                                    false,
                                    p,
                                    scale,
                                    Some(Callback::new(move || {
                                        app.with_mut(|s| s.navigate(Route::ImportExport))
                                    })),
                                );
                            });
                        });
                    }
                    SettingsTab::About => {
                        grouped_list(p, move || {
                            list_row(
                                "Meteon".into(),
                                Some("4.0.0 — Pure Rust Android Workspace".into()),
                                Some(icons::INFO),
                                None,
                                None,
                                false,
                                false,
                                true,
                                p,
                                scale,
                                None,
                            );
                            list_row(
                                "License".into(),
                                Some("Apache-2.0 · Icons: Lucide (ISC) · Fonts: OFL".into()),
                                Some(icons::FILE_TEXT),
                                None,
                                None,
                                false,
                                false,
                                false,
                                p,
                                scale,
                                None,
                            );
                        });
                    }
                    SettingsTab::Notifications | SettingsTab::Editor => {
                        grouped_list(p, move || {
                            list_row(
                                "Local reminders".into(),
                                Some("Stored inside the vault (AlarmManager JNI pending)".into()),
                                Some(icons::BELL),
                                None,
                                None,
                                false,
                                false,
                                false,
                                p,
                                scale,
                                None,
                            );
                        });
                    }
                });
        });

    if app.with(|s| s.help_sheet_open) {
        bottom_sheet(
            Some("Offline help".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.help_sheet_open = false)
            })),
            move || {
                grouped_list(p, move || {
                    list_row(
                        "Plain Markdown vault".into(),
                        Some("All notes stay on your device".into()),
                        Some(icons::FILE_TEXT),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        None,
                    );
                    list_row(
                        "Backups".into(),
                        Some("Settings → Storage & backup".into()),
                        Some(icons::DOWNLOAD),
                        None,
                        None,
                        false,
                        false,
                        false,
                        p,
                        scale,
                        None,
                    );
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }
}
