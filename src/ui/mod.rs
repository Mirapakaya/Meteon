pub mod assistant;
pub mod databases;
pub mod extra_views;
pub mod home;
pub mod page;
pub mod settings;
pub mod shell;
pub mod workspace_views;

use crate::design::tokens::*;
use tessera_components::{
    alignment::CrossAxisAlignment,
    column::column,
    md3::{
        button::{ButtonVariant, button},
        divider::horizontal_divider,
        icon::icon,
        icon_button::icon_button,
        material_icons::outlined,
        surface::{SurfaceStyle, surface},
        text::text,
    },
    row::row,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Callback, Color, Dp, Modifier, RenderSlot, tessera};

#[tessera]
pub fn section_label(label: String, palette: Palette) {
    text(label)
        .size(TEXT_META)
        .color(palette.text_muted)
        .modifier(Modifier::new().padding_symmetric(Dp(4.0), Dp(4.0)));
}

#[tessera]
pub fn card_container(palette: Palette, child: Option<RenderSlot>) {
    let slot = child.unwrap_or_else(RenderSlot::empty);
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::Outlined {
            color: palette.border,
            width: Dp(1.0),
        })
        .shape(Shape::rounded_rectangle(RADIUS_CARD))
        .content_color(palette.text)
        .child(move || {
            surface()
                .modifier(Modifier::new().fill_max_width())
                .style(SurfaceStyle::Filled {
                    color: palette.surface,
                })
                .shape(Shape::rounded_rectangle(RADIUS_CARD))
                .child(move || {
                    slot.render();
                });
        });
}

#[tessera]
pub fn grouped_row(
    title: String,
    palette: Palette,
    subtitle: Option<String>,
    on_click: Option<Callback>,
    show_divider: Option<bool>,
) {
    let has_click = on_click.is_some();
    let show_divider = show_divider.unwrap_or(false);
    column()
        .modifier(Modifier::new().fill_max_width())
        .children(move || {
            let title = title.clone();
            let subtitle = subtitle.clone();
            surface()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .default_min_size(Dp(0.0), TOUCH_TARGET),
                )
                .style(SurfaceStyle::Filled {
                    color: Color::TRANSPARENT,
                })
                .enabled(has_click)
                .on_click(move || {
                    if let Some(c) = on_click {
                        c.call();
                    }
                })
                .child(move || {
                    let title = title.clone();
                    let subtitle = subtitle.clone();
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .padding_symmetric(SPACE_LG, SPACE_MD),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            let title = title.clone();
                            let subtitle = subtitle.clone();
                            column()
                                .modifier(Modifier::new().weight(1.0))
                                .children(move || {
                                    text(title.clone()).size(TEXT_UI).color(palette.text);
                                    if let Some(sub) = &subtitle {
                                        text(sub.clone()).size(TEXT_META).color(palette.text_muted);
                                    }
                                });
                            if has_click {
                                icon()
                                    .painter(outlined::CHEVRON_RIGHT_SVG)
                                    .size(Dp(18.0))
                                    .tint(palette.text_muted);
                            }
                        });
                });
            if show_divider {
                horizontal_divider()
                    .modifier(Modifier::new().fill_max_width())
                    .thickness(Dp(1.0))
                    .color(palette.border);
            }
        });
}

#[tessera]
pub fn empty_state(title: String, subtitle: String, palette: Palette) {
    column()
        .modifier(Modifier::new().fill_max_width().padding_all(SPACE_2XL))
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .children(move || {
            icon()
                .painter(outlined::DESCRIPTION_SVG)
                .size(Dp(28.0))
                .tint(palette.text_muted);
            text(title.clone()).size(TEXT_BODY).color(palette.text);
            text(subtitle.clone())
                .size(TEXT_SMALL)
                .color(palette.text_muted);
        });
}

#[tessera]
pub fn action_pill(label: String, active: bool, palette: Palette, on_click: Option<Callback>) {
    button()
        .variant(if active {
            ButtonVariant::Filled
        } else {
            ButtonVariant::Outlined
        })
        .color(if active {
            palette.elevated
        } else {
            palette.surface
        })
        .content_color(if active {
            palette.text
        } else {
            palette.text_muted
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .on_click(move || {
            if let Some(c) = on_click {
                c.call();
            }
        })
        .child(move || {
            text(label.clone()).size(TEXT_SMALL).single_line(true);
        });
}

#[tessera]
pub fn back_button(on_click: Option<Callback>) {
    icon_button()
        .icon(outlined::ARROW_BACK_SVG)
        .accessibility_label("Back")
        .on_click(move || {
            if let Some(c) = on_click {
                c.call();
            }
        });
}
