use eframe::egui::{
    self, Color32, CornerRadius, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Vec2,
};

use crate::theme;

pub fn primary_button(ui: &mut egui::Ui, width: f32, label: &str, scale: f32) -> Response {
    let height = theme::CONTROL_HEIGHT * scale;
    let radius = (theme::RADIUS_BUTTON as f32 * scale).round() as u8;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let bg = if resp.hovered() {
        theme::palette().accent_hover
    } else {
        theme::palette().accent_primary
    };
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };

    let p = ui.painter();
    p.rect_filled(draw_rect, CornerRadius::same(radius), bg);
    p.rect_stroke(
        draw_rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, theme::palette().primary_btn_border),
        StrokeKind::Inside,
    );

    let galley = p.layout_no_wrap(
        label.to_owned(),
        theme::bold_font(15.0 * scale),
        theme::palette().accent_btn_text,
    );
    let arrow_w = 16.0 * scale;
    let gap = 8.0 * scale;
    let total_w = galley.size().x + gap + arrow_w;
    let start_x = draw_rect.center().x - total_w * 0.5;
    let cy = draw_rect.center().y;

    p.galley(
        Pos2::new(start_x, cy - galley.size().y * 0.5),
        galley,
        theme::palette().accent_btn_text,
    );
    paint_arrow_right(
        p,
        Pos2::new(start_x + total_w - arrow_w * 0.5, cy),
        arrow_w,
        theme::palette().accent_btn_text,
    );

    resp
}

pub fn accent_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    font_size: f32,
) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let bg = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().accent_hover
    } else {
        theme::palette().accent_primary
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg);
    p.text(
        Pos2::new(rect.center().x, rect.center().y - 1.0),
        egui::Align2::CENTER_CENTER,
        label,
        theme::bold_font(font_size),
        theme::palette().accent_btn_text,
    );
    resp.clicked()
}

pub fn lock_button(ui: &mut egui::Ui, rect: Rect, label: &str) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with("lock_vault_btn"), Sense::click());
    let bg = if resp.hovered() {
        theme::LOCK_BTN_BG_HOVER
    } else {
        theme::palette().lock_btn_bg
    };
    let fg = if resp.hovered() {
        theme::LOCK_BTN_TEXT_HOVER
    } else {
        theme::palette().text_muted
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(theme::RADIUS_LOCK_BTN), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(theme::RADIUS_LOCK_BTN),
        Stroke::new(1.0, theme::palette().border_medium),
        StrokeKind::Inside,
    );
    p.text(
        Pos2::new(rect.center().x, rect.center().y - 1.0),
        egui::Align2::CENTER_CENTER,
        label,
        theme::bold_font(13.0),
        fg,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn window_control_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id: &str,
    is_close: bool,
    draw_icon: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        let bg = if is_close {
            theme::CLOSE_HOVER
        } else {
            theme::palette().border_medium
        };
        p.rect_filled(rect, CornerRadius::same(theme::RADIUS_WINDOW_BTN), bg);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fg = if resp.hovered() {
        theme::palette().text_main
    } else {
        theme::palette().text_muted
    };
    draw_icon(p, rect, fg);
    resp
}

fn paint_arrow_right(p: &egui::Painter, center: Pos2, width: f32, color: Color32) {
    let stroke = Stroke::new(1.9, color);
    let half = width * 0.42;
    let left = Pos2::new(center.x - half, center.y);
    let right = Pos2::new(center.x + half, center.y);
    p.line_segment([left, right], stroke);
    p.line_segment([right, Pos2::new(right.x - 4.8, right.y - 4.8)], stroke);
    p.line_segment([right, Pos2::new(right.x - 4.8, right.y + 4.8)], stroke);
}
