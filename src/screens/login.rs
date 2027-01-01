use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit,
    Vec2,
};

use crate::components::button;
use crate::theme;

pub struct LoginAction {
    pub submit: bool,
    pub locate_db: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    ui: &mut egui::Ui,
    available_h: f32,
    is_setup_mode: bool,
    password: &mut String,
    confirm_password: &mut String,
    show_password: &mut bool,
    show_confirm_password: &mut bool,
    error: &mut Option<String>,
) -> LoginAction {
    let base_content_h = 720.0 - theme::NAVBAR_HEIGHT - theme::FOOTER_HEIGHT;
    let s = (available_h / base_content_h).clamp(0.85, 1.0);
    let form_w = (theme::FORM_MAX_WIDTH * s)
        .min(ui.available_width() - 40.0 * s)
        .max(240.0);

    let confirm_h = if is_setup_mode {
        (52.0 + 14.0) * s
    } else {
        0.0
    };
    let error_h = if error.is_some() { 38.0 * s } else { 14.0 * s };
    let est_h = (40.0 + 2.0 + 40.0 + 12.0 + 22.0 + 36.0 + 52.0 + 52.0) * s
        + confirm_h
        + error_h
        + if is_setup_mode {
            (16.0 + 20.0 + 8.0 + 24.0) * s
        } else {
            (28.0 + 18.0 + 24.0 + 70.0) * s
        };
    let top_pad = ((available_h - est_h) * 0.38).max(8.0 * s);

    ui.add_space(top_pad);

    ui.spacing_mut().item_spacing.y = 0.0;
    ui.label(
        egui::RichText::new("Keep your passwords")
            .font(theme::bold_font(40.0 * s))
            .color(theme::palette().text_main),
    );
    ui.add_space(2.0 * s);
    ui.label(
        egui::RichText::new("Encrypted.")
            .font(theme::bold_font(40.0 * s))
            .color(theme::palette().accent_primary),
    );

    ui.add_space(12.0 * s);
    let subtitle = if is_setup_mode {
        "Set up your vault with a strong master password."
    } else {
        "Everything stays encrypted on this device."
    };
    ui.label(
        egui::RichText::new(subtitle)
            .font(FontId::proportional(15.0 * s))
            .color(theme::palette().text_muted),
    );

    ui.add_space(36.0 * s);

    let hint = if is_setup_mode {
        "Create Master Password"
    } else {
        "Master Password"
    };
    let (mut submitted_enter, mut changed) = draw_password_field(
        ui,
        form_w,
        s,
        "master_password_input",
        hint,
        password,
        show_password,
    );

    if is_setup_mode {
        ui.add_space(14.0 * s);
        let (enter2, changed2) = draw_password_field(
            ui,
            form_w,
            s,
            "confirm_password_input",
            "Confirm Master Password",
            confirm_password,
            show_confirm_password,
        );
        submitted_enter |= enter2;
        changed |= changed2;
    }

    if changed && error.is_some() {
        *error = None;
    }

    if let Some(err) = error.as_deref() {
        ui.add_space(10.0 * s);
        ui.label(
            egui::RichText::new(err)
                .font(FontId::proportional(14.0 * s))
                .color(theme::TEXT_ERROR),
        );
        ui.add_space(10.0 * s);
    } else {
        ui.add_space(14.0 * s);
    }

    let button_label = if is_setup_mode {
        "Create Vault"
    } else {
        "Unlock Vault"
    };
    let unlock_clicked = button::primary_button(ui, form_w, button_label, s).clicked();
    let mut locate_db = false;

    if is_setup_mode {
        ui.add_space(16.0 * s);
        ui.label(
            egui::RichText::new("Already have a Keybox vault?")
                .font(FontId::proportional(13.0 * s))
                .color(theme::palette().text_muted),
        );
        ui.add_space(6.0 * s);
        let text = "Locate existing database";
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            theme::bold_font(13.0 * s),
            theme::palette().accent_primary,
        );
        let (btn_rect, resp) =
            ui.allocate_exact_size(galley.size() + Vec2::new(16.0 * s, 8.0 * s), Sense::click());
        let color = if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::palette().accent_hover
        } else {
            theme::palette().accent_primary
        };
        ui.painter().text(
            btn_rect.center(),
            Align2::CENTER_CENTER,
            text,
            theme::bold_font(13.0 * s),
            color,
        );
        locate_db = resp.clicked();
    } else {
        ui.add_space(28.0 * s);
        draw_divider(ui, form_w, s);
        ui.add_space(24.0 * s);
        draw_windows_hello_card(ui, form_w, s);
    }

    LoginAction {
        submit: unlock_clicked || submitted_enter,
        locate_db,
    }
}

fn draw_password_field(
    ui: &mut egui::Ui,
    width: f32,
    s: f32,
    id: &str,
    hint: &str,
    password: &mut String,
    show_password: &mut bool,
) -> (bool, bool) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(width, theme::CONTROL_HEIGHT * s), Sense::hover());
    let radius = (theme::RADIUS_INPUT as f32 * s).round() as u8;

    let input_id = ui.scope_id().with(id);
    let focused = ui.ctx().memory(|m| m.has_focus(input_id));
    let border_color = if focused {
        theme::palette().border_focus
    } else {
        theme::palette().border_strong
    };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), theme::palette().bg_input);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, border_color),
        StrokeKind::Inside,
    );

    let lock_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 26.0 * s, rect.center().y),
        Vec2::splat(19.0 * s),
    );
    paint_lock_icon(ui.painter(), lock_rect, theme::palette().text_muted);

    let eye_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 26.0 * s, rect.center().y),
        Vec2::splat(26.0 * s),
    );
    let eye_resp = ui.interact(eye_rect, ui.scope_id().with((id, "eye")), Sense::click());
    if eye_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if eye_resp.clicked() {
        *show_password = !*show_password;
    }
    let eye_color = if eye_resp.hovered() {
        theme::palette().text_main
    } else {
        theme::palette().text_muted
    };
    paint_eye_icon(
        ui.painter(),
        Rect::from_center_size(eye_rect.center(), Vec2::splat(18.0 * s)),
        *show_password,
        eye_color,
    );

    let text_rect = Rect::from_min_max(
        Pos2::new(lock_rect.right() + 12.0 * s, rect.top()),
        Pos2::new(eye_rect.left() - 8.0 * s, rect.bottom()),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let edit = TextEdit::singleline(password)
        .id(input_id)
        .password(!*show_password)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_width(text_rect.width())
        .align(egui::Align2::LEFT_CENTER)
        .font(FontId::proportional(15.0 * s))
        .text_color(theme::palette().text_main)
        .hint_text(
            egui::RichText::new(hint)
                .font(FontId::proportional(15.0 * s))
                .color(theme::palette().text_muted),
        );
    let resp = child.add_sized(text_rect.size(), edit);
    let changed = resp.changed();
    let submitted = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

    (submitted, changed)
}

fn draw_divider(ui: &mut egui::Ui, width: f32, s: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0 * s), Sense::hover());
    let p = ui.painter();
    let cy = rect.center().y;
    let text_gap = 24.0 * s;
    p.line_segment(
        [
            Pos2::new(rect.left(), cy),
            Pos2::new(rect.center().x - text_gap, cy),
        ],
        Stroke::new(1.0, theme::palette().border_medium),
    );
    p.line_segment(
        [
            Pos2::new(rect.center().x + text_gap, cy),
            Pos2::new(rect.right(), cy),
        ],
        Stroke::new(1.0, theme::palette().border_medium),
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "or",
        FontId::proportional(13.0 * s),
        theme::palette().text_dim,
    );
}

fn draw_windows_hello_card(ui: &mut egui::Ui, width: f32, s: f32) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(width, theme::HELLO_CARD_HEIGHT * s),
        Sense::hover(),
    );
    let radius = (theme::RADIUS_CARD as f32 * s).round() as u8;
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(radius), theme::palette().bg_hello);
    p.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, theme::palette().border_hello),
        StrokeKind::Inside,
    );

    let fp_center = Pos2::new(rect.left() + 38.0 * s, rect.center().y);
    paint_fingerprint_icon(p, fp_center, s, theme::palette().accent_primary_dim);

    let text_x = rect.left() + 74.0 * s;
    p.text(
        Pos2::new(text_x, rect.center().y - 9.0 * s),
        Align2::LEFT_CENTER,
        "Use Windows Hello",
        theme::bold_font(15.0 * s),
        theme::palette().text_main_dim,
    );
    p.text(
        Pos2::new(text_x, rect.center().y + 11.0 * s),
        Align2::LEFT_CENTER,
        "Unavailable for now",
        FontId::proportional(13.0 * s),
        theme::palette().text_muted_dim,
    );
}

fn paint_lock_icon(p: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.6, color);
    let body = Rect::from_center_size(Pos2::new(c.x, c.y + 3.0), Vec2::new(13.0, 9.5));
    p.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Middle);

    let shackle_c = Pos2::new(c.x, body.top() - 1.5);
    let r = 3.8;
    let pts: Vec<Pos2> = (0..=10)
        .map(|i| {
            let a = std::f32::consts::PI + (i as f32 / 10.0) * std::f32::consts::PI;
            Pos2::new(shackle_c.x + a.cos() * r, shackle_c.y + a.sin() * r)
        })
        .collect();
    p.add(egui::Shape::line(pts, stroke));
    for sign in [-1.0, 1.0] {
        let x = shackle_c.x + sign * r;
        p.line_segment(
            [Pos2::new(x, shackle_c.y), Pos2::new(x, body.top())],
            stroke,
        );
    }
}

fn paint_eye_icon(p: &egui::Painter, rect: Rect, open: bool, color: Color32) {
    let c = rect.center();
    let s = rect.width() / 24.0;
    let pt = |x: f32, y: f32| Pos2::new(c.x + (x - 12.0) * s, c.y + (y - 12.0) * s);
    let stroke = Stroke::new(1.4, color);

    let steps = 16;
    for sign in [-1.0_f32, 1.0_f32] {
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let x = 2.0 + t * 20.0;
                let y = 12.0 + sign * (t * std::f32::consts::PI).sin().max(0.0).powf(0.8) * 7.0;
                pt(x, y)
            })
            .collect();
        p.add(egui::Shape::line(pts, stroke));
    }
    p.circle_stroke(pt(12.0, 12.0), 3.0 * s, stroke);

    if !open {
        p.line_segment([pt(3.0, 3.0), pt(21.0, 21.0)], stroke);
    }
}

fn paint_fingerprint_icon(p: &egui::Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7 * s, color);
    for (rx, ry, start_deg, end_deg) in [
        (13.0_f32, 15.0_f32, 200.0_f32, 345.0_f32),
        (9.5, 11.5, 185.0, 355.0),
        (6.0, 8.0, 175.0, 350.0),
        (9.5, 11.5, 25.0, 120.0),
        (6.0, 8.0, 30.0, 145.0),
        (2.8, 5.2, 200.0, 360.0),
    ] {
        let steps = 16;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let a = (start_deg + (end_deg - start_deg) * t).to_radians();
                Pos2::new(center.x + a.cos() * rx * s, center.y + a.sin() * ry * s)
            })
            .collect();
        p.add(egui::Shape::line(pts, stroke));
    }
}
