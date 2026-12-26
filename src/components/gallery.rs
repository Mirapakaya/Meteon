//! Component gallery screen (reachable in debug/settings) verifying every custom primitive.

use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::Route;
use meteon_core::database::DatabaseViewKind;
use tessera_components::{
    alignment::CrossAxisAlignment, column::column, md3::lazy_list::lazy_column, row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Callback, Dp, Modifier};

pub fn component_gallery_screen(p: Palette, scale: f32, on_back: Option<Callback>) {
    let _ = lazy_column()
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_16)
        .item(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into(), on_back);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt(
                        "Component Gallery".into(),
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
            column().children(move || {
                txt(
                    "Buttons".into(),
                    FS_SECTION,
                    500,
                    p.text_muted,
                    Some("Inter"),
                    Some(true),
                    scale,
                );
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button("Primary button (44dp)".into(), true, p, scale, None);
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button("Disabled primary".into(), false, p, scale, None);
                spacer().modifier(Modifier::new().height(SPACE_8));
                destructive_button("Destructive action".into(), p, scale, None);
                spacer().modifier(Modifier::new().height(SPACE_8));
                secondary_button("Secondary outlined".into(), p, scale, None);
            });
        })
        .item(move || {
            top_pills("M".into(), Route::Home, 2, p, scale, None, None, None, None);
        })
        .item(move || {
            floating_dock(p, scale, None, None, None);
        })
        .item(move || {
            grouped_list(p, move || {
                list_row(
                    "Standard row".into(),
                    Some("Icon x=16, label x=54".into()),
                    Some(icons::FILE_TEXT),
                    None,
                    Some("Value".into()),
                    true,
                    false,
                    true,
                    p,
                    scale,
                    None,
                );
                list_row(
                    "Destructive row".into(),
                    None,
                    Some(icons::TRASH_2),
                    None,
                    None,
                    false,
                    true,
                    false,
                    p,
                    scale,
                    None,
                );
            });
        })
        .item(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    toggle_switch(true, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    toggle_switch(false, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    radio_dot(true, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    radio_dot(false, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    check_box(true, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    check_box(false, p, None);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    status_pill("In progress".into(), p, scale);
                });
        })
        .item(move || {
            segmented_control(
                vec!["All".into(), "Unread".into(), "Archived".into()],
                0,
                p,
                scale,
                None,
            );
        })
        .item(move || {
            progress_bar(0.6, p);
        })
        .item(move || {
            layout_picker_grid(DatabaseViewKind::Table, p, scale, None);
        })
        .item(move || {
            row().children(move || {
                skeleton_line(0.8, Dp(14.0), p);
                spacer().modifier(Modifier::new().width(SPACE_8));
                spinner_dot(p);
            });
        });
}
