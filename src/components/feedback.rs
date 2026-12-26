//! EmptyState, Skeleton, ProgressBar, Spinner.

use crate::components::primitives::{icon_vec, txt};
use crate::design::tokens::*;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    column::column,
    md3::surface::{SurfaceStyle, surface},
    spacer::spacer,
};
use tessera_foundation::{modifier::ModifierExt as _, shape_def::Shape};
use tessera_ui::{Dp, Modifier};

pub fn empty_state(svg: &'static [u8], title: String, subtitle: String, p: Palette, scale: f32) {
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .padding_symmetric(SPACE_32, SPACE_32),
        )
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .main_axis_alignment(MainAxisAlignment::Center)
        .children(move || {
            icon_vec(svg, Dp(36.0), p.text_muted);
            spacer().modifier(Modifier::new().height(SPACE_12));
            txt(
                title.clone(),
                FS_H3,
                600,
                p.text,
                Some("Inter"),
                Some(true),
                scale,
            );
            spacer().modifier(Modifier::new().height(SPACE_4));
            txt(
                subtitle.clone(),
                FS_SECTION,
                400,
                p.text_muted,
                Some("Inter"),
                Some(false),
                scale,
            );
        });
}

pub fn skeleton_line(width_fraction: f32, height: Dp, p: Palette) {
    let w = Dp((320.0 * width_fraction.clamp(0.15, 1.0)) as f64);
    surface()
        .modifier(Modifier::new().size(w, height))
        .style(SurfaceStyle::Filled { color: p.pill })
        .shape(Shape::rounded_rectangle(RADIUS_8));
}

pub fn progress_bar(progress: f32, p: Palette) {
    let pct = progress.clamp(0.0, 1.0);
    surface()
        .modifier(Modifier::new().fill_max_width().height(Dp(4.0)))
        .style(SurfaceStyle::Filled { color: p.divider })
        .shape(Shape::rounded_rectangle(RADIUS_PILL))
        .content_alignment(Alignment::CenterStart)
        .child(move || {
            surface()
                .modifier(
                    Modifier::new()
                        .width(Dp((320.0 * pct) as f64))
                        .height(Dp(4.0)),
                )
                .style(SurfaceStyle::Filled { color: p.text })
                .shape(Shape::rounded_rectangle(RADIUS_PILL));
        });
}

pub fn spinner_dot(p: Palette) {
    surface()
        .modifier(Modifier::new().size(Dp(20.0), Dp(20.0)))
        .style(SurfaceStyle::Outlined {
            color: p.accent,
            width: Dp(2.5),
        })
        .shape(Shape::rounded_rectangle(RADIUS_PILL));
}
