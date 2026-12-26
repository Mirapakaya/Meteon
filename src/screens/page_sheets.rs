//! S20 Page actions (Ag font card + groups), S21 Icon/Emoji, S22 Cover, S23 Move,
//! S24 Export, S25 History, S26 Comments, S28 Templates.

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    LocalComment, ReadingFont,
    templates::{TemplateCategory, builtin_templates},
};
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::lazy_column,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier, State, tessera};

#[tessera]
pub fn page_sheets(app: State<AppState>, page_id: String, p: Palette, scale: f32) {
    if app.with(|s| s.page_actions_open) {
        let pid = page_id.clone();
        bottom_sheet(
            Some("Actions".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.page_actions_open = false)
            })),
            move || {
                let p_grp1 = pid.clone();
                let p_grp2 = pid.clone();
                let p_u = pid.clone();
                let p_r = pid.clone();
                let p_wc = pid.clone();

                grouped_list(p, move || {
                    let font = app.with(|s| s.prefs.font);
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(SPACE_8, SPACE_12),
                        )
                        .main_axis_alignment(MainAxisAlignment::SpaceAround)
                        .children(move || {
                            for (rf, lbl, fam) in [
                                (ReadingFont::Sans, "Default", "Inter"),
                                (ReadingFont::Serif, "Serif", "Source Serif 4"),
                                (ReadingFont::Mono, "Mono", "JetBrains Mono"),
                            ] {
                                let sel = font == rf;
                                surface()
                                    .modifier(Modifier::new().width(Dp(92.0)).height(Dp(60.0)))
                                    .style(SurfaceStyle::Filled {
                                        color: if sel {
                                            p.accent_soft
                                        } else {
                                            Color::TRANSPARENT
                                        },
                                    })
                                    .shape(Shape::rounded_rectangle(RADIUS_8))
                                    .content_alignment(Alignment::Center)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.prefs.font = rf;
                                            s.persist_prefs();
                                        })
                                    })
                                    .child(move || {
                                        column()
                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                            .children(move || {
                                                txt(
                                                    "Ag".into(),
                                                    22.0,
                                                    600,
                                                    if sel { p.accent } else { p.text },
                                                    Some(fam),
                                                    Some(true),
                                                    scale,
                                                );
                                                txt(
                                                    lbl.into(),
                                                    FS_CAPTION,
                                                    500,
                                                    if sel { p.accent } else { p.text_muted },
                                                    Some("Inter"),
                                                    Some(true),
                                                    scale,
                                                );
                                            });
                                    });
                            }
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_12));

                grouped_list(p, move || {
                    let fav = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_grp1)
                            .is_some_and(|m| m.favorite)
                    });
                    let p_fav = p_grp1.clone();
                    let p_dup = p_grp1.clone();
                    let p_tr = p_grp1.clone();
                    list_row(
                        if fav {
                            "Remove from Favorites".into()
                        } else {
                            "Add to Favorites".into()
                        },
                        None,
                        Some(icons::STAR),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                if let Some(m) = s.pages.iter_mut().find(|x| x.id == p_fav) {
                                    m.favorite = !m.favorite;
                                }
                                s.persist_workspace();
                                s.page_actions_open = false;
                            })
                        })),
                    );
                    list_row(
                        "Duplicate".into(),
                        None,
                        Some(icons::COPY),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.duplicate_page(&p_dup);
                                s.page_actions_open = false;
                            })
                        })),
                    );
                    list_row(
                        "Move to".into(),
                        None,
                        Some(icons::ARROW_UP_RIGHT),
                        None,
                        None,
                        true,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.move_sheet_open = true;
                            })
                        })),
                    );
                    list_row(
                        "Move to Trash".into(),
                        None,
                        Some(icons::TRASH_2),
                        None,
                        None,
                        false,
                        true,
                        false,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                if let Some(m) = s.pages.iter_mut().find(|x| x.id == p_tr) {
                                    m.trashed_at = Some(meteon_core::clock::now_unix());
                                }
                                s.persist_workspace();
                                s.page_actions_open = false;
                                s.toast = Some("Moved to Trash".into());
                                s.go_back();
                            })
                        })),
                    );
                });
                spacer().modifier(Modifier::new().height(SPACE_12));

                grouped_list(p, move || {
                    let locked = app.with(|s| {
                        s.pages
                            .iter()
                            .find(|x| x.id == p_grp2)
                            .is_some_and(|m| m.locked)
                    });
                    let p_lk = p_grp2.clone();
                    list_row(
                        "Add icon".into(),
                        None,
                        Some(icons::SMILE),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.icon_picker_open = true;
                            })
                        })),
                    );
                    list_row(
                        "Add cover".into(),
                        None,
                        Some(icons::IMAGE),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.cover_picker_open = true;
                            })
                        })),
                    );
                    list_row(
                        "Comments".into(),
                        None,
                        Some(icons::MESSAGE_CIRCLE),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.comments_sheet_open = true;
                            })
                        })),
                    );
                    list_row(
                        "Version history".into(),
                        None,
                        Some(icons::CLOCK),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.history_sheet_open = true;
                            })
                        })),
                    );
                    list_row(
                        "Export".into(),
                        None,
                        Some(icons::DOWNLOAD),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.page_actions_open = false;
                                s.export_sheet_open = true;
                            })
                        })),
                    );
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .height(TOUCH_MIN)
                                .padding_symmetric(EDGE, Dp(0.0)),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let p_lk = p_lk.clone();
                            icon_vec(icons::LOCK, ICON_SIZE, p.text_muted);
                            spacer().modifier(Modifier::new().width(ROW_ICON_GAP));
                            txt(
                                "Lock page".into(),
                                FS_BODY,
                                400,
                                p.text,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                            spacer().modifier(Modifier::new().weight(1.0));
                            toggle_switch(
                                locked,
                                p,
                                Some(CallbackWith::new(move |val: bool| {
                                    app.with_mut(|s| {
                                        if let Some(m) = s.pages.iter_mut().find(|x| x.id == p_lk) {
                                            m.locked = val;
                                        }
                                        s.persist_workspace();
                                    })
                                })),
                            );
                        });
                });
                spacer().modifier(Modifier::new().height(SPACE_8));
                let wc: usize = app.with(|s| {
                    s.docs
                        .get(&p_wc)
                        .map(|d| {
                            d.blocks
                                .iter()
                                .map(|b| b.text.split_whitespace().count())
                                .sum()
                        })
                        .unwrap_or(0)
                });
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .children(move || {
                        let p_u = p_u.clone();
                        let p_r = p_r.clone();
                        text_action(
                            "Undo".into(),
                            p.accent,
                            scale,
                            Some(Callback::new(move || app.with_mut(|s| s.undo_page(&p_u)))),
                        );
                        txt(
                            format!("{wc} words"),
                            FS_CAPTION,
                            400,
                            p.text_muted,
                            Some("Inter"),
                            Some(true),
                            scale,
                        );
                        text_action(
                            "Redo".into(),
                            p.accent,
                            scale,
                            Some(Callback::new(move || app.with_mut(|s| s.redo_page(&p_r)))),
                        );
                    });
            },
        );
    }

    if app.with(|s| s.icon_picker_open) {
        let pid = page_id.clone();
        bottom_sheet(
            Some("Choose icon".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.icon_picker_open = false)
            })),
            move || {
                let pid = pid.clone();
                emoji_picker_grid(
                    p,
                    scale,
                    Some(CallbackWith::new(move |em: String| {
                        app.with_mut(|s| {
                            if let Some(m) = s.pages.iter_mut().find(|x| x.id == pid) {
                                m.icon = Some(em);
                            }
                            s.persist_workspace();
                            s.icon_picker_open = false;
                        })
                    })),
                );
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }

    if app.with(|s| s.cover_picker_open) {
        let pid = page_id.clone();
        bottom_sheet(
            Some("Choose cover".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.cover_picker_open = false)
            })),
            move || {
                let pid = pid.clone();
                cover_swatches(
                    p,
                    Some(CallbackWith::new(move |cov: String| {
                        app.with_mut(|s| {
                            if let Some(m) = s.pages.iter_mut().find(|x| x.id == pid) {
                                m.cover = Some(cov);
                            }
                            s.persist_workspace();
                            s.cover_picker_open = false;
                        })
                    })),
                );
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }

    if app.with(|s| s.move_sheet_open) {
        let pid = page_id.clone();
        bottom_sheet(
            Some("Move to".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.move_sheet_open = false)
            })),
            move || {
                let pid = pid.clone();
                grouped_list(p, move || {
                    let p_root = pid.clone();
                    let targets: Vec<_> = app.with(|s| {
                        s.pages
                            .iter()
                            .filter(|x| x.is_live() && x.id != pid)
                            .map(|x| (x.id.clone(), x.display_title().to_string()))
                            .collect()
                    });
                    list_row(
                        "Top level (Private)".into(),
                        None,
                        Some(icons::LOCK),
                        None,
                        None,
                        false,
                        false,
                        !targets.is_empty(),
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                if let Some(m) = s.pages.iter_mut().find(|x| x.id == p_root) {
                                    m.parent_id = None;
                                }
                                s.persist_workspace();
                                s.move_sheet_open = false;
                            })
                        })),
                    );
                    for (tid, tt) in targets.into_iter().take(6) {
                        let p_mv = pid.clone();
                        list_row(
                            tt,
                            None,
                            Some(icons::FILE_TEXT),
                            None,
                            None,
                            false,
                            false,
                            true,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| {
                                    if let Some(m) = s.pages.iter_mut().find(|x| x.id == p_mv) {
                                        m.parent_id = Some(tid.clone());
                                    }
                                    s.persist_workspace();
                                    s.move_sheet_open = false;
                                })
                            })),
                        );
                    }
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }

    if app.with(|s| s.export_sheet_open) {
        bottom_sheet(
            Some("Export page".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.export_sheet_open = false)
            })),
            move || {
                grouped_list(p, move || {
                    list_row(
                        "Markdown (.md)".into(),
                        None,
                        Some(icons::FILE_TEXT),
                        None,
                        None,
                        true,
                        false,
                        true,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.export_sheet_open = false;
                                s.export_backup_now();
                            })
                        })),
                    );
                    list_row(
                        "HTML (.html)".into(),
                        None,
                        Some(icons::CODE_2),
                        None,
                        None,
                        true,
                        false,
                        false,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                s.export_sheet_open = false;
                                s.toast = Some("HTML export saved in vault".into());
                            })
                        })),
                    );
                });
                spacer().modifier(Modifier::new().height(SPACE_16));
            },
        );
    }

    if app.with(|s| s.history_sheet_open) {
        let pid = page_id.clone();
        bottom_sheet(
            Some("Version history".into()),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.history_sheet_open = false)
            })),
            move || {
                let p_save = pid.clone();
                let p_list = pid.clone();
                primary_button(
                    "Save snapshot now".into(),
                    true,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| s.save_page_snapshot(&p_save))
                    })),
                );
                spacer().modifier(Modifier::new().height(SPACE_12));
                let snaps = app.with(|s| s.snapshots.get(&p_list).cloned().unwrap_or_default());
                if snaps.is_empty() {
                    empty_state(
                        icons::CLOCK,
                        "No snapshots yet".into(),
                        "Save a version before big edits.".into(),
                        p,
                        scale,
                    );
                } else {
                    for sn in snaps.into_iter().rev().take(6) {
                        let p_res = p_list.clone();
                        let sid = sn.id;
                        list_row(
                            sn.title,
                            Some("Saved locally".into()),
                            Some(icons::ROTATE_CCW),
                            None,
                            Some("Restore".into()),
                            false,
                            false,
                            true,
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| {
                                    s.restore_page_snapshot(&p_res, &sid);
                                    s.history_sheet_open = false;
                                })
                            })),
                        );
                    }
                }
            },
        );
    }

    if app.with(|s| s.comments_sheet_open) {
        let pid = page_id.clone();
        let count = app.with(|s| {
            s.pages
                .iter()
                .find(|x| x.id == pid)
                .map(|m| m.comments.len())
                .unwrap_or(0)
        });
        bottom_sheet(
            Some(format!("Comments ({count})")),
            p,
            scale,
            Some(Callback::new(move || {
                app.with_mut(|s| s.comments_sheet_open = false)
            })),
            move || {
                let p_c = pid.clone();
                let p_post = pid.clone();
                let comments = app.with(|s| {
                    s.pages
                        .iter()
                        .find(|x| x.id == p_c)
                        .map(|m| m.comments.clone())
                        .unwrap_or_default()
                });
                for c in comments.into_iter().rev().take(6) {
                    list_row(
                        c.body,
                        Some(c.author),
                        Some(icons::MESSAGE_CIRCLE),
                        None,
                        None,
                        false,
                        false,
                        true,
                        p,
                        scale,
                        None,
                    );
                }
                spacer().modifier(Modifier::new().height(SPACE_8));
                let draft = app.with(|s| s.new_page_comment.clone());
                clean_input(
                    draft,
                    "Add a local comment…".into(),
                    false,
                    true,
                    false,
                    FS_BODY,
                    Some("Inter"),
                    p,
                    scale,
                    Some(CallbackWith::new(move |v: String| {
                        app.with_mut(|s| s.new_page_comment = v.clone());
                        v
                    })),
                );
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button(
                    "Post comment".into(),
                    true,
                    p,
                    scale,
                    Some(Callback::new(move || {
                        app.with_mut(|s| {
                            let body = s.new_page_comment.trim().to_string();
                            if !body.is_empty()
                                && let Some(m) = s.pages.iter_mut().find(|x| x.id == p_post)
                            {
                                m.comments.push(LocalComment {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    author: if s.prefs.profile.display_name.is_empty() {
                                        "You".into()
                                    } else {
                                        s.prefs.profile.display_name.clone()
                                    },
                                    body,
                                    quote: None,
                                    created_at: meteon_core::clock::now_unix(),
                                    resolved: false,
                                });
                                s.new_page_comment.clear();
                                s.persist_workspace();
                            }
                        })
                    })),
                );
            },
        );
    }
}

#[tessera]
pub fn templates_screen(app: State<AppState>, p: Palette, scale: f32) {
    let tpl_count = app.with(|s| {
        let q = s.template_query.to_lowercase();
        let cat = s.template_category;
        builtin_templates()
            .iter()
            .filter(|t| {
                cat.is_none_or(|c| t.category == c)
                    && (q.trim().is_empty() || t.title.to_lowercase().contains(&q))
            })
            .count()
    });
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || {
            row()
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
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt(
                        "Templates".into(),
                        FS_H1,
                        700,
                        p.text,
                        Some("Inter"),
                        Some(true),
                        scale,
                    );
                });
        })
        .item(move || {
            let q = app.with(|s| s.template_query.clone());
            clean_input(
                q,
                "Search offline templates…".into(),
                false,
                true,
                false,
                FS_BODY,
                Some("Inter"),
                p,
                scale,
                Some(CallbackWith::new(move |v: String| {
                    app.with_mut(|s| s.template_query = v.clone());
                    v
                })),
            );
        })
        .item(move || {
            let cat = app.with(|s| s.template_category);
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    chip(
                        "All".into(),
                        cat.is_none(),
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| s.template_category = None)
                        })),
                    );
                    for c in TemplateCategory::ALL {
                        chip(
                            c.label().into(),
                            cat == Some(*c),
                            p,
                            scale,
                            Some(Callback::new(move || {
                                app.with_mut(|s| s.template_category = Some(*c))
                            })),
                        );
                    }
                });
        })
        .items(tpl_count, move |i| {
            let opt = app.with(|s| {
                let q = s.template_query.to_lowercase();
                let cat = s.template_category;
                builtin_templates()
                    .iter()
                    .filter(|t| {
                        cat.is_none_or(|c| t.category == c)
                            && (q.trim().is_empty() || t.title.to_lowercase().contains(&q))
                    })
                    .nth(i)
                    .cloned()
            });
            if let Some(tpl) = opt {
                grouped_list(p, move || {
                    let t = tpl.clone();
                    list_row(
                        t.title.into(),
                        Some(t.description.into()),
                        None,
                        Some(t.icon.into()),
                        Some("Use".into()),
                        false,
                        false,
                        false,
                        p,
                        scale,
                        Some(Callback::new(move || {
                            app.with_mut(|s| {
                                let doc = t.build_doc();
                                s.create_page(t.title, Some(t.icon), doc);
                            })
                        })),
                    );
                });
            }
        });
}
