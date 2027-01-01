mod app;

use eframe::egui;
use keybox_rs::{components, core, theme};

const WINDOW_MIN: [f32; 2] = [900.0, 600.0];
const WINDOW_MAX: [f32; 2] = [1920.0, 1080.0];
const WINDOW_DEFAULT: [f32; 2] = [1080.0, 720.0];

fn main() -> eframe::Result {
    let config = core::storage::load_config();
    let saved = core::storage::load_ui_state();
    let window_size = match saved {
        Some(s) => [
            s.window_width.clamp(WINDOW_MIN[0], WINDOW_MAX[0]),
            s.window_height.clamp(WINDOW_MIN[1], WINDOW_MAX[1]),
        ],
        None => WINDOW_DEFAULT,
    };
    let window_pos = saved
        .and_then(|s| s.window_x.zip(s.window_y))
        .map(|(x, y)| [x, y]);
    let sidebar_width = saved.map_or(theme::SIDEBAR_WIDTH, |s| s.sidebar_width);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Keybox")
        .with_inner_size(window_size)
        .with_min_inner_size(WINDOW_MIN)
        .with_max_inner_size(WINDOW_MAX)
        .with_decorations(false);
    if let Some(pos) = window_pos {
        viewport = viewport.with_position(pos);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: window_pos.is_none(),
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
                window_pos,
                sidebar_width,
                config,
            )))
        }),
    )
}
