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
mod screens;

use tessera_ui::EntryPoint;

#[tessera_ui::entry]
pub fn run() -> EntryPoint {
    platform::android::init_logging();
    EntryPoint::new(app::app)
        .config(res::application())
        .package(tessera_components::ComponentsPackage)
}
