#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;

use eframe::egui;
use keybox::{components, core, theme};

const WINDOW_MIN: [f32; 2] = [900.0, 600.0];
const WINDOW_MAX: [f32; 2] = [1920.0, 1080.0];
const WINDOW_DEFAULT: [f32; 2] = [1080.0, 720.0];

fn load_window_icon() -> egui::IconData {
    let bytes = include_bytes!("../assets/logo.png");
    let img = image::load_from_memory(bytes)
        .expect("assets/logo.png must be a valid PNG")
        .into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result {
    let config = core::storage::load_config();
    let saved = core::storage::load_ui_state();
    let window_size = match saved {
        Some(s) if s.window_width.is_finite() && s.window_height.is_finite() => [
            s.window_width.clamp(WINDOW_MIN[0], WINDOW_MAX[0]),
            s.window_height.clamp(WINDOW_MIN[1], WINDOW_MAX[1]),
        ],
        _ => WINDOW_DEFAULT,
    };
    let window_pos = saved
        .and_then(|s| s.window_x.zip(s.window_y))
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| [x, y]);
    let sidebar_width = saved
        .map(|s| s.sidebar_width)
        .filter(|w| w.is_finite())
        .unwrap_or(theme::SIDEBAR_WIDTH);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Keybox")
        .with_icon(load_window_icon())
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
