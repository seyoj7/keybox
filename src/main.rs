mod app;
mod components;
mod screens;
mod theme;

use eframe::egui;
use keybox_rs::core;

const WINDOW_MIN: [f32; 2] = [900.0, 600.0];
const WINDOW_MAX: [f32; 2] = [1920.0, 1080.0];
const WINDOW_DEFAULT: [f32; 2] = [1080.0, 720.0];

fn main() -> eframe::Result {
    let saved = core::storage::load_ui_state();
    let window_size = match saved {
        Some(s) => [
            s.window_width.clamp(WINDOW_MIN[0], WINDOW_MAX[0]),
            s.window_height.clamp(WINDOW_MIN[1], WINDOW_MAX[1]),
        ],
        None => WINDOW_DEFAULT,
    };
    let sidebar_width = saved.map_or(theme::SIDEBAR_WIDTH, |s| s.sidebar_width);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keybox")
            .with_inner_size(window_size)
            .with_min_inner_size(WINDOW_MIN)
            .with_max_inner_size(WINDOW_MAX)
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "Keybox",
        options,
        Box::new(move |cc| {
            theme::setup_fonts(&cc.egui_ctx);
            if let Some(render_state) = cc.wgpu_render_state.as_ref() {
                components::side_rays::init(render_state);
            }
            Ok(Box::new(app::App::new(
                &cc.egui_ctx,
                window_size,
                sidebar_width,
            )))
        }),
    )
}
