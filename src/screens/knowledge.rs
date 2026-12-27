//! Phase 6 Knowledge screens:
//! - Spatial Canvas (positioned cards, orthogonal connectors, color, move/resize, duplicate, delete, strokes undo/redo)
//! - Mind Map (interactive branch tree, collapse/expand, add child, rename/color/delete subtree, export to Canvas)
//! - Link Graph (Global/Local radial layout, node/edge stats, backlinks, outlinks, orphans, broken links)
//! - Flashcards (SM-2 spaced repetition review mode with interval previews, deck filters, create/delete)
//! - Tags (workspace tag index, filter matching pages, rename/delete globally)
//! - PDF Notes (sidecar `.meteon/pdf-notes/` highlights, sticky notes, searchable extracted text; bitmap rasterizer not bundled)

use crate::app_state::AppState;
use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::{
    Route,
    canvas::{CanvasEdge, CanvasNode, HandwritingStroke, StrokePoint},
    clock::now_unix,
    flashcards::{Flashcard, ReviewRating, due_count, filter_cards, list_decks},
    graph::{build_graph, layout_nodes},
    mindmap::MindMapNode,
    pdf_notes::{PdfAnnotationDoc, PdfHighlight, PdfStickyNote},
};
use std::collections::BTreeMap;
use tessera_components::{
    alignment::{CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    flow_row::flow_row,
    md3::{
        lazy_list::lazy_column,
        scrollable::ScrollBarBehavior,
        surface::{SurfaceStyle, surface},
    },
    row::row,
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Color, Dp, Modifier, RenderSlot, State, tessera};

const SWATCH_HEXES: &[(&str, &str)] = &[
    ("Blue", "#2783DE"),
    ("Green", "#448361"),
    ("Amber", "#D9730D"),
    ("Red", "#E56458"),
    ("Yellow", "#FDE68A"),
    ("Slate", "#6B7280"),
];

fn srgb_chan_to_linear(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn hex_color(hex: &str, fallback: Color) -> Color {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return fallback;
    }
    let Ok(r) = u8::from_str_radix(&h[0..2], 16) else {
        return fallback;
    };
    let Ok(g) = u8::from_str_radix(&h[2..4], 16) else {
        return fallback;
    };
    let Ok(b) = u8::from_str_radix(&h[4..6], 16) else {
        return fallback;
    };
    Color::new(
        srgb_chan_to_linear(r),
        srgb_chan_to_linear(g),
        srgb_chan_to_linear(b),
        1.0,
    )
}

#[tessera]
fn place_at(x: f64, y: f64, child: Option<RenderSlot>) {
    column().modifier(Modifier::new()).children(move || {
        if y > 0.0 {
            spacer().modifier(Modifier::new().height(Dp(y)));
        }
        row().children(move || {
            if x > 0.0 {
                spacer().modifier(Modifier::new().width(Dp(x)));
            }
            if let Some(c) = child {
                c.render();
            }
        });
    });
}

#[tessera]
fn k_header(title: String, app: State<AppState>, p: Palette, scale: f32) {
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into()).on_click(move || {
                app.with_mut(|s| {
                    s.go_back();
                });
            });
            spacer().modifier(Modifier::new().width(SPACE_8));
            txt(title.clone(), FS_H1, 700, p.text, scale)
                .family("Inter")
                .single_line(true);
        });
}

#[tessera]
fn stat_pill(label: String, p: Palette, scale: f32) {
    surface()
        .style(SurfaceStyle::Filled { color: p.pill })
        .shape(Shape::rounded_rectangle(Dp(999.0)))
        .child(move || {
            let label = label.clone();
            row()
                .modifier(Modifier::new().padding_symmetric(SPACE_12, Dp(4.0)))
                .children(move || {
                    txt(label.clone(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                });
        });
}

// =============================================================================
// 1. SPATIAL CANVAS
// =============================================================================

#[allow(clippy::too_many_arguments)]
#[tessera]
fn canvas_card_widget(
    app: State<AppState>,
    node: CanvasNode,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    selected: bool,
    connect_src: String,
    p: Palette,
    scale: f32,
) {
    let x = ((node.x - pan_x) * zoom).max(0.0) as f64;
    let y = ((node.y - pan_y) * zoom).max(0.0) as f64;
    let w = (node.width * zoom).clamp(72.0, 340.0) as f64;
    let h = (node.height * zoom).clamp(48.0, 260.0) as f64;
    let strip = node
        .color
        .as_deref()
        .map(|hx| hex_color(hx, p.accent))
        .unwrap_or(if node.kind == "sticky" {
            hex_color("#D9730D", p.accent)
        } else {
            p.accent
        });
    let nid = node.id.clone();
    let label = if node.text.trim().is_empty() {
        "Empty note".to_string()
    } else {
        node.text.clone()
    };
    let is_connect_src = !connect_src.is_empty() && connect_src == node.id;
    let border = if is_connect_src || selected {
        p.accent
    } else {
        p.divider
    };
    let bw = if is_connect_src || selected {
        Dp(2.0)
    } else {
        Dp(1.0)
    };
    let fill = if node.kind == "sticky" && !p.is_dark {
        hex_color("#FFFBEB", p.page)
    } else {
        p.page
    };
    place_at(x, y).child(move || {
        let nid = nid.clone();
        let label = label.clone();
        let connect_src = connect_src.clone();
        surface()
            .modifier(Modifier::new().size(Dp(w), Dp(h)))
            .style(SurfaceStyle::FilledOutlined {
                fill_color: fill,
                border_color: border,
                border_width: bw,
            })
            .shape(Shape::rounded_rectangle(RADIUS_8))
            .on_click(move || {
                app.with_mut(|s| {
                    if !connect_src.is_empty() {
                        let src = connect_src.clone();
                        if src != nid {
                            s.canvas_connect(&src, &nid);
                        }
                        s.canvas_connect_from = None;
                    } else {
                        s.selected_canvas_node_id = Some(nid.clone());
                    }
                });
            })
            .child(move || {
                let label = label.clone();
                column()
                    .modifier(Modifier::new().fill_max_size())
                    .children(move || {
                        let label = label.clone();
                        row()
                            .modifier(
                                Modifier::new()
                                    .fill_max_width()
                                    .padding_symmetric(Dp(6.0), Dp(0.0)),
                            )
                            .children(move || {
                                surface()
                                    .modifier(Modifier::new().fill_max_width().height(Dp(3.0)))
                                    .style(SurfaceStyle::Filled { color: strip })
                                    .shape(Shape::rounded_rectangle(Dp(1.5)));
                            });
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_8))
                            .children(move || {
                                txt(label.clone(), FS_CAPTION, 500, p.text, scale)
                                    .family("Inter")
                                    .single_line(false);
                            });
                    });
            });
    });
}

#[tessera]
fn draw_orthogonal_edge(x1: f64, y1: f64, x2: f64, y2: f64, color: Color) {
    let mid_x = (x1 + x2) * 0.5;
    let t = 2.0_f64;
    let (h1x, h1w) = if mid_x >= x1 {
        (x1, (mid_x - x1).max(t))
    } else {
        (mid_x, (x1 - mid_x).max(t))
    };
    let (vy, vh) = if y2 >= y1 {
        (y1, (y2 - y1).max(t))
    } else {
        (y2, (y1 - y2).max(t))
    };
    let (h2x, h2w) = if x2 >= mid_x {
        (mid_x, (x2 - mid_x).max(t))
    } else {
        (x2, (mid_x - x2).max(t))
    };
    place_at(h1x.max(0.0), (y1 - 1.0).max(0.0)).child(move || {
        surface()
            .modifier(Modifier::new().size(Dp(h1w), Dp(t)))
            .style(SurfaceStyle::Filled { color });
    });
    place_at((mid_x - 1.0).max(0.0), vy.max(0.0)).child(move || {
        surface()
            .modifier(Modifier::new().size(Dp(t), Dp(vh)))
            .style(SurfaceStyle::Filled { color });
    });
    place_at(h2x.max(0.0), (y2 - 1.0).max(0.0)).child(move || {
        surface()
            .modifier(Modifier::new().size(Dp(h2w), Dp(t)))
            .style(SurfaceStyle::Filled { color });
    });
}

#[tessera]
pub fn canvas_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (doc, zoom, pan_x, pan_y, selected_id, connect_from) = app.with(|s| {
        (
            s.canvas_doc.clone(),
            s.canvas_zoom,
            s.canvas_pan_x,
            s.canvas_pan_y,
            s.selected_canvas_node_id.clone(),
            s.canvas_connect_from.clone(),
        )
    });
    let node_count = doc.nodes.len();
    let edge_count = doc.edges.len();
    let stroke_count = doc.strokes.len();
    let can_redo = !doc.redo_strokes.is_empty();
    let edges_for_board = doc.edges.clone();
    let nodes_for_board = doc.nodes.clone();
    let nodes_for_list = doc.nodes.clone();
    let edges_for_list = doc.edges.clone();
    let connect_hint = connect_from.is_some();

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("Canvas".into(), app, p, scale))
        .item(move || {
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    compact_pill_button("+ Card".into(), true, p, scale).on_click(move || {
                        app.with_mut(|s| s.canvas_add_node("text", "New card"));
                    });
                    compact_pill_button("+ Sticky".into(), false, p, scale).on_click(move || {
                        app.with_mut(|s| s.canvas_add_node("sticky", "Quick idea"));
                    });
                    compact_pill_button(
                        if connect_hint {
                            "Cancel link".into()
                        } else {
                            "Link".into()
                        },
                        connect_hint,
                        p,
                        scale,
                    )
                    .on_click(move || {
                        app.with_mut(|s| {
                            if s.canvas_connect_from.is_some() {
                                s.canvas_connect_from = None;
                            } else if let Some(first) = s.canvas_doc.nodes.first() {
                                s.canvas_connect_from = Some(first.id.clone());
                                s.toast = Some("Tap target card to link".into());
                            }
                        });
                    });
                    if stroke_count > 0 {
                        compact_pill_button("Undo ink".into(), false, p, scale).on_click(
                            move || {
                                app.with_mut(|s| {
                                    s.canvas_doc.undo_stroke();
                                    s.persist_meta();
                                });
                            },
                        );
                    }
                    if can_redo {
                        compact_pill_button("Redo ink".into(), false, p, scale).on_click(
                            move || {
                                app.with_mut(|s| {
                                    s.canvas_doc.redo_stroke();
                                    s.persist_meta();
                                });
                            },
                        );
                    }
                });
        })
        .item(move || {
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    stat_pill(format!("{node_count} cards"), p, scale);
                    stat_pill(format!("{edge_count} links"), p, scale);
                    if stroke_count > 0 {
                        stat_pill(format!("{stroke_count} strokes"), p, scale);
                    }
                    for z in [0.75_f32, 1.0, 1.25] {
                        let lbl = format!("{}%", (z * 100.0) as i32);
                        chip(lbl, (zoom - z).abs() < 0.01, p, scale).on_click(move || {
                            app.with_mut(|s| s.canvas_zoom = z);
                        });
                    }
                });
        })
        .item(move || {
            let nodes_b = nodes_for_board.clone();
            let edges_b = edges_for_board.clone();
            let sel = selected_id.clone();
            let conn = connect_from.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let nodes_b = nodes_b.clone();
                    let edges_b = edges_b.clone();
                    let sel = sel.clone();
                    let conn = conn.clone();
                    surface()
                        .modifier(Modifier::new().fill_max_width().height(Dp(340.0)))
                        .style(SurfaceStyle::FilledOutlined {
                            fill_color: p.card,
                            border_color: p.divider,
                            border_width: Dp(1.0),
                        })
                        .shape(Shape::rounded_rectangle(RADIUS_12))
                        .child(move || {
                            let nodes_b = nodes_b.clone();
                            let edges_b = edges_b.clone();
                            let sel = sel.clone();
                            let conn = conn.clone();
                            if nodes_b.is_empty() {
                                empty_state(
                                    icons::LAYOUT_GRID,
                                    "Blank canvas".into(),
                                    "Add a card or sticky note above.".into(),
                                    p,
                                    scale,
                                );
                            } else {
                                boxed().modifier(Modifier::new().fill_max_size()).children(
                                    move || {
                                        let map: BTreeMap<String, &CanvasNode> =
                                            nodes_b.iter().map(|n| (n.id.clone(), n)).collect();
                                        for e in &edges_b {
                                            if let (Some(a), Some(b)) =
                                                (map.get(&e.from_node), map.get(&e.to_node))
                                            {
                                                let x1 =
                                                    ((a.x + a.width * 0.5 - pan_x) * zoom) as f64;
                                                let y1 =
                                                    ((a.y + a.height * 0.5 - pan_y) * zoom) as f64;
                                                let x2 =
                                                    ((b.x + b.width * 0.5 - pan_x) * zoom) as f64;
                                                let y2 =
                                                    ((b.y + b.height * 0.5 - pan_y) * zoom) as f64;
                                                draw_orthogonal_edge(x1, y1, x2, y2, p.accent);
                                            }
                                        }
                                        for n in nodes_b.iter().cloned() {
                                            let is_sel = sel.as_deref() == Some(n.id.as_str());
                                            canvas_card_widget(
                                                app,
                                                n,
                                                zoom,
                                                pan_x,
                                                pan_y,
                                                is_sel,
                                                conn.clone().unwrap_or_default(),
                                                p,
                                                scale,
                                            );
                                        }
                                    },
                                );
                            }
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .children(move || {
                            compact_pill_button("Pan ←".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.canvas_pan_x = (s.canvas_pan_x - 60.0).max(0.0);
                                    });
                                },
                            );
                            compact_pill_button("Pan ↑".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.canvas_pan_y = (s.canvas_pan_y - 60.0).max(0.0);
                                    });
                                },
                            );
                            compact_pill_button("Pan ↓".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| s.canvas_pan_y += 60.0);
                                },
                            );
                            compact_pill_button("Pan →".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| s.canvas_pan_x += 60.0);
                                },
                            );
                            compact_pill_button("Reset".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.canvas_pan_x = 0.0;
                                        s.canvas_pan_y = 0.0;
                                        s.canvas_zoom = 1.0;
                                    });
                                },
                            );
                        });
                });
        })
        .item(move || {
            let nodes_l = nodes_for_list.clone();
            let edges_l = edges_for_list.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let nodes_l = nodes_l.clone();
                    let edges_l = edges_l.clone();
                    if !nodes_l.is_empty() {
                        txt(
                            "Cards (tap to edit or move)".into(),
                            FS_CAPTION,
                            600,
                            p.text_muted,
                            scale,
                        )
                        .family("Inter")
                        .single_line(true);
                        spacer().modifier(Modifier::new().height(Dp(4.0)));
                        let nodes_l_g = nodes_l.clone();
                        grouped_list(p).children(move || {
                            let nodes_l = nodes_l_g.clone();
                            let len = nodes_l.len();
                            for (i, n) in nodes_l.iter().cloned().enumerate() {
                                let nid = n.id.clone();
                                let title = if n.text.trim().is_empty() {
                                    "Empty note".to_string()
                                } else {
                                    n.text.clone()
                                };
                                let sub = format!(
                                    "{} · ({}, {}) · {}×{}",
                                    n.kind, n.x as i32, n.y as i32, n.width as i32, n.height as i32
                                );
                                list_row(title, true, false, i + 1 < len, p, scale)
                                    .subtitle(sub)
                                    .leading_svg(icons::LAYOUT_GRID)
                                    .on_click(move || {
                                        app.with_mut(|s| {
                                            s.selected_canvas_node_id = Some(nid.clone());
                                        });
                                    });
                            }
                        });
                    }
                    if !edges_l.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        txt("Connections".into(), FS_CAPTION, 600, p.text_muted, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().height(Dp(4.0)));
                        let title_map: BTreeMap<String, String> = nodes_l
                            .iter()
                            .map(|n| (n.id.clone(), n.text.clone()))
                            .collect();
                        grouped_list(p).children(move || {
                            let len = edges_l.len();
                            for (i, e) in edges_l.iter().cloned().enumerate() {
                                let from_lbl = title_map
                                    .get(&e.from_node)
                                    .cloned()
                                    .unwrap_or_else(|| "?".into());
                                let to_lbl = title_map
                                    .get(&e.to_node)
                                    .cloned()
                                    .unwrap_or_else(|| "?".into());
                                let eid = e.id.clone();
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .padding_symmetric(SPACE_12, SPACE_8),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        let from_lbl = from_lbl.clone();
                                        let to_lbl = to_lbl.clone();
                                        let eid = eid.clone();
                                        column().modifier(Modifier::new().weight(1.0)).children(
                                            move || {
                                                txt(
                                                    format!("{from_lbl} → {to_lbl}"),
                                                    FS_CAPTION,
                                                    500,
                                                    p.text,
                                                    scale,
                                                )
                                                .family("Inter")
                                                .single_line(true);
                                            },
                                        );
                                        ghost_icon(icons::TRASH_2, p.danger, "Remove link".into())
                                            .on_click(move || {
                                                app.with_mut(|s| {
                                                    s.canvas_doc.delete_edge(&eid);
                                                    s.persist_meta();
                                                });
                                            });
                                    });
                                if i + 1 < len {
                                    hline(p.divider);
                                }
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

#[tessera]
pub fn canvas_overlays(app: State<AppState>, p: Palette, scale: f32) {
    let node_opt = app.with(|s| {
        let id = s.selected_canvas_node_id.as_ref()?;
        s.canvas_doc.nodes.iter().find(|n| &n.id == id).cloned()
    });
    let Some(node) = node_opt else {
        return;
    };
    let nid = node.id.clone();
    let title_preview = if node.text.trim().is_empty() {
        "Canvas card".to_string()
    } else {
        node.text.clone()
    };
    bottom_sheet(p, scale)
        .title(title_preview)
        .on_dismiss(move || app.with_mut(|s| s.selected_canvas_node_id = None))
        .children(move || {
            let node = node.clone();
            let nid = nid.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let node = node.clone();
                    let nid = nid.clone();
                    let text_val = node.text.clone();
                    let nid_txt = nid.clone();
                    bare_input(text_val, "Card text…".into(), false, FS_BODY, 500, p, scale)
                        .family("Inter")
                        .sync_key(format!("canvas-card-{nid}"))
                        .single_line(false)
                        .on_change(move |v: String| {
                            app.with_mut(|s| {
                                s.canvas_doc.update_node_text(&nid_txt, &v);
                                s.persist_meta();
                            });
                            v
                        });
                    hline(p.divider);
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt("Color".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_6));
                    let nid_col = nid.clone();
                    let cur_col = node.color.clone();
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            for &(lbl, hx) in SWATCH_HEXES {
                                let nid_c = nid_col.clone();
                                let active = cur_col.as_deref() == Some(hx);
                                chip(lbl.into(), active, p, scale).on_click(move || {
                                    app.with_mut(|s| {
                                        s.canvas_doc.set_node_color(&nid_c, Some(hx.into()));
                                        s.persist_meta();
                                    });
                                });
                            }
                        });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt("Move & size".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_6));
                    let nid_mv = nid.clone();
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            for (lbl, dx, dy) in [
                                ("← Left", -24.0_f32, 0.0_f32),
                                ("→ Right", 24.0, 0.0),
                                ("↑ Up", 0.0, -24.0),
                                ("↓ Down", 0.0, 24.0),
                            ] {
                                let nid_m = nid_mv.clone();
                                compact_pill_button(lbl.into(), false, p, scale).on_click(
                                    move || {
                                        app.with_mut(|s| {
                                            s.canvas_doc.move_node(&nid_m, dx, dy);
                                            s.persist_meta();
                                        });
                                    },
                                );
                            }
                            let nid_w1 = nid_mv.clone();
                            compact_pill_button("W-".into(), false, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    if let Some(n) =
                                        s.canvas_doc.nodes.iter().find(|x| x.id == nid_w1)
                                    {
                                        let (w, h) = (n.width - 24.0, n.height);
                                        s.canvas_doc.resize_node(&nid_w1, w, h);
                                        s.persist_meta();
                                    }
                                });
                            });
                            let nid_w2 = nid_mv.clone();
                            compact_pill_button("W+".into(), false, p, scale).on_click(move || {
                                app.with_mut(|s| {
                                    if let Some(n) =
                                        s.canvas_doc.nodes.iter().find(|x| x.id == nid_w2)
                                    {
                                        let (w, h) = (n.width + 24.0, n.height);
                                        s.canvas_doc.resize_node(&nid_w2, w, h);
                                        s.persist_meta();
                                    }
                                });
                            });
                        });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    let nid_dup = nid.clone();
                    let nid_lnk = nid.clone();
                    let nid_del = nid.clone();
                    flow_row()
                        .item_spacing(SPACE_8)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            let nid_dup = nid_dup.clone();
                            let nid_lnk = nid_lnk.clone();
                            let nid_del = nid_del.clone();
                            compact_pill_button("Duplicate".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        if let Some(new_id) = s.canvas_doc.duplicate_node(&nid_dup)
                                        {
                                            s.selected_canvas_node_id = Some(new_id);
                                            s.persist_meta();
                                        }
                                    });
                                },
                            );
                            compact_pill_button("Link from here".into(), false, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.canvas_connect_from = Some(nid_lnk.clone());
                                        s.selected_canvas_node_id = None;
                                        s.toast = Some("Tap target card to connect".into());
                                    });
                                },
                            );
                            destructive_button("Delete card".into(), p, scale).on_click(
                                move || {
                                    app.with_mut(|s| {
                                        s.canvas_doc.delete_node(&nid_del);
                                        s.selected_canvas_node_id = None;
                                        s.persist_meta();
                                        s.toast = Some("Card deleted".into());
                                    });
                                },
                            );
                        });
                });
        });
}

// =============================================================================
// 2. MIND MAP
// =============================================================================

#[tessera]
fn mindmap_row_widget(
    app: State<AppState>,
    node: MindMapNode,
    depth: usize,
    has_kids: bool,
    selected: bool,
    p: Palette,
    scale: f32,
) {
    let dot_col = hex_color(&node.color, p.accent);
    let indent = (depth as f64 * 22.0).min(110.0);
    let nid_sel = node.id.clone();
    let nid_tog = node.id.clone();
    let text = node.text.clone();
    let is_collapsed = node.collapsed;
    row()
        .modifier(Modifier::new().fill_max_width())
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            let nid_sel = nid_sel.clone();
            let nid_tog = nid_tog.clone();
            let text = text.clone();
            if indent > 0.0 {
                spacer().modifier(Modifier::new().width(Dp(indent)));
                surface()
                    .modifier(Modifier::new().size(Dp(12.0), Dp(2.0)))
                    .style(SurfaceStyle::Filled { color: dot_col });
                spacer().modifier(Modifier::new().width(Dp(4.0)));
            }
            if has_kids {
                ghost_icon(
                    if is_collapsed {
                        icons::CHEVRON_RIGHT
                    } else {
                        icons::CHEVRON_DOWN
                    },
                    p.text_muted,
                    "Toggle branch".into(),
                )
                .on_click(move || {
                    app.with_mut(|s| s.mindmap_toggle_collapse(&nid_tog));
                });
            } else {
                spacer().modifier(Modifier::new().width(Dp(10.0)));
            }
            surface()
                .modifier(Modifier::new().weight(1.0))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: if selected { p.accent_soft } else { p.page },
                    border_color: if selected { p.accent } else { p.divider },
                    border_width: if selected { Dp(1.5) } else { Dp(1.0) },
                })
                .shape(Shape::rounded_rectangle(RADIUS_8))
                .on_click(move || {
                    app.with_mut(|s| s.selected_mindmap_node_id = Some(nid_sel.clone()));
                })
                .child(move || {
                    let text = text.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(SPACE_12, SPACE_8),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let text = text.clone();
                            surface()
                                .modifier(Modifier::new().size(Dp(10.0), Dp(10.0)))
                                .style(SurfaceStyle::Filled { color: dot_col })
                                .shape(Shape::rounded_rectangle(Dp(999.0)));
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .children(move || {
                                    txt(
                                        text.clone(),
                                        FS_SECTION,
                                        if depth == 0 { 700 } else { 500 },
                                        p.text,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                });
                        });
                });
        });
}

#[tessera]
pub fn mindmap_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (mm_opt, new_text, selected_id) = app.with(|s| {
        (
            s.mindmaps.first().cloned(),
            s.mindmap_new_text.clone(),
            s.selected_mindmap_node_id.clone(),
        )
    });
    let Some(mm) = mm_opt else {
        return;
    };
    let visible: Vec<(MindMapNode, usize, bool)> = mm
        .visible_nodes()
        .into_iter()
        .map(|n| (n.clone(), mm.depth_of(&n.id), mm.has_children(&n.id)))
        .collect();
    let total_nodes = mm.nodes.len();
    let vis_nodes = visible.len();

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("Mind map".into(), app, p, scale))
        .item(move || {
            let new_text = new_text.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let new_text = new_text.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let nt = new_text.clone();
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .children(move || {
                                    clean_input(
                                        nt.clone(),
                                        "New branch idea…".into(),
                                        false,
                                        true,
                                        false,
                                        FS_BODY,
                                        p,
                                        scale,
                                    )
                                    .family("Inter")
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| s.mindmap_new_text = v.clone());
                                            v
                                        },
                                    );
                                });
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            compact_pill_button("+ Child".into(), true, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| s.mindmap_add_child_from_draft());
                                },
                            );
                        });
                    spacer().modifier(Modifier::new().height(SPACE_8));
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            stat_pill(format!("{vis_nodes}/{total_nodes} nodes"), p, scale);
                            compact_pill_button("Export to Canvas".into(), false, p, scale)
                                .on_click(move || {
                                    app.with_mut(|s| s.mindmap_export_to_canvas());
                                });
                        });
                });
        })
        .item(move || {
            let visible = visible.clone();
            let sel = selected_id.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    for (node, depth, has_kids) in visible.iter().cloned() {
                        let is_sel = sel.as_deref() == Some(node.id.as_str());
                        mindmap_row_widget(app, node, depth, has_kids, is_sel, p, scale);
                        spacer().modifier(Modifier::new().height(SPACE_6));
                    }
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

#[tessera]
pub fn mindmap_overlays(app: State<AppState>, p: Palette, scale: f32) {
    let node_opt = app.with(|s| {
        let id = s.selected_mindmap_node_id.as_ref()?;
        s.mindmaps
            .first()?
            .nodes
            .iter()
            .find(|n| &n.id == id)
            .cloned()
    });
    let Some(node) = node_opt else {
        return;
    };
    let nid = node.id.clone();
    let is_root = node.parent_id.is_none();
    bottom_sheet(p, scale)
        .title(node.text.clone())
        .on_dismiss(move || app.with_mut(|s| s.selected_mindmap_node_id = None))
        .children(move || {
            let node = node.clone();
            let nid = nid.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let nid_rn = nid.clone();
                    bare_input(
                        node.text.clone(),
                        "Node label…".into(),
                        false,
                        FS_BODY,
                        500,
                        p,
                        scale,
                    )
                    .family("Inter")
                    .sync_key(format!("mm-node-{nid}"))
                    .single_line(true)
                    .on_change(move |v: String| {
                        app.with_mut(|s| {
                            if let Some(mm) = s.mindmaps.first_mut() {
                                mm.rename_node(&nid_rn, &v);
                                s.persist_meta();
                            }
                        });
                        v
                    });
                    hline(p.divider);
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt("Branch color".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(SPACE_6));
                    let nid_c = nid.clone();
                    let cur_c = node.color.clone();
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            for &(lbl, hx) in SWATCH_HEXES {
                                let nid_cc = nid_c.clone();
                                chip(lbl.into(), cur_c == hx, p, scale).on_click(move || {
                                    app.with_mut(|s| {
                                        if let Some(mm) = s.mindmaps.first_mut() {
                                            mm.set_node_color(&nid_cc, hx);
                                            s.persist_meta();
                                        }
                                    });
                                });
                            }
                        });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    let nid_tog = nid.clone();
                    let nid_del = nid.clone();
                    let collapsed = node.collapsed;
                    flow_row()
                        .item_spacing(SPACE_8)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            let nid_tog = nid_tog.clone();
                            let nid_del = nid_del.clone();
                            compact_pill_button(
                                if collapsed {
                                    "Expand".into()
                                } else {
                                    "Collapse".into()
                                },
                                false,
                                p,
                                scale,
                            )
                            .on_click(move || {
                                app.with_mut(|s| s.mindmap_toggle_collapse(&nid_tog));
                            });
                            if !is_root {
                                destructive_button("Delete branch".into(), p, scale).on_click(
                                    move || {
                                        app.with_mut(|s| {
                                            if let Some(mm) = s.mindmaps.first_mut() {
                                                mm.remove_subtree(&nid_del);
                                            }
                                            s.selected_mindmap_node_id = None;
                                            s.persist_meta();
                                            s.toast = Some("Branch deleted".into());
                                        });
                                    },
                                );
                            }
                        });
                });
        });
}

// =============================================================================
// 3. LINK GRAPH (Global / Local)
// =============================================================================

#[tessera]
pub fn graph_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (pages, docs, local_mode, center_opt) = app.with(|s| {
        (
            s.pages.clone(),
            s.docs.clone(),
            s.graph_local_mode,
            s.graph_center_page_id.clone(),
        )
    });
    let live_pages: Vec<_> = pages.iter().filter(|x| x.is_live()).cloned().collect();
    let graph = build_graph(&pages, &docs);
    let summary = graph.summarize(&pages);
    let active_center = center_opt
        .filter(|id| live_pages.iter().any(|p| &p.id == id))
        .or_else(|| live_pages.first().map(|p| p.id.clone()));

    let visible_ids: Vec<String> = if local_mode && let Some(ref cid) = active_center {
        graph.neighbors_of(cid).into_iter().collect()
    } else {
        live_pages.iter().map(|p| p.id.clone()).collect()
    };

    let board_w = 340.0_f32;
    let board_h = 260.0_f32;
    let positions = layout_nodes(&visible_ids, active_center.as_deref(), board_w, board_h);
    let title_map: BTreeMap<String, String> = live_pages
        .iter()
        .map(|pg| (pg.id.clone(), pg.display_title().to_string()))
        .collect();
    let visible_edges: Vec<_> = graph
        .edges
        .iter()
        .filter(|e| visible_ids.contains(&e.from) && visible_ids.contains(&e.to))
        .cloned()
        .collect();
    let broken_list = graph.broken_links.clone();
    let orphan_list = summary.orphans.clone();
    let degrees = summary.degrees.clone();
    let degrees_list = degrees.clone();
    let nc = summary.node_count;
    let ec = summary.edge_count;
    let oc = summary.orphans.len();
    let bc = broken_list.len();

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("Graph".into(), app, p, scale))
        .item(move || {
            flow_row()
                .item_spacing(SPACE_6)
                .line_spacing(SPACE_6)
                .children(move || {
                    chip("Global".into(), !local_mode, p, scale)
                        .on_click(move || app.with_mut(|s| s.graph_local_mode = false));
                    chip("Local".into(), local_mode, p, scale)
                        .on_click(move || app.with_mut(|s| s.graph_local_mode = true));
                    stat_pill(format!("{nc} nodes"), p, scale);
                    stat_pill(format!("{ec} edges"), p, scale);
                    stat_pill(format!("{oc} orphans"), p, scale);
                    if bc > 0 {
                        stat_pill(format!("{bc} broken"), p, scale);
                    }
                });
        })
        .item(move || {
            let pos = positions.clone();
            let v_edges = visible_edges.clone();
            let t_map = title_map.clone();
            let deg = degrees.clone();
            let v_ids = visible_ids.clone();
            let c_id = active_center.clone();
            surface()
                .modifier(Modifier::new().fill_max_width().height(Dp(board_h as f64)))
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_12))
                .child(move || {
                    let pos = pos.clone();
                    let v_edges = v_edges.clone();
                    let t_map = t_map.clone();
                    let deg = deg.clone();
                    let v_ids = v_ids.clone();
                    let c_id = c_id.clone();
                    if v_ids.is_empty() {
                        empty_state(
                            icons::GIT_BRANCH,
                            "No linked pages yet".into(),
                            "Use [[Page Title]] inside notes to connect them.".into(),
                            p,
                            scale,
                        );
                    } else {
                        boxed()
                            .modifier(Modifier::new().fill_max_size())
                            .children(move || {
                                for e in &v_edges {
                                    if let (Some(&(x1, y1)), Some(&(x2, y2))) =
                                        (pos.get(&e.from), pos.get(&e.to))
                                    {
                                        draw_orthogonal_edge(
                                            x1 as f64,
                                            y1 as f64,
                                            x2 as f64,
                                            y2 as f64,
                                            p.accent,
                                        );
                                    }
                                }
                                for id in &v_ids {
                                    if let Some(&(cx, cy)) = pos.get(id) {
                                        let (ind, outd) =
                                            deg.get(id).copied().unwrap_or((0, 0));
                                        let linked = ind + outd > 0;
                                        let is_center =
                                            c_id.as_deref() == Some(id.as_str());
                                        let lbl: String = t_map
                                            .get(id)
                                            .cloned()
                                            .unwrap_or_else(|| "Page".into())
                                            .chars()
                                            .take(12)
                                            .collect();
                                        let id_tap = id.clone();
                                        place_at(
                                            (cx - 56.0).max(6.0) as f64,
                                            (cy - 16.0).max(6.0) as f64,
                                        )
                                        .child(move || {
                                                let id_tap = id_tap.clone();
                                                let lbl = lbl.clone();
                                                surface()
                                                    .modifier(Modifier::new().size(Dp(112.0), Dp(32.0)))
                                                    .style(SurfaceStyle::FilledOutlined {
                                                        fill_color: if is_center {
                                                            p.accent
                                                        } else if linked {
                                                            p.page
                                                        } else {
                                                            p.pill
                                                        },
                                                        border_color: if linked {
                                                            p.accent
                                                        } else {
                                                            p.divider
                                                        },
                                                        border_width: Dp(1.0),
                                                    })
                                                    .shape(Shape::rounded_rectangle(Dp(16.0)))
                                                    .on_click(move || {
                                                        app.with_mut(|s| {
                                                            s.graph_center_page_id =
                                                                Some(id_tap.clone());
                                                        });
                                                    })
                                                    .child(move || {
                                                        let lbl = lbl.clone();
                                                        row()
                                                            .modifier(
                                                                Modifier::new()
                                                                    .fill_max_size()
                                                                    .padding_symmetric(
                                                                        SPACE_8,
                                                                        Dp(0.0),
                                                                    ),
                                                            )
                                                            .main_axis_alignment(MainAxisAlignment::Center)
                                                            .cross_axis_alignment(CrossAxisAlignment::Center)
                                                            .children(move || {
                                                                txt(
                                                                    lbl.clone(),
                                                                    FS_CAPTION,
                                                                    600,
                                                                    if is_center {
                                                                        Color::WHITE
                                                                    } else {
                                                                        p.text
                                                                    },
                                                                    scale,
                                                                )
                                                                .family("Inter")
                                                                .single_line(true);
                                                            });
                                                    });
                                            },
                                        );
                                    }
                                }
                            });
                    }
                });
        })
        .item(move || {
            let pages_list = live_pages.clone();
            let deg = degrees_list.clone();
            let broken = broken_list.clone();
            let orphans = orphan_list.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let pages_list = pages_list.clone();
                    let deg = deg.clone();
                    let broken = broken.clone();
                    let orphans = orphans.clone();
                    if !broken.is_empty() {
                        txt("Unresolved [[links]]".into(), FS_CAPTION, 600, p.danger, scale)
                            .family("Inter")
                            .single_line(true);
                        spacer().modifier(Modifier::new().height(Dp(4.0)));
                        grouped_list(p).children(move || {
                            let len = broken.len();
                            for (i, (_src, missing)) in broken.iter().cloned().enumerate() {
                                let miss_btn = missing.clone();
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .padding_symmetric(SPACE_12, SPACE_8),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        let missing = missing.clone();
                                        let miss_btn = miss_btn.clone();
                                        column().modifier(Modifier::new().weight(1.0)).children(move || { txt(
                                            format!("[[{missing}]]"),
                                            FS_SECTION,
                                            500,
                                            p.text,
                                            scale,
                                        )
                                        .family("Inter")
                                        .single_line(true); });
                                        text_action("Create".into(), p.accent, scale).on_click(
                                            move || {
                                                app.with_mut(|s| {
                                                    s.create_page(
                                                        &miss_btn,
                                                        None,
                                                        meteon_core::editor::BlockDoc::with_empty_paragraph(),
                                                    );
                                                });
                                            },
                                        );
                                    });
                                if i + 1 < len {
                                    hline(p.divider);
                                }
                            }
                        });
                        spacer().modifier(Modifier::new().height(SPACE_12));
                    }
                    txt("Pages & degree".into(), FS_CAPTION, 600, p.text_muted, scale)
                        .family("Inter")
                        .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(4.0)));
                    grouped_list(p).children(move || {
                        let len = pages_list.len();
                        for (i, pg) in pages_list.iter().cloned().enumerate() {
                            let (ind, outd) = deg.get(&pg.id).copied().unwrap_or((0, 0));
                            let is_orp = orphans.contains(&pg.id);
                            let sub = if is_orp {
                                "Orphan · 0 links".to_string()
                            } else {
                                format!("{ind} backlinks · {outd} outlinks")
                            };
                            let pid = pg.id.clone();
                            list_row(pg.display_title().to_string(), true, false, i + 1 < len, p, scale)
                                .subtitle(sub)
                                .leading_svg(icons::GIT_BRANCH)
                                .on_click(move || {
                                    app.with_mut(|s| s.navigate(Route::Page(pid.clone())));
                                });
                        }
                    });
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

// =============================================================================
// 4. FLASHCARDS (SM-2 Spaced Repetition)
// =============================================================================

#[tessera]
pub fn flashcards_screen(app: State<AppState>, p: Palette, scale: f32) {
    let now = now_unix();
    let (all_cards, deck_filter, review_open, revealed, new_deck, new_q, new_a) = app.with(|s| {
        (
            s.flashcards.clone(),
            s.flashcard_deck_filter.clone(),
            s.flashcard_review_open,
            s.review_revealed,
            s.flashcard_new_deck.clone(),
            s.flashcard_new_q.clone(),
            s.flashcard_new_a.clone(),
        )
    });
    let decks = list_decks(&all_cards);
    let filtered: Vec<Flashcard> = filter_cards(&all_cards, deck_filter.as_deref())
        .into_iter()
        .cloned()
        .collect();
    let has_any_cards = !all_cards.is_empty();
    let due_n = due_count(&all_cards, deck_filter.as_deref(), now);
    let active_card = filtered
        .iter()
        .find(|c| c.is_due(now))
        .or_else(|| filtered.first())
        .cloned();

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("Flashcards".into(), app, p, scale))
        .item(move || {
            let decks = decks.clone();
            let deck_filter = deck_filter.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let decks = decks.clone();
                    let deck_filter = deck_filter.clone();
                    flow_row()
                        .item_spacing(SPACE_6)
                        .line_spacing(SPACE_6)
                        .children(move || {
                            stat_pill(format!("Due now: {due_n}"), p, scale);
                            if has_any_cards {
                                compact_pill_button(
                                    if review_open {
                                        "Close review".into()
                                    } else {
                                        "Start review".into()
                                    },
                                    !review_open && due_n > 0,
                                    p,
                                    scale,
                                )
                                .on_click(move || {
                                    app.with_mut(|s| {
                                        s.flashcard_review_open = !s.flashcard_review_open;
                                        s.review_revealed = false;
                                    });
                                });
                            }
                        });
                    if !decks.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                chip("All".into(), deck_filter.is_none(), p, scale).on_click(
                                    move || app.with_mut(|s| s.flashcard_deck_filter = None),
                                );
                                for d in decks.iter().cloned() {
                                    let active = deck_filter.as_deref() == Some(d.as_str());
                                    let d_set = d.clone();
                                    chip(d, active, p, scale).on_click(move || {
                                        app.with_mut(|s| {
                                            s.flashcard_deck_filter = Some(d_set.clone());
                                            s.review_revealed = false;
                                        });
                                    });
                                }
                            });
                    }
                });
        })
        .item(move || {
            let active_card = active_card.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    if review_open && let Some(card) = active_card.clone() {
                        surface()
                            .modifier(Modifier::new().fill_max_width())
                            .style(SurfaceStyle::FilledOutlined {
                                fill_color: p.page,
                                border_color: p.accent,
                                border_width: Dp(1.5),
                            })
                            .shape(Shape::rounded_rectangle(RADIUS_12))
                            .child(move || {
                                let card = card.clone();
                                column()
                                    .modifier(
                                        Modifier::new().fill_max_width().padding_all(SPACE_16),
                                    )
                                    .children(move || {
                                        let card = card.clone();
                                        txt(
                                            format!("{} · ease {:.2}", card.deck, card.ease),
                                            FS_CAPTION,
                                            600,
                                            p.text_muted,
                                            scale,
                                        )
                                        .family("Inter")
                                        .single_line(true);
                                        spacer().modifier(Modifier::new().height(SPACE_12));
                                        txt(card.question.clone(), FS_H2, 700, p.text, scale)
                                            .family("Inter")
                                            .single_line(false);
                                        spacer().modifier(Modifier::new().height(SPACE_12));
                                        if revealed {
                                            hline(p.divider);
                                            spacer().modifier(Modifier::new().height(SPACE_12));
                                            txt(card.answer.clone(), FS_BODY, 500, p.text, scale)
                                                .family("Inter")
                                                .single_line(false);
                                            spacer().modifier(Modifier::new().height(SPACE_16));
                                            flow_row()
                                                .item_spacing(SPACE_6)
                                                .line_spacing(SPACE_6)
                                                .children(move || {
                                                    for &rating in ReviewRating::ALL {
                                                        let days =
                                                            card.next_interval_days(rating).0;
                                                        let lbl =
                                                            format!("{} · {days}d", rating.label());
                                                        compact_pill_button(
                                                            lbl,
                                                            rating == ReviewRating::Good,
                                                            p,
                                                            scale,
                                                        )
                                                        .on_click(move || {
                                                            app.with_mut(|s| {
                                                                s.review_active_card(rating);
                                                            });
                                                        });
                                                    }
                                                });
                                        } else {
                                            primary_button("Show answer".into(), true, p, scale)
                                                .on_click(move || {
                                                    app.with_mut(|s| s.review_revealed = true);
                                                });
                                        }
                                    });
                            });
                    }
                });
        })
        .item(move || {
            let new_deck = new_deck.clone();
            let new_q = new_q.clone();
            let new_a = new_a.clone();
            grouped_list(p).children(move || {
                let new_deck = new_deck.clone();
                let new_q = new_q.clone();
                let new_a = new_a.clone();
                column()
                    .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
                    .children(move || {
                        clean_input(
                            new_deck.clone(),
                            "Deck (default: General)…".into(),
                            false,
                            true,
                            false,
                            FS_SECTION,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.flashcard_new_deck = v.clone());
                            v
                        });
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        clean_input(
                            new_q.clone(),
                            "Question…".into(),
                            false,
                            true,
                            false,
                            FS_BODY,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.flashcard_new_q = v.clone());
                            v
                        });
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        clean_input(
                            new_a.clone(),
                            "Answer…".into(),
                            false,
                            true,
                            false,
                            FS_BODY,
                            p,
                            scale,
                        )
                        .family("Inter")
                        .on_change(move |v: String| {
                            app.with_mut(|s| s.flashcard_new_a = v.clone());
                            v
                        });
                        spacer().modifier(Modifier::new().height(SPACE_12));
                        primary_button("Add card".into(), true, p, scale).on_click(move || {
                            app.with_mut(|s| {
                                let d = s.flashcard_new_deck.clone();
                                let q = s.flashcard_new_q.clone();
                                let a = s.flashcard_new_a.clone();
                                s.add_flashcard(&d, &q, &a);
                            });
                        });
                    });
            });
        })
        .item(move || {
            let filtered = filtered.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    if filtered.is_empty() {
                        empty_state(
                            icons::LAYERS,
                            "No flashcards yet".into(),
                            "Add cards above to start spaced repetition.".into(),
                            p,
                            scale,
                        );
                    } else {
                        let filtered = filtered.clone();
                        grouped_list(p).children(move || {
                            let len = filtered.len();
                            for (i, c) in filtered.iter().cloned().enumerate() {
                                let cid = c.id.clone();
                                let status = if c.is_due(now) { "Due" } else { "Scheduled" };
                                let sub = format!("{} · {} · {}d", c.deck, status, c.interval_days);
                                row()
                                    .modifier(
                                        Modifier::new()
                                            .fill_max_width()
                                            .padding_symmetric(SPACE_12, SPACE_8),
                                    )
                                    .cross_axis_alignment(CrossAxisAlignment::Center)
                                    .children(move || {
                                        let cid = cid.clone();
                                        let q = c.question.clone();
                                        let sub = sub.clone();
                                        column().modifier(Modifier::new().weight(1.0)).children(
                                            move || {
                                                txt(q.clone(), FS_SECTION, 500, p.text, scale)
                                                    .family("Inter")
                                                    .single_line(true);
                                                txt(
                                                    sub.clone(),
                                                    FS_CAPTION,
                                                    400,
                                                    p.text_muted,
                                                    scale,
                                                )
                                                .family("Inter")
                                                .single_line(true);
                                            },
                                        );
                                        ghost_icon(icons::TRASH_2, p.danger, "Delete card".into())
                                            .on_click(move || {
                                                app.with_mut(|s| {
                                                    s.flashcards.retain(|x| x.id != cid);
                                                    s.persist_meta();
                                                });
                                            });
                                    });
                                if i + 1 < len {
                                    hline(p.divider);
                                }
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

// =============================================================================
// 5. TAGS (Global Index, Filter, Rename, Delete)
// =============================================================================

#[tessera]
pub fn tags_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (pages, query, selected_tag, rename_draft) = app.with(|s| {
        (
            s.pages.clone(),
            s.tag_query.clone(),
            s.selected_tag.clone(),
            s.tag_rename_draft.clone(),
        )
    });
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for pg in pages.iter().filter(|x| x.is_live()) {
        for t in &pg.tags {
            let clean = t.trim().to_string();
            if !clean.is_empty() {
                *counts.entry(clean).or_insert(0) += 1;
            }
        }
    }
    let ql = query.trim().to_lowercase();
    let tag_list: Vec<(String, usize)> = counts
        .into_iter()
        .filter(|(t, _)| ql.is_empty() || t.to_lowercase().contains(&ql))
        .collect();
    let matching_pages: Vec<_> = if let Some(ref st) = selected_tag {
        pages
            .iter()
            .filter(|pg| pg.is_live() && pg.tags.iter().any(|t| t == st))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("Tags".into(), app, p, scale))
        .item(move || {
            clean_input(
                query.clone(),
                "Search tags…".into(),
                false,
                true,
                false,
                FS_BODY,
                p,
                scale,
            )
            .family("Inter")
            .on_change(move |v: String| {
                app.with_mut(|s| s.tag_query = v.clone());
                v
            });
        })
        .item(move || {
            let tag_list = tag_list.clone();
            let sel = selected_tag.clone();
            let rename_draft = rename_draft.clone();
            let matching_pages = matching_pages.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let tag_list = tag_list.clone();
                    let sel = sel.clone();
                    let rename_draft = rename_draft.clone();
                    let matching_pages = matching_pages.clone();
                    if tag_list.is_empty() {
                        empty_state(
                            icons::TAGS,
                            "No tags found".into(),
                            "Add tags in page metadata to organize notes.".into(),
                            p,
                            scale,
                        );
                    } else {
                        let sel_chips = sel.clone();
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                for (t, cnt) in &tag_list {
                                    let active = sel_chips.as_deref() == Some(t.as_str());
                                    let lbl = format!("#{t} · {cnt}");
                                    let t_set = t.clone();
                                    chip(lbl, active, p, scale).on_click(move || {
                                        app.with_mut(|s| {
                                            s.tag_rename_draft = t_set.clone();
                                            s.selected_tag = Some(t_set.clone());
                                        });
                                    });
                                }
                            });
                    }
                    if let Some(ref active_tag) = sel {
                        spacer().modifier(Modifier::new().height(SPACE_16));
                        let at_rn = active_tag.clone();
                        let at_del = active_tag.clone();
                        grouped_list(p).children(move || {
                            let at_rn = at_rn.clone();
                            let at_del = at_del.clone();
                            let rename_draft = rename_draft.clone();
                            column()
                                .modifier(Modifier::new().fill_max_width().padding_all(SPACE_16))
                                .children(move || {
                                    txt(
                                        format!("Manage #{at_rn}"),
                                        FS_SHEET_TITLE,
                                        600,
                                        p.text,
                                        scale,
                                    )
                                    .family("Inter")
                                    .single_line(true);
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    clean_input(
                                        rename_draft.clone(),
                                        "New tag name…".into(),
                                        false,
                                        true,
                                        false,
                                        FS_BODY,
                                        p,
                                        scale,
                                    )
                                    .family("Inter")
                                    .on_change(
                                        move |v: String| {
                                            app.with_mut(|s| s.tag_rename_draft = v.clone());
                                            v
                                        },
                                    );
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    let at_rn = at_rn.clone();
                                    let at_del = at_del.clone();
                                    flow_row()
                                        .item_spacing(SPACE_8)
                                        .line_spacing(SPACE_6)
                                        .children(move || {
                                            let at_rn = at_rn.clone();
                                            let at_del = at_del.clone();
                                            compact_pill_button("Rename".into(), true, p, scale)
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        let n = s.tag_rename_draft.clone();
                                                        s.rename_tag_cmd(&at_rn, &n);
                                                    });
                                                });
                                            destructive_button("Delete tag".into(), p, scale)
                                                .on_click(move || {
                                                    app.with_mut(|s| s.delete_tag_cmd(&at_del));
                                                });
                                        });
                                });
                        });
                        if !matching_pages.is_empty() {
                            spacer().modifier(Modifier::new().height(SPACE_12));
                            txt("Tagged pages".into(), FS_CAPTION, 600, p.text_muted, scale)
                                .family("Inter")
                                .single_line(true);
                            spacer().modifier(Modifier::new().height(Dp(4.0)));
                            grouped_list(p).children(move || {
                                let len = matching_pages.len();
                                for (i, pg) in matching_pages.iter().cloned().enumerate() {
                                    let pid = pg.id.clone();
                                    list_row(
                                        pg.display_title().to_string(),
                                        true,
                                        false,
                                        i + 1 < len,
                                        p,
                                        scale,
                                    )
                                    .leading_svg(icons::FILE_TEXT)
                                    .on_click(move || {
                                        app.with_mut(|s| s.navigate(Route::Page(pid.clone())));
                                    });
                                }
                            });
                        }
                    }
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

// =============================================================================
// 6. PDF NOTES (Sidecar highlights, sticky notes, searchable extracted text)
// =============================================================================

#[tessera]
pub fn pdf_notes_screen(app: State<AppState>, p: Palette, scale: f32) {
    let (
        vault_dir,
        active_path,
        new_doc_name,
        query,
        hl_quote,
        hl_note,
        sticky_draft,
        page_text_draft,
    ) = app.with(|s| {
        (
            s.vault_dir.clone(),
            s.active_pdf_path.clone(),
            s.pdf_new_name.clone(),
            s.pdf_search_query.clone(),
            s.pdf_hl_quote.clone(),
            s.pdf_hl_note.clone(),
            s.pdf_sticky_draft.clone(),
            s.pdf_page_text_draft.clone(),
        )
    });
    let sidecars = PdfAnnotationDoc::list_sidecars(&vault_dir);
    let doc_opt = active_path
        .clone()
        .or_else(|| sidecars.first().cloned())
        .map(|rel| PdfAnnotationDoc::load(&vault_dir, &rel));
    let hits = doc_opt
        .as_ref()
        .map(|d| d.search_text(&query))
        .unwrap_or_default();
    let cur_rel_top = doc_opt.as_ref().map(|d| d.pdf_rel_path.clone());

    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_12)
        .item(move || k_header("PDF notes".into(), app, p, scale))
        .item(move || {
            surface()
                .modifier(Modifier::new().fill_max_width())
                .style(SurfaceStyle::FilledOutlined {
                    fill_color: p.card,
                    border_color: p.divider,
                    border_width: Dp(1.0),
                })
                .shape(Shape::rounded_rectangle(RADIUS_8))
                .child(move || {
                    row()
                        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            icon_vec(icons::INFO, ICON_SIZE, p.text_muted);
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            column().modifier(Modifier::new().weight(1.0)).children(move || { txt(
                                "Local sidecar annotations & text search. Bitmap PDF page rendering is not bundled yet.".into(),
                                FS_CAPTION,
                                400,
                                p.text_muted,
                                scale,
                            )
                            .family("Inter")
                            .single_line(false); });
                        });
                });
        })
        .item(move || {
            let new_doc_name = new_doc_name.clone();
            let sidecars = sidecars.clone();
            let cur_rel = cur_rel_top.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let new_doc_name = new_doc_name.clone();
                    let sidecars = sidecars.clone();
                    let cur_rel = cur_rel.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width())
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let new_doc_name = new_doc_name.clone();
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .children(move || {
                                    clean_input(
                                        new_doc_name.clone(),
                                        "Document path (e.g. Papers/Notes.pdf)…".into(),
                                        false,
                                        true,
                                        false,
                                        FS_BODY,
                                        p,
                                        scale,
                                    )
                                    .family("Inter")
                                    .on_change(move |v: String| {
                                        app.with_mut(|s| s.pdf_new_name = v.clone());
                                        v
                                    });
                                });
                            spacer().modifier(Modifier::new().width(SPACE_8));
                            compact_pill_button("+ Doc".into(), true, p, scale).on_click(
                                move || {
                                    app.with_mut(|s| s.pdf_create_or_open_from_draft());
                                },
                            );
                        });
                    if !sidecars.is_empty() {
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        flow_row()
                            .item_spacing(SPACE_6)
                            .line_spacing(SPACE_6)
                            .children(move || {
                                for rel in sidecars.iter().cloned() {
                                    let active = cur_rel.as_deref() == Some(rel.as_str());
                                    let rel_c = rel.clone();
                                    chip(rel, active, p, scale).on_click(move || {
                                        app.with_mut(|s| s.active_pdf_path = Some(rel_c.clone()));
                                    });
                                }
                            });
                    }
                });
        })
        .item(move || {
            let doc_opt = doc_opt.clone();
            let query = query.clone();
            let hits = hits.clone();
            let hl_quote = hl_quote.clone();
            let hl_note = hl_note.clone();
            let sticky_draft = sticky_draft.clone();
            let page_text_draft = page_text_draft.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    let Some(doc) = doc_opt.clone() else {
                        empty_state(
                            icons::FILE_TEXT,
                            "No PDF notes yet".into(),
                            "Add a document path above to save highlights and notes.".into(),
                            p,
                            scale,
                        );
                        return;
                    };
                    let rel = doc.pdf_rel_path.clone();
                    let rel_srch = rel.clone();
                    let rel_hl = rel.clone();
                    let rel_st = rel.clone();
                    let rel_pg = rel.clone();
                    let _ = rel_srch;
                    clean_input(
                        query.clone(),
                        "Search extracted text…".into(),
                        false,
                        true,
                        false,
                        FS_BODY,
                        p,
                        scale,
                    )
                    .family("Inter")
                    .on_change(move |v: String| {
                        app.with_mut(|s| s.pdf_search_query = v.clone());
                        v
                    });
                    if !hits.is_empty() {
                        let hits = hits.clone();
                        spacer().modifier(Modifier::new().height(SPACE_8));
                        grouped_list(p).children(move || {
                            let len = hits.len();
                            for (i, (pg_idx, snip)) in hits.iter().cloned().enumerate() {
                                list_row(format!("Page {}", pg_idx + 1), false, false, i + 1 < len, p, scale)
                                    .subtitle(snip)
                                    .leading_svg(icons::SEARCH);
                            }
                        });
                    }
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt(
                        format!("Highlights ({})", doc.highlights.len()),
                        FS_CAPTION,
                        600,
                        p.text_muted,
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(4.0)));
                    let doc_hls_outer = doc.highlights.clone();
                    let rel_hl_outer = rel_hl.clone();
                    let hl_quote_outer = hl_quote.clone();
                    let hl_note_outer = hl_note.clone();
                    grouped_list(p).children(move || {
                        let doc_hls = doc_hls_outer.clone();
                        let rel_hl = rel_hl_outer.clone();
                        let hl_quote = hl_quote_outer.clone();
                        let hl_note = hl_note_outer.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                            .children(move || {
                                let rel_hl = rel_hl.clone();
                                clean_input(
                                    hl_quote.clone(),
                                    "Highlighted quote…".into(),
                                    false,
                                    true,
                                    false,
                                    FS_SECTION,
                                    p,
                                    scale,
                                )
                                .family("Inter")
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.pdf_hl_quote = v.clone());
                                    v
                                });
                                spacer().modifier(Modifier::new().height(SPACE_6));
                                clean_input(
                                    hl_note.clone(),
                                    "Note (optional)…".into(),
                                    false,
                                    true,
                                    false,
                                    FS_SECTION,
                                    p,
                                    scale,
                                )
                                .family("Inter")
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.pdf_hl_note = v.clone());
                                    v
                                });
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                let rel_hl_btn = rel_hl.clone();
                                compact_pill_button("+ Highlight".into(), true, p, scale).on_click(
                                    move || {
                                        app.with_mut(|s| s.pdf_add_highlight(&rel_hl_btn));
                                    },
                                );
                                for h in doc_hls.iter().cloned() {
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    hline(p.divider);
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    let rel_del = rel_hl.clone();
                                    let hid = h.id.clone();
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let quote = h.quote.clone();
                                            let note = h.note.clone();
                                            let rel_del = rel_del.clone();
                                            let hid = hid.clone();
                                            column()
                                                .modifier(Modifier::new().weight(1.0))
                                                .children(move || {
                                                    let quote = quote.clone();
                                                    let note = note.clone();
                                                    txt(
                                                        format!("p.{} · {}", h.page_index + 1, quote),
                                                        FS_SECTION,
                                                        500,
                                                        p.text,
                                                        scale,
                                                    )
                                                    .family("Inter")
                                                    .single_line(false);
                                                    if !note.is_empty() {
                                                        txt(note, FS_CAPTION, 400, p.text_muted, scale)
                                                            .family("Inter")
                                                            .single_line(false);
                                                    }
                                                });
                                            ghost_icon(icons::TRASH_2, p.danger, "Delete".into())
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.pdf_delete_highlight(&rel_del, &hid);
                                                    });
                                                });
                                        });
                                }
                            });
                    });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt(
                        format!("Sticky notes ({})", doc.sticky_notes.len()),
                        FS_CAPTION,
                        600,
                        p.text_muted,
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(4.0)));
                    let doc_st_outer = doc.sticky_notes.clone();
                    let rel_st_outer = rel_st.clone();
                    let sticky_draft_outer = sticky_draft.clone();
                    grouped_list(p).children(move || {
                        let doc_st = doc_st_outer.clone();
                        let rel_st = rel_st_outer.clone();
                        let sticky_draft = sticky_draft_outer.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                            .children(move || {
                                let rel_st = rel_st.clone();
                                clean_input(
                                    sticky_draft.clone(),
                                    "Add sticky note…".into(),
                                    false,
                                    true,
                                    false,
                                    FS_SECTION,
                                    p,
                                    scale,
                                )
                                .family("Inter")
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.pdf_sticky_draft = v.clone());
                                    v
                                });
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                let rel_st_btn = rel_st.clone();
                                compact_pill_button("+ Sticky note".into(), false, p, scale)
                                    .on_click(move || {
                                        app.with_mut(|s| s.pdf_add_sticky(&rel_st_btn));
                                    });
                                for st in doc_st.iter().cloned() {
                                    spacer().modifier(Modifier::new().height(SPACE_8));
                                    hline(p.divider);
                                    spacer().modifier(Modifier::new().height(SPACE_6));
                                    let rel_del = rel_st.clone();
                                    let sid = st.id.clone();
                                    row()
                                        .modifier(Modifier::new().fill_max_width())
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let st_text = st.text.clone();
                                            let rel_del = rel_del.clone();
                                            let sid = sid.clone();
                                            column().modifier(Modifier::new().weight(1.0)).children(move || { txt(
                                                format!("p.{} · {}", st.page_index + 1, st_text),
                                                FS_SECTION,
                                                400,
                                                p.text,
                                                scale,
                                            )
                                            .family("Inter")
                                            .single_line(false); });
                                            ghost_icon(icons::TRASH_2, p.danger, "Delete".into())
                                                .on_click(move || {
                                                    app.with_mut(|s| {
                                                        s.pdf_delete_sticky(&rel_del, &sid);
                                                    });
                                                });
                                        });
                                }
                            });
                    });
                    spacer().modifier(Modifier::new().height(SPACE_12));
                    txt(
                        format!("Searchable page text ({} pages)", doc.extracted_pages.len()),
                        FS_CAPTION,
                        600,
                        p.text_muted,
                        scale,
                    )
                    .family("Inter")
                    .single_line(true);
                    spacer().modifier(Modifier::new().height(Dp(4.0)));
                    let rel_pg_outer = rel_pg.clone();
                    let page_text_draft_outer = page_text_draft.clone();
                    grouped_list(p).children(move || {
                        let rel_pg = rel_pg_outer.clone();
                        let page_text_draft = page_text_draft_outer.clone();
                        column()
                            .modifier(Modifier::new().fill_max_width().padding_all(SPACE_12))
                            .children(move || {
                                let rel_pg = rel_pg.clone();
                                clean_input(
                                    page_text_draft.clone(),
                                    "Paste extracted page text…".into(),
                                    false,
                                    false,
                                    false,
                                    FS_SECTION,
                                    p,
                                    scale,
                                )
                                .family("Inter")
                                .on_change(move |v: String| {
                                    app.with_mut(|s| s.pdf_page_text_draft = v.clone());
                                    v
                                });
                                spacer().modifier(Modifier::new().height(SPACE_8));
                                compact_pill_button("Save page text".into(), false, p, scale)
                                    .on_click(move || {
                                        app.with_mut(|s| s.pdf_add_page_text(&rel_pg));
                                    });
                            });
                    });
                    spacer().modifier(Modifier::new().height(Dp(24.0)));
                });
        });
}

// Keep unused imports quiet cleanly if strokes helper is added later
#[allow(dead_code)]
fn _touch_stroke_types(
    _: Option<(
        &CanvasEdge,
        &HandwritingStroke,
        &StrokePoint,
        &PdfHighlight,
        &PdfStickyNote,
    )>,
) {
}
