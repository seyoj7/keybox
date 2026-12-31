use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Mesh, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextEdit, Vec2, epaint::Vertex,
};

use crate::components::button;
use crate::theme;

/// Draws the centered login (lock) screen. Returns `true` when the user submits Unlock/Create.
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
) -> bool {
    let base_content_h = 720.0 - theme::NAVBAR_HEIGHT - theme::FOOTER_HEIGHT;
    let s = (available_h / base_content_h).clamp(0.75, 1.0);
    let form_w = (theme::FORM_MAX_WIDTH * s)
        .min(ui.available_width() - 40.0 * s)
        .max(240.0);

    let confirm_h = if is_setup_mode { (52.0 + 14.0) * s } else { 0.0 };
    let error_h = if error.is_some() { 38.0 * s } else { 14.0 * s };
    let est_h = (40.0 + 2.0 + 40.0 + 12.0 + 22.0 + 36.0 + 52.0 + 52.0) * s
        + confirm_h
        + error_h
        + if is_setup_mode { 0.0 } else { (28.0 + 18.0 + 24.0 + 70.0) * s };
    let top_pad = ((available_h - est_h) * 0.38).max(8.0 * s);

    ui.add_space(top_pad);

    ui.spacing_mut().item_spacing.y = 0.0;
    ui.label(
        egui::RichText::new("Keep your passwords")
            .font(theme::bold_font(40.0 * s))
            .color(theme::TEXT_MAIN),
    );
    ui.add_space(2.0 * s);
    ui.label(
        egui::RichText::new("Encrypted.")
            .font(theme::bold_font(40.0 * s))
            .color(theme::ACCENT_PRIMARY),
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
            .color(theme::TEXT_MUTED),
    );

    ui.add_space(36.0 * s);

    let hint = if is_setup_mode {
        "Create Master Password"
    } else {
        "Master Password"
    };
    let (mut submitted_enter, mut changed) =
        draw_password_field(ui, form_w, s, "master_password_input", hint, password, show_password);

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

    if !is_setup_mode {
        ui.add_space(28.0 * s);
        draw_divider(ui, form_w, s);
        ui.add_space(24.0 * s);
        draw_windows_hello_card(ui, form_w, s);
    }

    unlock_clicked || submitted_enter
}

/// Paints the dark radial gradient background and ambient top-right rays.
pub fn paint_background(painter: &egui::Painter, rect: Rect) {
    let mut mesh = Mesh::default();
    let cols = 12;
    let rows = 8;
    let center = Pos2::new(
        rect.left() + rect.width() * 0.5,
        rect.top() + rect.height() * 0.30,
    );
    let max_dist = (rect.width() * rect.width() + rect.height() * rect.height()).sqrt() * 0.65;

    for r in 0..=rows {
        let ty = r as f32 / rows as f32;
        for c in 0..=cols {
            let tx = c as f32 / cols as f32;
            let p = Pos2::new(
                rect.left() + tx * rect.width(),
                rect.top() + ty * rect.height(),
            );
            let d = (p - center).length() / max_dist;
            let color = theme::lerp_color(
                theme::GRAD_INNER,
                theme::GRAD_OUTER,
                d.clamp(0.0, 1.0).powf(0.9),
            );
            mesh.vertices.push(Vertex {
                pos: p,
                uv: Pos2::ZERO,
                color,
            });
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            mesh.indices.extend_from_slice(&[i0, i1, i3, i0, i3, i2]);
        }
    }
    painter.add(mesh);

    let origin = Pos2::new(
        rect.right() + rect.width() * 0.08,
        rect.top() - rect.height() * 0.14,
    );
    let rays = [
        (116.0_f32, 34.0, 0.95, theme::RAY_COOL_WIDE),
        (124.0, 22.0, 0.85, theme::RAY_COOL_MID),
        (134.0, 15.0, 0.72, theme::RAY_BRIGHT_CORE),
        (146.0, 26.0, 0.65, theme::RAY_COOL_SOFT),
        (106.0, 18.0, 0.70, theme::RAY_WARM_TINT),
    ];

    for (angle_deg, spread_deg, len_factor, tip) in rays {
        let len = rect.width().max(rect.height()) * len_factor;
        let a1 = (angle_deg - spread_deg * 0.5).to_radians();
        let a2 = (angle_deg + spread_deg * 0.5).to_radians();
        let mid = angle_deg.to_radians();

        let mut ray = Mesh::default();
        ray.vertices.push(Vertex {
            pos: origin,
            uv: Pos2::ZERO,
            color: tip,
        });
        ray.vertices.push(Vertex {
            pos: origin + Vec2::new(a1.cos(), a1.sin()) * len,
            uv: Pos2::ZERO,
            color: Color32::TRANSPARENT,
        });
        ray.vertices.push(Vertex {
            pos: origin + Vec2::new(mid.cos(), mid.sin()) * len,
            uv: Pos2::ZERO,
            color: Color32::TRANSPARENT,
        });
        ray.vertices.push(Vertex {
            pos: origin + Vec2::new(a2.cos(), a2.sin()) * len,
            uv: Pos2::ZERO,
            color: Color32::TRANSPARENT,
        });
        ray.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        painter.add(ray);
    }

    let glow_origin = Pos2::new(rect.right() - 20.0, rect.top() + 10.0);
    for (radius, color) in [
        (320.0, theme::GLOW_OUTER),
        (220.0, theme::GLOW_MID),
        (130.0, theme::GLOW_INNER),
    ] {
        painter.circle_filled(glow_origin, radius, color);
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
        theme::BORDER_FOCUS
    } else {
        theme::BORDER_STRONG
    };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), theme::BG_INPUT);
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
    paint_lock_icon(ui.painter(), lock_rect, theme::TEXT_MUTED);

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
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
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
        .text_color(theme::TEXT_MAIN)
        .hint_text(
            egui::RichText::new(hint)
                .font(FontId::proportional(15.0 * s))
                .color(theme::TEXT_MUTED),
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
        Stroke::new(1.0, theme::BORDER_MEDIUM),
    );
    p.line_segment(
        [
            Pos2::new(rect.center().x + text_gap, cy),
            Pos2::new(rect.right(), cy),
        ],
        Stroke::new(1.0, theme::BORDER_MEDIUM),
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "or",
        FontId::proportional(13.0 * s),
        theme::TEXT_DIM,
    );
}

fn draw_windows_hello_card(ui: &mut egui::Ui, width: f32, s: f32) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(width, theme::HELLO_CARD_HEIGHT * s), Sense::hover());
    let radius = (theme::RADIUS_CARD as f32 * s).round() as u8;
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(radius), theme::BG_HELLO);
    p.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, theme::BORDER_HELLO),
        StrokeKind::Inside,
    );

    let fp_center = Pos2::new(rect.left() + 38.0 * s, rect.center().y);
    paint_fingerprint_icon(p, fp_center, s, theme::ACCENT_PRIMARY_DIM);

    let text_x = rect.left() + 74.0 * s;
    p.text(
        Pos2::new(text_x, rect.center().y - 9.0 * s),
        Align2::LEFT_CENTER,
        "Use Windows Hello",
        theme::bold_font(15.0 * s),
        theme::TEXT_MAIN_DIM,
    );
    p.text(
        Pos2::new(text_x, rect.center().y + 11.0 * s),
        Align2::LEFT_CENTER,
        "Unavailable for now",
        FontId::proportional(13.0 * s),
        theme::TEXT_MUTED_DIM,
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
    let stroke = Stroke::new(1.5, color);
    let w = rect.width() * 0.48;
    let h = rect.height() * 0.34;

    for sign in [-1.0, 1.0] {
        let pts: Vec<Pos2> = (0..=12)
            .map(|i| {
                let t = i as f32 / 12.0;
                Pos2::new(
                    c.x - w + t * w * 2.0,
                    c.y + sign * (t * std::f32::consts::PI).sin() * h,
                )
            })
            .collect();
        p.add(egui::Shape::line(pts, stroke));
    }
    p.circle_stroke(c, 2.4, stroke);

    if !open {
        p.line_segment(
            [
                c + Vec2::new(-w * 0.85, -h * 1.15),
                c + Vec2::new(w * 0.85, h * 1.15),
            ],
            stroke,
        );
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
