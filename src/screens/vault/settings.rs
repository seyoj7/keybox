use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::theme;

use super::{VaultState, draw_inline_input};

pub(super) fn draw_settings(
    ui: &mut egui::Ui,
    rect: Rect,
    header_rect: Rect,
    state: &mut VaultState,
) {
    let p = ui.painter();
    p.text(
        Pos2::new(rect.left() + 32.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::bold_font(20.0),
        theme::TEXT_MAIN,
    );

    let content_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, header_rect.bottom() + 16.0),
        Pos2::new(rect.right() - 32.0, rect.bottom() - 32.0),
    );
    let mut c_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));

    c_ui.label(
        egui::RichText::new("Manage your app preferences.")
            .font(FontId::proportional(14.0))
            .color(theme::TEXT_MUTED),
    );
    c_ui.add_space(24.0);

    let card_w = content_rect.width();
    let row_h = 76.0;
    let card_rect = Rect::from_min_size(c_ui.cursor().min, Vec2::new(card_w, row_h * 4.0));
    let cp = c_ui.painter();
    cp.rect_filled(card_rect, CornerRadius::same(12), theme::BG_SURFACE);
    cp.rect_stroke(
        card_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let rows = [
        ("Auto-lock", "Lock after a period of inactivity."),
        ("Master Password", "Change your vault's master password."),
        ("Database Location", "Path to your SQLite keybox.db file."),
        ("Theme", "Choose your preferred appearance."),
    ];
    for (i, (title, desc)) in rows.iter().enumerate() {
        let row_rect = Rect::from_min_size(
            Pos2::new(card_rect.left(), card_rect.top() + i as f32 * row_h),
            Vec2::new(card_w, row_h),
        );
        if i < rows.len() - 1 {
            cp.line_segment(
                [
                    Pos2::new(row_rect.left(), row_rect.bottom()),
                    Pos2::new(row_rect.right(), row_rect.bottom()),
                ],
                Stroke::new(1.0, theme::BORDER_SUBTLE),
            );
        }
        let tx = row_rect.left() + 24.0;
        cp.text(
            Pos2::new(tx, row_rect.center().y - 10.0),
            Align2::LEFT_CENTER,
            *title,
            theme::bold_font(15.0),
            theme::TEXT_MAIN,
        );
        cp.text(
            Pos2::new(tx, row_rect.center().y + 11.0),
            Align2::LEFT_CENTER,
            *desc,
            FontId::proportional(13.0),
            theme::TEXT_MUTED,
        );
    }

    draw_settings_dropdown(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 0.5),
        "auto_lock_select",
        &mut state.auto_lock,
        &["5 minutes", "15 minutes", "1 hour", "Never"],
        &mut state.open_dropdown,
    );
    draw_action_button(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 1.5),
        "update_password_btn",
        "Update Password",
    );

    let save_rect = draw_action_button(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 2.5),
        "change_location_btn",
        "Save Location",
    );
    let path_w = 220.0_f32.min((card_w - 380.0).max(120.0));
    let path_rect = Rect::from_min_size(
        Pos2::new(save_rect.0.left() - path_w - 10.0, save_rect.0.top()),
        Vec2::new(path_w, save_rect.0.height()),
    );
    draw_inline_input(
        &mut c_ui,
        path_rect,
        "settings_db_path",
        "keybox.db",
        &mut state.vault_path,
        false,
    );

    draw_settings_dropdown(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 3.5),
        "theme_select",
        &mut state.theme_mode,
        &["Dark", "Light", "System"],
        &mut state.open_dropdown,
    );
}

fn draw_action_button(
    ui: &mut egui::Ui,
    right_center: Pos2,
    id: &str,
    label: &str,
) -> (Rect, bool) {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(13.0),
        theme::TEXT_MAIN,
    );
    let size = Vec2::new(galley.size().x + 32.0, 34.0);
    let rect = Rect::from_min_size(
        Pos2::new(right_center.x - size.x, right_center.y - size.y * 0.5),
        size,
    );
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let (bg, border) = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        (theme::BORDER_SUBTLE, theme::BORDER_FOCUS)
    } else {
        (Color32::TRANSPARENT, theme::BORDER_STRONG)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    p.galley(
        Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        theme::TEXT_MAIN,
    );
    (rect, resp.clicked())
}

fn draw_settings_dropdown(
    ui: &mut egui::Ui,
    right_center: Pos2,
    id: &'static str,
    selected: &mut &'static str,
    options: &[&'static str],
    open_dropdown: &mut Option<&'static str>,
) {
    let width = 128.0;
    let height = 34.0;
    let rect = Rect::from_min_size(
        Pos2::new(right_center.x - width, right_center.y - height * 0.5),
        Vec2::new(width, height),
    );
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let is_open = *open_dropdown == Some(id);
    if resp.clicked() {
        *open_dropdown = if is_open { None } else { Some(id) };
    }

    let border = if is_open || resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::BORDER_FOCUS
    } else {
        theme::BORDER_STRONG
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), Color32::TRANSPARENT);
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    p.text(
        Pos2::new(rect.left() + 12.0, rect.center().y - 1.0),
        Align2::LEFT_CENTER,
        *selected,
        FontId::proportional(13.0),
        theme::TEXT_MAIN,
    );
    let ax = rect.right() - 16.0;
    let ay = rect.center().y;
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(ax - 4.0, ay - 2.0),
            Pos2::new(ax + 4.0, ay - 2.0),
            Pos2::new(ax, ay + 2.5),
        ],
        theme::TEXT_MUTED,
        Stroke::NONE,
    ));

    if *open_dropdown != Some(id) {
        return;
    }

    let area_resp = egui::Area::new(ui.scope_id().with((id, "menu")))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(rect.left(), rect.bottom() + 4.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(theme::BG_SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER_STRONG))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.set_min_width(width - 8.0);
                    for &opt in options {
                        let is_selected = *selected == opt;
                        let (opt_rect, opt_resp) =
                            ui.allocate_exact_size(Vec2::new(width - 8.0, 28.0), Sense::click());
                        if opt_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect_filled(
                                opt_rect,
                                CornerRadius::same(6),
                                theme::BG_ACTIVE,
                            );
                        } else if is_selected {
                            ui.painter().rect_filled(
                                opt_rect,
                                CornerRadius::same(6),
                                theme::BORDER_SUBTLE,
                            );
                        }
                        ui.painter().text(
                            Pos2::new(opt_rect.left() + 8.0, opt_rect.center().y - 1.0),
                            Align2::LEFT_CENTER,
                            opt,
                            FontId::proportional(13.0),
                            theme::TEXT_MAIN,
                        );
                        if opt_resp.clicked() {
                            *selected = opt;
                            *open_dropdown = None;
                        }
                    }
                });
        });

    let clicked_outside = ui.input(|i| i.pointer.any_pressed())
        && !resp.hovered()
        && !area_resp.response.contains_pointer();
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    if clicked_outside || esc {
        *open_dropdown = None;
    }
}
