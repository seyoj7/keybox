use eframe::egui::{
    self, ColorImage, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, TextureFilter,
    TextureHandle, TextureOptions, Vec2, ViewportCommand,
};

use crate::components::button;
use crate::theme;

const LOGO_SIZE: f32 = 25.0;

fn load_logo_texture(ctx: &egui::Context, name: &str, invert: bool) -> TextureHandle {
    let bytes = include_bytes!("../../assets/logo.png");
    let target_px = (LOGO_SIZE * ctx.pixels_per_point().max(2.0)).round() as u32;
    let mut image = image::load_from_memory(bytes)
        .expect("assets/logo.png must be a valid PNG")
        .resize_exact(target_px, target_px, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    if invert {
        for px in image.chunks_exact_mut(4) {
            px[0] = 255 - px[0];
            px[1] = 255 - px[1];
            px[2] = 255 - px[2];
        }
    }
    let size = [image.width() as usize, image.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let options = TextureOptions {
        mipmap_mode: Some(TextureFilter::Linear),
        ..TextureOptions::LINEAR
    };
    ctx.load_texture(name, color_image, options)
}

pub fn load_logo(ctx: &egui::Context) -> TextureHandle {
    load_logo_texture(ctx, "keybox_logo", false)
}

pub fn load_logo_light(ctx: &egui::Context) -> TextureHandle {
    load_logo_texture(ctx, "keybox_logo_light", true)
}

pub fn draw_brand(ui: &egui::Ui, rect: Rect, logo: &TextureHandle) {
    let p = ui.painter();
    let logo_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 36.0, rect.center().y),
        Vec2::splat(LOGO_SIZE),
    );
    p.image(
        logo.id(),
        logo_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        egui::Color32::WHITE,
    );

    let brand_pos = Pos2::new(logo_rect.right() + 10.0, rect.center().y - 1.5);
    let galley = p.layout_no_wrap(
        "Keybox".to_owned(),
        theme::bold_font(17.0),
        theme::palette().text_main,
    );
    p.galley(
        Pos2::new(brand_pos.x, brand_pos.y - galley.size().y * 0.5),
        galley,
        theme::palette().text_main,
    );
}

pub fn draw_drag_region(ui: &mut egui::Ui, rect: Rect, id: &str) {
    let drag_resp = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag());
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }
}

pub fn draw_window_controls(ui: &mut egui::Ui, rect: Rect, unlocked: bool) -> bool {
    let btn_size = Vec2::new(32.0, 28.0);
    let cy = rect.center().y;
    let close_rect = Rect::from_center_size(Pos2::new(rect.right() - 32.0, cy), btn_size);
    let max_rect = Rect::from_center_size(Pos2::new(close_rect.left() - 20.0, cy), btn_size);
    let min_rect = Rect::from_center_size(Pos2::new(max_rect.left() - 20.0, cy), btn_size);

    let lock_clicked = unlocked
        && button::lock_button(
            ui,
            Rect::from_center_size(Pos2::new(min_rect.left() - 62.0, cy), Vec2::new(92.0, 32.0)),
            "Lock Vault",
        )
        .clicked();

    if button::window_control_button(ui, min_rect, "win_min", false, |p, r, fg| {
        p.line_segment(
            [
                Pos2::new(r.center().x - 5.5, r.center().y),
                Pos2::new(r.center().x + 5.5, r.center().y),
            ],
            Stroke::new(1.4, fg),
        );
    })
    .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    if button::window_control_button(ui, max_rect, "win_max", false, |p, r, fg| {
        let sq = Rect::from_center_size(r.center(), Vec2::splat(10.0));
        p.rect_stroke(
            sq,
            CornerRadius::same(1),
            Stroke::new(1.3, fg),
            StrokeKind::Middle,
        );
    })
    .clicked()
    {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    if button::window_control_button(ui, close_rect, "win_close", true, |p, r, fg| {
        let c = r.center();
        let d = 5.0;
        p.line_segment(
            [c + Vec2::new(-d, -d), c + Vec2::new(d, d)],
            Stroke::new(1.4, fg),
        );
        p.line_segment(
            [c + Vec2::new(d, -d), c + Vec2::new(-d, d)],
            Stroke::new(1.4, fg),
        );
    })
    .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }

    lock_clicked
}

pub fn draw(ui: &mut egui::Ui, rect: Rect, unlocked: bool, logo: &TextureHandle) -> bool {
    draw_drag_region(ui, rect, "navbar_drag");
    draw_brand(ui, rect, logo);
    draw_window_controls(ui, rect, unlocked)
}
