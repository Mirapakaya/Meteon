//! S01 Splash, S02 Create Profile, S03 Use, S04 Tips, S05 Preparing.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::surface::{SurfaceStyle, surface},
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier, State, tessera};

#[tessera]
pub fn splash_screen(p: Palette) {
    surface()
        .modifier(Modifier::new().fill_max_size())
        .style(SurfaceStyle::Filled { color: p.page })
        .content_alignment(Alignment::Center)
        .child(move || {
            icon_vec(icons::METEON_MARK, Dp(96.0), p.text);
        });
}

#[tessera]
pub fn create_profile_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (name, err) = app.with(|s| {
        (
            s.prefs.profile.display_name.clone(),
            s.onboarding_name_error,
        )
    });
    let can_next = !name.trim().is_empty();

    column()
        .modifier(
            Modifier::new()
                .fill_max_size()
                .padding_symmetric(EDGE, SPACE_16),
        )
        .children(move || {
            icon_circle(
                icons::CHEVRON_LEFT,
                Dp(36.0),
                p.pill,
                p.text,
                "Back".into(),
                Some(tessera_ui::Callback::new(move || {
                    app.with_mut(|s| s.onboarding_step = 0);
                })),
            );
            spacer().modifier(Modifier::new().height(SPACE_20));
            txt(
                "Create your profile".into(),
                FS_TITLE,
                700,
                p.text,
                Some("Inter"),
                Some(false),
                scale,
            );
            spacer().modifier(Modifier::new().height(SPACE_24));
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::Center)
                .children(move || {
                    column()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            surface()
                                .modifier(Modifier::new().size(Dp(88.0), Dp(88.0)))
                                .style(SurfaceStyle::FilledOutlined {
                                    fill_color: p.pill,
                                    border_color: p.divider,
                                    border_width: Dp(1.0),
                                })
                                .shape(Shape::rounded_rectangle(RADIUS_PILL))
                                .content_alignment(Alignment::Center)
                                .child(move || {
                                    icon_vec(icons::SMILE, Dp(36.0), p.text_muted);
                                });
                            spacer().modifier(Modifier::new().height(SPACE_8));
                            txt(
                                "Upload photo (optional)".into(),
                                FS_SECTION,
                                400,
                                p.text_muted,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        });
                });
            spacer().modifier(Modifier::new().height(SPACE_24));
            txt(
                "Enter your name".into(),
                FS_SECTION,
                500,
                p.text_muted,
                Some("Inter"),
                Some(true),
                scale,
            );
            spacer().modifier(Modifier::new().height(SPACE_6));
            clean_input(
                name.clone(),
                "Your name...".into(),
                false,
                true,
                false,
                FS_BODY,
                Some("Inter"),
                p,
                scale,
                Some(tessera_ui::CallbackWith::new(move |v: String| {
                    app.with_mut(|s| {
                        s.prefs.profile.display_name = v.clone();
                        s.onboarding_name_error = false;
                    });
                    v
                })),
            );
            if err {
                spacer().modifier(Modifier::new().height(SPACE_6));
                txt(
                    "Name must not be empty".into(),
                    FS_CAPTION,
                    500,
                    p.danger,
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            }
            spacer().modifier(Modifier::new().weight(1.0));
            primary_button(
                "Next".into(),
                can_next,
                p,
                scale,
                Some(tessera_ui::Callback::new(move || {
                    app.with_mut(|s| {
                        if s.prefs.profile.display_name.trim().is_empty() {
                            s.onboarding_name_error = true;
                        } else {
                            s.persist_prefs();
                            s.onboarding_step = 2;
                        }
                    });
                })),
            );
        });
}

#[tessera]
pub fn use_case_screen(app: State<AppState>, p: Palette, scale: f32) {
    let selected = app.with(|s| s.onboarding_use_case);
    let options: [(usize, &'static str, &'static str, &'static [u8]); 3] = [
        (
            0,
            "For work",
            "Organize projects, notes, and docs locally",
            icons::BRIEFCASE,
        ),
        (
            1,
            "For personal life",
            "Write better, plan days, stay organized",
            icons::HOME,
        ),
        (
            2,
            "For school",
            "Keep notes, research, and tasks together",
            icons::GRADUATION_CAP,
        ),
    ];

    column()
        .modifier(
            Modifier::new()
                .fill_max_size()
                .padding_symmetric(EDGE, SPACE_16),
        )
        .children(move || {
            icon_circle(
                icons::CHEVRON_LEFT,
                Dp(36.0),
                p.pill,
                p.text,
                "Back".into(),
                Some(tessera_ui::Callback::new(move || {
                    app.with_mut(|s| s.onboarding_step = 1);
                })),
            );
            spacer().modifier(Modifier::new().height(SPACE_16));
            progress_bar(0.45, p);
            spacer().modifier(Modifier::new().height(SPACE_20));
            txt(
                "How do you want to use Meteon?".into(),
                FS_H1,
                700,
                p.text,
                Some("Inter"),
                Some(false),
                scale,
            );
            spacer().modifier(Modifier::new().height(SPACE_16));
            for (idx, title, desc, svg) in options {
                let is_sel = selected == idx;
                surface()
                    .modifier(Modifier::new().fill_max_width())
                    .style(SurfaceStyle::FilledOutlined {
                        fill_color: if is_sel { p.accent_soft } else { p.card },
                        border_color: if is_sel { p.accent } else { p.divider },
                        border_width: if is_sel { Dp(1.5) } else { Dp(1.0) },
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_12))
                    .on_click(move || app.with_mut(|s| s.onboarding_use_case = idx))
                    .child(move || {
                        row()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                surface()
                                    .modifier(Modifier::new().size(Dp(44.0), Dp(44.0)))
                                    .style(SurfaceStyle::Filled { color: p.pill })
                                    .shape(Shape::rounded_rectangle(RADIUS_12))
                                    .content_alignment(Alignment::Center)
                                    .child(move || icon_vec(svg, ICON_LG, p.text));
                                spacer().modifier(Modifier::new().width(SPACE_16));
                                column().modifier(Modifier::new().weight(1.0)).children(
                                    move || {
                                        txt(
                                            title.into(),
                                            FS_BODY,
                                            600,
                                            p.text,
                                            Some("Inter"),
                                            Some(true),
                                            scale,
                                        );
                                        spacer().modifier(Modifier::new().height(SPACE_2));
                                        txt(
                                            desc.into(),
                                            FS_SECTION,
                                            400,
                                            p.text_muted,
                                            Some("Inter"),
                                            Some(false),
                                            scale,
                                        );
                                    },
                                );
                            });
                    });
                spacer().modifier(Modifier::new().height(SPACE_12));
            }
            spacer().modifier(Modifier::new().weight(1.0));
            primary_button(
                "Next".into(),
                true,
                p,
                scale,
                Some(tessera_ui::Callback::new(move || {
                    app.with_mut(|s| s.onboarding_step = 3);
                })),
            );
        });
}

#[tessera]
pub fn tips_screen(app: State<AppState>, p: Palette, scale: f32) {
    column()
        .modifier(
            Modifier::new()
                .fill_max_size()
                .padding_symmetric(EDGE, SPACE_16),
        )
        .children(move || {
            progress_bar(0.85, p);
            spacer().modifier(Modifier::new().height(SPACE_24));
            txt("Your private workspace, offline".into(), FS_H1, 700, p.text, Some("Inter"), Some(false), scale);
            spacer().modifier(Modifier::new().height(SPACE_8));
            txt("Everything lives as plain Markdown files on your device. No account, no cloud required.".into(), FS_BODY, 400, p.text_muted, Some("Inter"), Some(false), scale);
            spacer().modifier(Modifier::new().height(SPACE_32));
            surface()
                .modifier(Modifier::new().fill_max_width().height(Dp(200.0)))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_16))
                .content_alignment(Alignment::Center)
                .child(move || {
                    column()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon_vec(icons::METEON_MARK, Dp(64.0), p.text);
                            spacer().modifier(Modifier::new().height(SPACE_16));
                            row().children(move || {
                                status_pill("Pages".into(), p, scale);
                                spacer().modifier(Modifier::new().width(SPACE_8));
                                status_pill("Databases".into(), p, scale);
                                spacer().modifier(Modifier::new().width(SPACE_8));
                                status_pill("Offline".into(), p, scale);
                            });
                        });
                });
            spacer().modifier(Modifier::new().weight(1.0));
            primary_button(
                "Get started".into(),
                true,
                p,
                scale,
                Some(tessera_ui::Callback::new(move || {
                    app.with_mut(|s| {
                        s.onboarding_complete = true;
                        s.onboarding_step = 0;
                        s.persist_prefs();
                    });
                })),
            );
        });
}

#[tessera]
pub fn preparing_overlay(p: Palette, scale: f32) {
    boxed()
        .modifier(Modifier::new().fill_max_size())
        .children(move || {
            surface()
                .modifier(Modifier::new().fill_max_size())
                .style(SurfaceStyle::Filled { color: p.scrim });
            surface()
                .modifier(Modifier::new().width(Dp(240.0)).align(Alignment::Center))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_16))
                .child(move || {
                    row()
                        .modifier(Modifier::new().padding_all(SPACE_20))
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .main_axis_alignment(MainAxisAlignment::Center)
                        .children(move || {
                            spinner_dot(p);
                            spacer().modifier(Modifier::new().width(SPACE_12));
                            txt(
                                "Getting ready…".into(),
                                FS_BODY,
                                500,
                                p.text,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        });
                });
        });
}
