mod ai_client;
mod ai_worker;
mod app;
mod app_state;
mod components;
mod design;
mod i18n;
mod motion;
mod platform;
pub mod res;
mod save_worker;
mod screens;

use tessera_components::fonts::{Font, Fonts};
use tessera_ui::EntryPoint;

const BUNDLED_FONTS: &[Font] = &[
    Font {
        asset: res::fonts::INTER_REGULAR_TTF,
        family: "Inter",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::INTER_MEDIUM_TTF,
        family: "Inter",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::INTER_SEMIBOLD_TTF,
        family: "Inter",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::INTER_BOLD_TTF,
        family: "Inter",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::SOURCESERIF4_REGULAR_TTF,
        family: "Source Serif 4",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::SOURCESERIF4_BOLD_TTF,
        family: "Source Serif 4",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::JETBRAINSMONO_REGULAR_TTF,
        family: "JetBrains Mono",
        fallback: &[],
        coverage: &[],
    },
    Font {
        asset: res::fonts::JETBRAINSMONO_MEDIUM_TTF,
        family: "JetBrains Mono",
        fallback: &[],
        coverage: &[],
    },
];

#[tessera_ui::entry]
pub fn run() -> EntryPoint {
    platform::android::init_logging();
    EntryPoint::new(app::app)
        .config(res::application())
        .package(tessera_components::ComponentsPackage)
        .package(Fonts(BUNDLED_FONTS))
}
