use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit, Vec2,
};

use crate::components::button;
use crate::theme;

use super::state::{PassForm, PhraseForm};

pub(super) fn draw_pass_form(ui: &mut egui::Ui, width: f32, form: &mut PassForm) -> (bool, bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), theme::palette().bg_surface);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::palette().border_focus),
        StrokeKind::Inside,
    );

    let gap = 10.0;
    let btn_area = 148.0;
    let field_w = ((rect.width() - 32.0 - btn_area - gap * 3.0) / 3.0).max(60.0);
    let y = rect.center().y - 17.0;
    let x0 = rect.left() + 16.0;

    let enter = draw_inline_input(
        ui,
        Rect::from_min_size(Pos2::new(x0, y), Vec2::new(field_w, 34.0)),
        "pass_website",
        "Website",
        &mut form.website,
        false,
    ) | draw_inline_input(
        ui,
        Rect::from_min_size(Pos2::new(x0 + field_w + gap, y), Vec2::new(field_w, 34.0)),
        "pass_user",
        "Username",
        &mut form.username,
        false,
    ) | draw_inline_input(
        ui,
        Rect::from_min_size(
            Pos2::new(x0 + (field_w + gap) * 2.0, y),
            Vec2::new(field_w, 34.0),
        ),
        "pass_secret",
        "Password",
        &mut form.password,
        false,
    );

    let (save, cancel) =
        draw_form_buttons(ui, Pos2::new(rect.right() - 16.0, rect.center().y), "pass");
    (save || enter, cancel)
}

pub(super) fn draw_phrase_form(
    ui: &mut egui::Ui,
    width: f32,
    form: &mut PhraseForm,
) -> (bool, bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), theme::palette().bg_surface);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::palette().border_focus),
        StrokeKind::Inside,
    );

    let gap = 10.0;
    let btn_area = 148.0;
    let name_w = 160.0_f32
        .min((rect.width() - 32.0 - btn_area - gap * 2.0) * 0.35)
        .max(80.0);
    let phrase_w = (rect.width() - 32.0 - btn_area - name_w - gap * 2.0).max(80.0);
    let y = rect.center().y - 17.0;
    let x0 = rect.left() + 16.0;

    let enter = draw_inline_input(
        ui,
        Rect::from_min_size(Pos2::new(x0, y), Vec2::new(name_w, 34.0)),
        "phrase_name",
        "Wallet address",
        &mut form.name,
        false,
    ) | draw_inline_input(
        ui,
        Rect::from_min_size(Pos2::new(x0 + name_w + gap, y), Vec2::new(phrase_w, 34.0)),
        "phrase_value",
        "Seed phrase",
        &mut form.phrase,
        false,
    );

    let (save, cancel) = draw_form_buttons(
        ui,
        Pos2::new(rect.right() - 16.0, rect.center().y),
        "phrase",
    );
    (save || enter, cancel)
}

pub(super) fn draw_inline_input(
    ui: &mut egui::Ui,
    rect: Rect,
    id: &str,
    hint: &str,
    value: &mut String,
    masked: bool,
) -> bool {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), theme::palette().bg_input);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::palette().border_strong),
        StrokeKind::Inside,
    );
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let input_id = ui.scope_id().with(id);
    let enter_pressed =
        ui.memory(|m| m.has_focus(input_id)) && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let resp = child.add_sized(
        inner.size(),
        TextEdit::singleline(value)
            .id(input_id)
            .password(masked)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::LEFT_CENTER)
            .font(FontId::proportional(13.0))
            .text_color(theme::palette().text_main)
            .hint_text(
                egui::RichText::new(hint)
                    .font(FontId::proportional(13.0))
                    .color(theme::palette().text_dim),
            ),
    );
    enter_pressed || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
}

fn draw_form_buttons(ui: &mut egui::Ui, right_center: Pos2, prefix: &str) -> (bool, bool) {
    let cancel_rect = Rect::from_min_size(
        Pos2::new(right_center.x - 68.0, right_center.y - 16.0),
        Vec2::new(68.0, 32.0),
    );
    let save_rect = Rect::from_min_size(
        Pos2::new(cancel_rect.left() - 68.0, right_center.y - 16.0),
        Vec2::new(60.0, 32.0),
    );

    let save_clicked = button::accent_button(ui, save_rect, (prefix, "save"), "Save", 13.0);

    let cancel_resp = ui.interact(
        cancel_rect,
        ui.scope_id().with((prefix, "cancel")),
        Sense::click(),
    );
    if cancel_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_filled(
            cancel_rect,
            CornerRadius::same(8),
            theme::palette().border_subtle,
        );
    }
    ui.painter().rect_stroke(
        cancel_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::palette().border_strong),
        StrokeKind::Inside,
    );
    ui.painter().text(
        cancel_rect.center(),
        Align2::CENTER_CENTER,
        "Cancel",
        FontId::proportional(13.0),
        theme::palette().text_muted,
    );

    (save_clicked, cancel_resp.clicked())
}
