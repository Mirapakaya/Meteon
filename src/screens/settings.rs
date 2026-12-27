//! S44 Settings, S45 Lock/Password notice, S46 Trash & Help.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{AppLanguage, Route, SettingsTab, ThemeMode};
use tessera_components::md3::scrollable::ScrollBarBehavior;
use tessera_components::{
    alignment::CrossAxisAlignment, column::column, md3::lazy_list::lazy_column, row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Dp, Modifier, State, tessera};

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
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                        app.with_mut(|s| {
                            s.go_back();
                        });
                    });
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
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().weight(1.0));
                    spacer().modifier(Modifier::new().width(Dp(36.0)));
                });
            hline(p.divider);

            let _ = lazy_column()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .scrollbar_behavior(ScrollBarBehavior::Hidden)
                .modifier(Modifier::new().fill_max_width().weight(1.0))
                .content_padding(EDGE)
                .item_spacing(SPACE_16)
                .item(move || match tab {
                    SettingsTab::Index => {
                        column()
                            .modifier(Modifier::new().fill_max_width())
                            .children(move || {
                                grouped_list(p).children(move || {
                                    let (theme, lang) =
                                        app.with(|s| (s.prefs.theme, s.prefs.language));
                                    list_row("Profile".into(), true, false, true, p, scale)
                                        .leading_svg(icons::USER)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Profile))
                                            })
                                        });
                                    list_row("Appearance".into(), true, false, true, p, scale)
                                        .leading_svg(icons::SUN)
                                        .trailing_text(
                                            match theme {
                                                ThemeMode::System => "System",
                                                ThemeMode::Light => "Light",
                                                ThemeMode::Dark => "Dark",
                                            }
                                            .into(),
                                        )
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Appearance))
                                            })
                                        });
                                    list_row("Notifications".into(), true, false, true, p, scale)
                                        .leading_svg(icons::BELL)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(
                                                    SettingsTab::Notifications,
                                                ))
                                            })
                                        });
                                    list_row("Language".into(), true, false, true, p, scale)
                                        .leading_svg(icons::LANGUAGES)
                                        .trailing_text(lang.label().into())
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Language))
                                            })
                                        });
                                    list_row("Editor".into(), true, false, false, p, scale)
                                        .leading_svg(icons::TYPE_ICON)
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Editor))
                                            })
                                        });
                                });
                                spacer().modifier(Modifier::new().height(SPACE_16));
                                grouped_list(p).children(move || {
                                    let ai_enabled = app.with(|s| s.prefs.assistant_enabled);
                                    list_row("Assistant".into(), true, false, true, p, scale)
                                        .subtitle("Optional, off by default".into())
                                        .leading_svg(icons::SPARKLES)
                                        .trailing_text(if ai_enabled { "On" } else { "Off" }.into())
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::Assistant))
                                            })
                                        });
                                    list_row(
                                        "Privacy & security".into(),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                    )
                                    .leading_svg(icons::SHIELD)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.navigate(Route::Settings(SettingsTab::Privacy))
                                        })
                                    });
                                    list_row(
                                        "Storage & backup".into(),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                    )
                                    .leading_svg(icons::DATABASE)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.navigate(Route::Settings(SettingsTab::Vault))
                                        })
                                    });
                                    list_row(
                                        "Component Gallery".into(),
                                        true,
                                        false,
                                        true,
                                        p,
                                        scale,
                                    )
                                    .subtitle("Design system inspector".into())
                                    .leading_svg(icons::PALETTE)
                                    .on_click(move || app.with_mut(|s| s.show_gallery = true));
                                    list_row("About".into(), true, false, false, p, scale)
                                        .leading_svg(icons::INFO)
                                        .trailing_text("4.0".into())
                                        .on_click(move || {
                                            app.with_mut(|s| {
                                                s.navigate(Route::Settings(SettingsTab::About))
                                            })
                                        });
                                });
                            });
                    }
                    SettingsTab::Appearance => {
                        grouped_list(p).children(move || {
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
                                        txt(lbl.into(), FS_BODY, 400, p.text, scale)
                                            .family("Inter")
                                            .single_line(true);
                                        spacer().modifier(Modifier::new().weight(1.0));
                                        radio_dot(theme == m, p).on_click(move || {
                                            app.with_mut(|s| {
                                                s.prefs.theme = m;
                                                s.persist_prefs();
                                            })
                                        });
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
                            txt("Display name".into(), FS_SECTION, 500, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            clean_input(
                                dn,
                                "Your name".into(),
                                false,
                                true,
                                false,
                                FS_BODY,
                                p,
                                scale,
                            )
                            .family("Inter")
                            .on_change(move |v: String| {
                                app.with_mut(|s| {
                                    s.prefs.profile.display_name = v.clone();
                                    s.persist_prefs();
                                });
                                v
                            });
                            spacer().modifier(Modifier::new().height(SPACE_16));
                            txt(
                                "Workspace name".into(),
                                FS_SECTION,
                                500,
                                p.text_muted,
                                scale,
                            )
                            .family("Inter")
                            .single_line(true);
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            clean_input(
                                wn,
                                "Personal".into(),
                                false,
                                true,
                                false,
                                FS_BODY,
                                p,
                                scale,
                            )
                            .family("Inter")
                            .on_change(move |v: String| {
                                app.with_mut(|s| {
                                    s.prefs.profile.workspace_name = v.clone();
                                    s.persist_prefs();
                                });
                                v
                            });
                        });
                    }
                    SettingsTab::Language => {
                        grouped_list(p).children(move || {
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
                                        txt(l.label().into(), FS_BODY, 400, p.text, scale)
                                            .family("Inter")
                                            .single_line(true);
                                        spacer().modifier(Modifier::new().weight(1.0));
                                        radio_dot(lang == l, p).on_click(move || {
                                            app.with_mut(|s| {
                                                s.prefs.language = l;
                                                s.persist_prefs();
                                            })
                                        });
                                    });
                                if idx + 1 < AppLanguage::ALL.len() {
                                    hline_inset(p.divider, EDGE);
                                }
                            }
                        });
                    }
                    SettingsTab::Assistant => {
                        grouped_list(p).children(move || {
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
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(true);
                                            txt(
                                                "Off by default; asks consent before every send"
                                                    .into(),
                                                FS_CAPTION,
                                                400,
                                                p.text_muted,
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(true);
                                        },
                                    );
                                    toggle_switch(ai_enabled, p).on_toggle(move |v: bool| {
                                        app.with_mut(|s| {
                                            s.prefs.assistant_enabled = v;
                                            s.persist_prefs();
                                        })
                                    });
                                });
                        });
                    }
                    SettingsTab::Privacy => {
                        grouped_list(p).children(move || {
                            list_row("Cloud backup".into(), false, false, true, p, scale)
                                .subtitle("Disabled (allowBackup=false)".into())
                                .leading_svg(icons::SHIELD)
                                .trailing_text("Off".into());
                            list_row("Key storage".into(), false, false, false, p, scale)
                                .subtitle(crate::platform::android::secure_storage_status().into())
                                .leading_svg(icons::LOCK);
                        });
                    }
                    SettingsTab::Vault => {
                        column().children(move || {
                            primary_button("Create local backup".into(), true, p, scale)
                                .on_click(move || app.with_mut(|s| s.export_backup_to_disk()));
                            spacer().modifier(Modifier::new().height(SPACE_12));
                            grouped_list(p).children(move || {
                                list_row("Vault manager".into(), true, false, true, p, scale)
                                    .leading_svg(icons::FOLDER_OPEN)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::VaultManager))
                                    });
                                list_row("Import & export".into(), true, false, false, p, scale)
                                    .leading_svg(icons::DOWNLOAD)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::ImportExport))
                                    });
                            });
                        });
                    }
                    SettingsTab::About => {
                        grouped_list(p).children(move || {
                            list_row("Meteon".into(), false, false, true, p, scale)
                                .subtitle("4.0.0 — Pure Rust Android Workspace".into())
                                .leading_svg(icons::INFO);
                            list_row("License".into(), false, false, false, p, scale)
                                .subtitle("Apache-2.0 · Icons: Lucide (ISC) · Fonts: OFL".into())
                                .leading_svg(icons::FILE_TEXT);
                        });
                    }
                    SettingsTab::Notifications | SettingsTab::Editor => {
                        grouped_list(p).children(move || {
                            list_row("Local reminders".into(), false, false, false, p, scale)
                                .subtitle(
                                    "Stored inside the vault (AlarmManager JNI pending)".into(),
                                )
                                .leading_svg(icons::BELL);
                        });
                    }
                });
        });

    if app.with(|s| s.help_sheet_open) {
        bottom_sheet(p, scale)
            .title("Offline help".into())
            .on_dismiss(move || app.with_mut(|s| s.help_sheet_open = false))
            .children(move || {
                grouped_list(p).children(move || {
                    list_row("Plain Markdown vault".into(), false, false, true, p, scale)
                        .subtitle("All notes stay on your device".into())
                        .leading_svg(icons::FILE_TEXT);
                    list_row("Backups".into(), false, false, false, p, scale)
                        .subtitle("Settings → Storage & backup".into())
                        .leading_svg(icons::DOWNLOAD);
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            });
    }
}
