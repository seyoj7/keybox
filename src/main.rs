mod app;
mod components;
mod screens;
mod theme;

use eframe::egui;

const WINDOW_MIN: [f32; 2] = [900.0, 600.0];
const WINDOW_MAX: [f32; 2] = [1920.0, 1080.0];
const WINDOW_DEFAULT: [f32; 2] = [1080.0, 720.0];

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keybox")
            .with_inner_size(WINDOW_DEFAULT)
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
            Ok(Box::new(app::App::new(&cc.egui_ctx)))
        }),
    )
}
