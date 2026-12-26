//! Component gallery screen (reachable in debug/settings) verifying every custom primitive.

use crate::components::*;
use crate::design::icons;
use crate::design::tokens::*;
use meteon_core::Route;
use meteon_core::database::DatabaseViewKind;
use tessera_components::md3::scrollable::ScrollBarBehavior;
use tessera_components::{
    alignment::CrossAxisAlignment, column::column, md3::lazy_list::lazy_column, row::row,
    spacer::spacer,
};
use tessera_foundation::modifier::ModifierExt as _;
use tessera_ui::{Callback, Dp, Modifier, tessera};

#[tessera]
pub fn component_gallery_screen(p: Palette, scale: f32, on_back: Option<Callback>) {
    let _ = lazy_column()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .scrollbar_behavior(ScrollBarBehavior::Hidden)
        .modifier(Modifier::new().fill_max_size())
        .content_padding(EDGE)
        .item_spacing(SPACE_16)
        .item(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    ghost_icon(icons::CHEVRON_LEFT, p.text, "Back".into())
                        .on_click_optional(on_back);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    txt("Component Gallery".into(), FS_H1, 700, p.text, scale)
                        .family("Inter")
                        .single_line(true);
                });
        })
        .item(move || {
            column().children(move || {
                txt("Buttons".into(), FS_SECTION, 500, p.text_muted, scale)
                    .family("Inter")
                    .single_line(true);
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button("Primary button (44dp)".into(), true, p, scale);
                spacer().modifier(Modifier::new().height(SPACE_8));
                primary_button("Disabled primary".into(), false, p, scale);
                spacer().modifier(Modifier::new().height(SPACE_8));
                destructive_button("Destructive action".into(), p, scale);
                spacer().modifier(Modifier::new().height(SPACE_8));
                secondary_button("Secondary outlined".into(), p, scale);
            });
        })
        .item(move || {
            top_pills("M".into(), Route::Home, 2, p, scale);
        })
        .item(move || {
            floating_dock(p, scale);
        })
        .item(move || {
            grouped_list(p).children(move || {
                list_row("Standard row".into(), true, false, true, p, scale)
                    .subtitle("Icon x=16, label x=54".into())
                    .leading_svg(icons::FILE_TEXT)
                    .trailing_text("Value".into());
                list_row("Destructive row".into(), false, true, false, p, scale)
                    .leading_svg(icons::TRASH_2);
            });
        })
        .item(move || {
            row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .children(move || {
                    toggle_switch(true, p);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    toggle_switch(false, p);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    radio_dot(true, p);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    radio_dot(false, p);
                    spacer().modifier(Modifier::new().width(SPACE_12));
                    check_box(true, p);
                    spacer().modifier(Modifier::new().width(SPACE_8));
                    check_box(false, p);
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
            );
        })
        .item(move || {
            progress_bar(0.6, p);
        })
        .item(move || {
            layout_picker_grid(DatabaseViewKind::Table, p, scale);
        })
        .item(move || {
            row().children(move || {
                skeleton_line(0.8, Dp(14.0), p);
                spacer().modifier(Modifier::new().width(SPACE_8));
                spinner_dot(p);
            });
        });
}
