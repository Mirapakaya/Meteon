//! KeyboardToolbar, BlockMenuGrid, ColorGrid, EmojiPicker, IconPicker, CoverPicker, DatePicker, LayoutPicker.

use crate::components::primitives::{icon_vec, txt};
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::database::DatabaseViewKind;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::lazy_row,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, CallbackWith, Color, Dp, Modifier};

pub fn block_tile(
    label: String,
    svg: &'static [u8],
    p: Palette,
    scale: f32,
    on_click: Option<Callback>,
) {
    let mut s = surface()
        .modifier(Modifier::new().width(Dp(168.0)).height(Dp(44.0)))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_8))
        .content_alignment(Alignment::CenterStart);
    if let Some(cb) = on_click {
        s = s.on_click(move || cb.call());
    }
    let label = label.clone();
    s.child(move || {
        let label = label.clone();
        row()
            .modifier(Modifier::new().padding_symmetric(SPACE_12, Dp(0.0)))
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .children(move || {
                icon_vec(svg, Dp(18.0), p.text_muted);
                spacer().modifier(Modifier::new().width(SPACE_8));
                txt(
                    label.clone(),
                    FS_SECTION,
                    500,
                    p.text,
                    Some("Inter"),
                    Some(true),
                    scale,
                );
            });
    });
}

pub fn keyboard_toolbar(
    block_menu_open: bool,
    p: Palette,
    on_action: Option<CallbackWith<usize, ()>>,
    on_hide: Option<Callback>,
) {
    let items: [(&'static [u8], &'static str, usize); 12] = [
        (icons::SPARKLES, "Assistant", 0),
        (icons::PLUS, "Insert", 1),
        (icons::TYPE_ICON, "Format", 2),
        (icons::INDENT_DECREASE, "Outdent", 3),
        (icons::INDENT_INCREASE, "Indent", 4),
        (icons::MOVE_UP, "Move up", 5),
        (icons::MOVE_DOWN, "Move down", 6),
        (icons::IMAGE, "Media", 7),
        (icons::AT_SIGN, "Mention", 8),
        (icons::MESSAGE_CIRCLE, "Comment", 9),
        (icons::UNDO_2, "Undo", 10),
        (icons::REDO_2, "Redo", 11),
    ];

    surface()
        .modifier(Modifier::new().fill_max_width().height(Dp(48.0)))
        .style(SurfaceStyle::FilledOutlined {
            fill_color: p.card,
            border_color: p.divider,
            border_width: Dp(1.0),
        })
        .child(move || {
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_size()
                        .padding_symmetric(SPACE_8, Dp(0.0)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    lazy_row()
                        .modifier(Modifier::new().weight(1.0).fill_max_height())
                        .item_spacing(SPACE_4)
                        .items(items.len(), move |i| {
                            let (svg, lbl, code) = items[i];
                            let active = code == 1 && block_menu_open;
                            let disp_svg = if active { icons::X } else { svg };
                            let mut btn = surface()
                                .modifier(Modifier::new().size(Dp(38.0), Dp(36.0)))
                                .style(SurfaceStyle::Filled {
                                    color: if active {
                                        p.pill_active
                                    } else {
                                        Color::TRANSPARENT
                                    },
                                })
                                .shape(Shape::rounded_rectangle(RADIUS_8))
                                .content_alignment(Alignment::Center)
                                .accessibility_label(lbl);
                            if let Some(cb) = on_action {
                                btn = btn.on_click(move || cb.call(code));
                            }
                            btn.child(move || {
                                icon_vec(disp_svg, Dp(18.0), p.text);
                            });
                        });
                    surface()
                        .modifier(Modifier::new().width(Dp(1.0)).height(Dp(24.0)))
                        .style(SurfaceStyle::Filled { color: p.divider });
                    spacer().modifier(Modifier::new().width(SPACE_4));
                    let mut hide = surface()
                        .modifier(Modifier::new().size(Dp(38.0), Dp(36.0)))
                        .style(SurfaceStyle::Filled {
                            color: Color::TRANSPARENT,
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_8))
                        .content_alignment(Alignment::Center)
                        .accessibility_label("Hide keyboard");
                    if let Some(cb) = on_hide {
                        hide = hide.on_click(move || cb.call());
                    }
                    hide.child(move || {
                        icon_vec(icons::KEYBOARD_OFF, Dp(18.0), p.text_muted);
                    });
                });
        });
}

pub fn emoji_picker_grid(p: Palette, scale: f32, on_pick: Option<CallbackWith<String, ()>>) {
    let emojis = [
        "✦", "📄", "📝", "📚", "🎯", "✅", "💡", "🔥", "⭐", "🚀", "🎨", "🗂️", "📅", "🧠", "🧭",
        "📌", "🌱", "☕", "🎵", "📷", "🧪", "🛠️", "💬", "🔒",
    ];
    flow_row()
        .modifier(Modifier::new().fill_max_width())
        .item_spacing(SPACE_8)
        .line_spacing(SPACE_8)
        .children(move || {
            for em in emojis {
                let s = em.to_string();
                let mut cell = surface()
                    .modifier(Modifier::new().size(Dp(44.0), Dp(44.0)))
                    .style(SurfaceStyle::Filled { color: p.pill })
                    .shape(Shape::rounded_rectangle(RADIUS_8))
                    .content_alignment(Alignment::Center);
                if let Some(cb) = on_pick {
                    let s2 = s.clone();
                    cell = cell.on_click(move || cb.call(s2.clone()));
                }
                cell.child(move || {
                    txt(s.clone(), 22.0, 400, p.text, None, Some(true), scale);
                });
            }
        });
}

pub fn cover_swatches(p: Palette, on_pick: Option<CallbackWith<String, ()>>) {
    let swatches = [
        ("slate", Color::new(0.06, 0.08, 0.12, 1.0)),
        ("ocean", Color::new(0.04, 0.24, 0.56, 1.0)),
        ("forest", Color::new(0.05, 0.24, 0.14, 1.0)),
        ("sand", Color::new(0.75, 0.65, 0.52, 1.0)),
        ("berry", Color::new(0.40, 0.10, 0.24, 1.0)),
        ("amber", Color::new(0.76, 0.36, 0.05, 1.0)),
    ];
    flow_row()
        .modifier(Modifier::new().fill_max_width())
        .item_spacing(SPACE_8)
        .line_spacing(SPACE_8)
        .children(move || {
            for (id, color) in swatches {
                let mut tile = surface()
                    .modifier(Modifier::new().size(Dp(104.0), Dp(56.0)))
                    .style(SurfaceStyle::FilledOutlined {
                        fill_color: color,
                        border_color: p.divider,
                        border_width: Dp(1.0),
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_8));
                if let Some(cb) = on_pick {
                    let id = id.to_string();
                    tile = tile.on_click(move || cb.call(id.clone()));
                }
            }
        });
}

pub fn layout_picker_grid(
    current: DatabaseViewKind,
    p: Palette,
    scale: f32,
    on_pick: Option<CallbackWith<DatabaseViewKind, ()>>,
) {
    let layouts: [(DatabaseViewKind, &'static str, &'static [u8]); 11] = [
        (DatabaseViewKind::Table, "Table", icons::TABLE_2),
        (DatabaseViewKind::Board, "Board", icons::KANBAN),
        (
            DatabaseViewKind::Timeline,
            "Timeline",
            icons::SLIDERS_HORIZONTAL,
        ),
        (DatabaseViewKind::Calendar, "Calendar", icons::CALENDAR),
        (DatabaseViewKind::List, "List", icons::LAYOUT_LIST),
        (DatabaseViewKind::Gallery, "Gallery", icons::LAYOUT_GRID),
        (DatabaseViewKind::Chart, "Chart", icons::BAR_CHART_3),
        (DatabaseViewKind::Feed, "Feed", icons::LIST),
        (DatabaseViewKind::Map, "Map", icons::MAP_PIN),
        (DatabaseViewKind::Dashboard, "Dashboard", icons::PIE_CHART),
        (DatabaseViewKind::Form, "Form", icons::CHECK_SQUARE),
    ];
    flow_row()
        .modifier(Modifier::new().fill_max_width())
        .item_spacing(SPACE_8)
        .line_spacing(SPACE_8)
        .children(move || {
            for (layout, label, svg) in layouts {
                let sel = layout == current;
                let mut tile = surface()
                    .modifier(Modifier::new().size(Dp(106.0), Dp(72.0)))
                    .style(SurfaceStyle::FilledOutlined {
                        fill_color: if sel { p.accent_soft } else { p.card },
                        border_color: if sel { p.accent } else { p.divider },
                        border_width: if sel { Dp(1.5) } else { Dp(1.0) },
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_12))
                    .content_alignment(Alignment::Center);
                if let Some(cb) = on_pick {
                    tile = tile.on_click(move || cb.call(layout));
                }
                tile.child(move || {
                    column()
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .main_axis_alignment(MainAxisAlignment::Center)
                        .children(move || {
                            icon_vec(svg, ICON_SIZE, if sel { p.accent } else { p.text_muted });
                            spacer().modifier(Modifier::new().height(SPACE_6));
                            txt(
                                label.to_string(),
                                FS_CAPTION,
                                if sel { 600 } else { 500 },
                                if sel { p.accent } else { p.text },
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        });
                });
            }
        });
}

pub fn color_grid(p: Palette, scale: f32, on_pick: Option<CallbackWith<usize, ()>>) {
    let items: [(&'static str, Color); 6] = [
        ("Default", p.text),
        ("Gray", p.text_muted),
        ("Blue", p.accent),
        ("Green", p.success),
        ("Amber", p.warning),
        ("Red", p.danger),
    ];
    flow_row()
        .modifier(Modifier::new().fill_max_width())
        .item_spacing(SPACE_8)
        .line_spacing(SPACE_8)
        .children(move || {
            for (i, (label, color)) in items.iter().copied().enumerate() {
                let mut cell = surface()
                    .modifier(Modifier::new().height(Dp(34.0)))
                    .style(SurfaceStyle::FilledOutlined {
                        fill_color: p.card,
                        border_color: p.divider,
                        border_width: Dp(1.0),
                    })
                    .shape(Shape::rounded_rectangle(RADIUS_8))
                    .content_alignment(Alignment::Center);
                if let Some(cb) = on_pick {
                    cell = cell.on_click(move || cb.call(i));
                }
                cell.child(move || {
                    row()
                        .modifier(Modifier::new().padding_symmetric(SPACE_12, Dp(0.0)))
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            surface()
                                .modifier(Modifier::new().size(Dp(12.0), Dp(12.0)))
                                .style(SurfaceStyle::Filled { color })
                                .shape(Shape::rounded_rectangle(RADIUS_PILL));
                            spacer().modifier(Modifier::new().width(SPACE_6));
                            txt(
                                label.into(),
                                FS_CAPTION,
                                500,
                                p.text,
                                Some("Inter"),
                                Some(true),
                                scale,
                            );
                        });
                });
            }
        });
}

pub fn date_picker_grid(
    year: i32,
    month: u32,
    selected_iso: String,
    today_iso: String,
    p: Palette,
    scale: f32,
    on_prev: Option<Callback>,
    on_next: Option<Callback>,
    on_pick: Option<CallbackWith<String, ()>>,
) {
    let cells = meteon_core::clock::month_grid(year, month);
    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    let mut prev = surface()
                        .modifier(Modifier::new().size(Dp(32.0), Dp(32.0)))
                        .style(SurfaceStyle::Filled { color: p.pill })
                        .shape(Shape::rounded_rectangle(RADIUS_PILL))
                        .content_alignment(Alignment::Center);
                    if let Some(cb) = on_prev {
                        prev = prev.on_click(move || cb.call());
                    }
                    prev.child(move || icon_vec(icons::CHEVRON_LEFT, Dp(16.0), p.text));
                    txt(
                        format!("{year}-{month:02}"),
                        FS_SHEET_TITLE,
                        600,
                        p.text,
                        Some("Inter"),
                        Some(true),
                        scale,
                    );
                    let mut next = surface()
                        .modifier(Modifier::new().size(Dp(32.0), Dp(32.0)))
                        .style(SurfaceStyle::Filled { color: p.pill })
                        .shape(Shape::rounded_rectangle(RADIUS_PILL))
                        .content_alignment(Alignment::Center);
                    if let Some(cb) = on_next {
                        next = next.on_click(move || cb.call());
                    }
                    next.child(move || icon_vec(icons::CHEVRON_RIGHT, Dp(16.0), p.text));
                });
            spacer().modifier(Modifier::new().height(SPACE_8));
            row()
                .modifier(Modifier::new().fill_max_width())
                .main_axis_alignment(MainAxisAlignment::SpaceAround)
                .children(move || {
                    for d in ["M", "T", "W", "T", "F", "S", "S"] {
                        txt(
                            d.into(),
                            FS_CAPTION,
                            500,
                            p.text_muted,
                            Some("Inter"),
                            Some(true),
                            scale,
                        );
                    }
                });
            spacer().modifier(Modifier::new().height(SPACE_4));
            for week in cells.chunks(7) {
                let wk = week.to_vec();
                let sel = selected_iso.clone();
                let tod = today_iso.clone();
                row()
                    .modifier(Modifier::new().fill_max_width())
                    .main_axis_alignment(MainAxisAlignment::SpaceAround)
                    .children(move || {
                        for cell in &wk {
                            if let Some(iso) = cell.clone() {
                                let day_s = iso
                                    .split('-')
                                    .nth(2)
                                    .unwrap_or("")
                                    .trim_start_matches('0')
                                    .to_string();
                                let is_sel = iso == sel;
                                let is_today = iso == tod;
                                let mut b = surface()
                                    .modifier(Modifier::new().size(Dp(36.0), Dp(36.0)))
                                    .style(SurfaceStyle::Filled {
                                        color: if is_sel { p.accent } else { Color::TRANSPARENT },
                                    })
                                    .shape(Shape::rounded_rectangle(RADIUS_PILL))
                                    .content_alignment(Alignment::Center);
                                if let Some(cb) = on_pick {
                                    let iso2 = iso.clone();
                                    b = b.on_click(move || cb.call(iso2.clone()));
                                }
                                b.child(move || {
                                    let fg = if is_sel {
                                        p.on_accent
                                    } else if is_today {
                                        p.danger
                                    } else {
                                        p.text
                                    };
                                    txt(
                                        day_s.clone(),
                                        FS_SECTION,
                                        if is_sel || is_today { 600 } else { 400 },
                                        fg,
                                        Some("Inter"),
                                        Some(true),
                                        scale,
                                    );
                                });
                            } else {
                                spacer().modifier(Modifier::new().size(Dp(36.0), Dp(36.0)));
                            }
                        }
                    });
            }
        });
}
