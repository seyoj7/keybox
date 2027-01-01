use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::theme;

use super::{DbLocationModal, PasswordModal, VaultState, draw_inline_input};

pub(super) fn draw_settings(
    ui: &mut egui::Ui,
    rect: Rect,
    header_rect: Rect,
    state: &mut VaultState,
) -> (Option<(String, String)>, Option<String>) {
    let p = ui.painter();
    p.text(
        Pos2::new(rect.left() + 32.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::bold_font(20.0),
        theme::palette().text_main,
    );

    let content_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, header_rect.bottom() + 16.0),
        Pos2::new(rect.right() - 32.0, rect.bottom() - 32.0),
    );
    let mut c_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));

    c_ui.label(
        egui::RichText::new("Manage your app preferences.")
            .font(FontId::proportional(14.0))
            .color(theme::palette().text_muted),
    );
    c_ui.add_space(24.0);

    let card_w = content_rect.width();
    let row_h = 76.0;
    let card_rect = Rect::from_min_size(c_ui.cursor().min, Vec2::new(card_w, row_h * 4.0));
    let cp = c_ui.painter();
    cp.rect_filled(
        card_rect,
        CornerRadius::same(12),
        theme::palette().bg_surface,
    );
    cp.rect_stroke(
        card_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::palette().border_subtle),
        StrokeKind::Inside,
    );

    let db_desc = if state.vault_path.trim().is_empty() {
        "keybox.db"
    } else {
        state.vault_path.as_str()
    };
    let rows = [
        ("Auto-lock", "Lock after a period of inactivity."),
        ("Master Password", "Change your vault's master password."),
        ("Database Location", db_desc),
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
                Stroke::new(1.0, theme::palette().border_subtle),
            );
        }
        let tx = row_rect.left() + 24.0;
        cp.text(
            Pos2::new(tx, row_rect.center().y - 10.0),
            Align2::LEFT_CENTER,
            *title,
            theme::bold_font(15.0),
            theme::palette().text_main,
        );
        cp.text(
            Pos2::new(tx, row_rect.center().y + 11.0),
            Align2::LEFT_CENTER,
            *desc,
            FontId::proportional(13.0),
            theme::palette().text_muted,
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
    let (_, update_pw_clicked) = draw_action_button(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 1.5),
        "update_password_btn",
        "Update Password",
    );
    if update_pw_clicked {
        state.password_modal = Some(PasswordModal::default());
        state.open_dropdown = None;
    }

    let (_, change_loc_clicked) = draw_action_button(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 2.5),
        "change_location_btn",
        "Change Location",
    );
    if change_loc_clicked {
        state.db_location_modal = Some(DbLocationModal {
            new_path: state
                .vault_path
                .replace("\\keybox.db", "")
                .replace("/keybox.db", ""),
            error: None,
            success: None,
        });
        state.open_dropdown = None;
    }

    draw_settings_dropdown(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 3.5),
        "theme_select",
        &mut state.theme,
        &["Dark", "Light", "System"],
        &mut state.open_dropdown,
    );

    let change_pw = draw_password_modal(ui, rect, &mut state.password_modal);
    let move_db = draw_db_location_modal(ui, rect, &mut state.db_location_modal);
    (change_pw, move_db)
}

struct ModalChrome {
    x0: f32,
    y: f32,
    field_w: f32,
    dismiss: bool,
}

fn check_modal_auto_close(ui: &egui::Ui, success: &mut Option<(String, Option<f64>)>) -> bool {
    let Some((_, started)) = success.as_mut() else {
        return false;
    };
    let now = ui.input(|i| i.time);
    let start = *started.get_or_insert(now);
    if now - start >= 1.5 {
        return true;
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(100));
    false
}

fn draw_modal_chrome(
    ui: &mut egui::Ui,
    rect: Rect,
    prefix: &str,
    title: &str,
    base_h: f32,
    error: Option<&str>,
    success: Option<&str>,
) -> ModalChrome {
    let has_banner = error.is_some() || success.is_some();
    let modal_w = 380.0_f32.min(rect.width() - 48.0).max(260.0);
    let modal_h = if has_banner { base_h + 38.0 } else { base_h };
    let modal_rect = Rect::from_center_size(rect.center(), Vec2::new(modal_w, modal_h));

    let backdrop_resp = ui.interact(
        rect,
        ui.scope_id().with((prefix, "backdrop")),
        Sense::click(),
    );
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, theme::palette().modal_backdrop);
    p.rect_filled(
        modal_rect,
        CornerRadius::same(14),
        theme::palette().bg_surface,
    );
    p.rect_stroke(
        modal_rect,
        CornerRadius::same(14),
        Stroke::new(1.0, theme::palette().border_strong),
        StrokeKind::Inside,
    );

    let close_rect = Rect::from_center_size(
        Pos2::new(modal_rect.right() - 28.0, modal_rect.top() + 28.0),
        Vec2::splat(26.0),
    );
    let close_resp = ui.interact(
        close_rect,
        ui.scope_id().with((prefix, "close")),
        Sense::click(),
    );
    let close_col = if close_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().text_main
    } else {
        theme::palette().text_muted
    };
    let cc = close_rect.center();
    let p = ui.painter();
    p.line_segment(
        [
            Pos2::new(cc.x - 5.0, cc.y - 5.0),
            Pos2::new(cc.x + 5.0, cc.y + 5.0),
        ],
        Stroke::new(1.6, close_col),
    );
    p.line_segment(
        [
            Pos2::new(cc.x + 5.0, cc.y - 5.0),
            Pos2::new(cc.x - 5.0, cc.y + 5.0),
        ],
        Stroke::new(1.6, close_col),
    );
    p.text(
        Pos2::new(modal_rect.left() + 24.0, modal_rect.top() + 28.0),
        Align2::LEFT_CENTER,
        title,
        theme::bold_font(16.0),
        theme::palette().text_main,
    );

    let x0 = modal_rect.left() + 24.0;
    let field_w = modal_w - 48.0;
    let mut y = modal_rect.top() + 58.0;

    if let Some((msg, bg, fg)) = error
        .map(|m| {
            (
                m,
                Color32::from_rgba_unmultiplied(239, 68, 68, 28),
                theme::TEXT_ERROR,
            )
        })
        .or_else(|| {
            success.map(|m| {
                (
                    m,
                    Color32::from_rgba_unmultiplied(16, 185, 129, 32),
                    Color32::from_rgb(0x10, 0xb9, 0x81),
                )
            })
        })
    {
        let banner = Rect::from_min_size(Pos2::new(x0, y), Vec2::new(field_w, 28.0));
        p.rect_filled(banner, CornerRadius::same(6), bg);
        p.text(
            Pos2::new(banner.left() + 10.0, banner.center().y - 1.0),
            Align2::LEFT_CENTER,
            msg,
            FontId::proportional(12.5),
            fg,
        );
        y += 38.0;
    }

    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let clicked_outside = backdrop_resp.clicked()
        && !modal_rect.contains(
            ui.input(|i| i.pointer.hover_pos())
                .unwrap_or(modal_rect.center()),
        );
    ModalChrome {
        x0,
        y,
        field_w,
        dismiss: close_resp.clicked() || esc || clicked_outside,
    }
}

fn draw_modal_submit_button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str) -> bool {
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
        Align2::CENTER_CENTER,
        label,
        theme::bold_font(13.5),
        theme::palette().accent_btn_text,
    );
    resp.clicked()
}

fn draw_db_location_modal(
    ui: &mut egui::Ui,
    rect: Rect,
    modal_slot: &mut Option<DbLocationModal>,
) -> Option<String> {
    let modal = modal_slot.as_mut()?;
    if check_modal_auto_close(ui, &mut modal.success) {
        *modal_slot = None;
        return None;
    }

    let chrome = draw_modal_chrome(
        ui,
        rect,
        "db_modal",
        "Move Database",
        222.0,
        modal.error.as_deref(),
        modal.success.as_ref().map(|(msg, _)| msg.as_str()),
    );
    let mut y = chrome.y;

    ui.painter().text(
        Pos2::new(chrome.x0, y + 8.0),
        Align2::LEFT_CENTER,
        "New Directory Path",
        FontId::proportional(12.5),
        theme::palette().text_muted,
    );
    y += 22.0;

    let enter = draw_inline_input(
        ui,
        Rect::from_min_size(Pos2::new(chrome.x0, y), Vec2::new(chrome.field_w, 36.0)),
        "db_modal_path",
        r"e.g. D:\SecureData\Keybox",
        &mut modal.new_path,
        false,
    );
    y += 46.0;

    ui.painter().text(
        Pos2::new(chrome.x0, y + 6.0),
        Align2::LEFT_CENTER,
        "The keybox.db file will be moved to this folder.",
        FontId::proportional(12.0),
        theme::palette().text_muted,
    );
    y += 28.0;

    let clicked = draw_modal_submit_button(
        ui,
        Rect::from_min_size(Pos2::new(chrome.x0, y), Vec2::new(chrome.field_w, 38.0)),
        "db_modal_save",
        "Move Database",
    );

    if chrome.dismiss {
        *modal_slot = None;
        return None;
    }

    if (clicked || enter) && modal.success.is_none() {
        let trimmed = modal.new_path.trim();
        if trimmed.is_empty() {
            modal.error = Some("Please enter a directory path.".to_owned());
            return None;
        }
        modal.error = None;
        return Some(trimmed.to_owned());
    }
    None
}

fn draw_password_modal(
    ui: &mut egui::Ui,
    rect: Rect,
    modal_slot: &mut Option<PasswordModal>,
) -> Option<(String, String)> {
    let modal = modal_slot.as_mut()?;
    if check_modal_auto_close(ui, &mut modal.success) {
        *modal_slot = None;
        return None;
    }

    let chrome = draw_modal_chrome(
        ui,
        rect,
        "pw_modal",
        "Update Master Password",
        336.0,
        modal.error.as_deref(),
        modal.success.as_ref().map(|(msg, _)| msg.as_str()),
    );
    let mut y = chrome.y;

    let mut enter = false;
    let fields = [
        ("Current Password", "Enter current password", "pw_old"),
        ("New Password", "Enter new password", "pw_new"),
        ("Confirm New Password", "Confirm new password", "pw_confirm"),
    ];
    for (idx, (label, hint, id)) in fields.into_iter().enumerate() {
        ui.painter().text(
            Pos2::new(chrome.x0, y + 8.0),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.5),
            theme::palette().text_muted,
        );
        y += 22.0;
        let value = match idx {
            0 => &mut modal.old_password,
            1 => &mut modal.new_password,
            _ => &mut modal.confirm_password,
        };
        enter |= draw_inline_input(
            ui,
            Rect::from_min_size(Pos2::new(chrome.x0, y), Vec2::new(chrome.field_w, 36.0)),
            id,
            hint,
            value,
            true,
        );
        y += 48.0;
    }

    let clicked = draw_modal_submit_button(
        ui,
        Rect::from_min_size(
            Pos2::new(chrome.x0, y + 6.0),
            Vec2::new(chrome.field_w, 38.0),
        ),
        "pw_modal_save",
        "Save Password",
    );

    if chrome.dismiss {
        *modal_slot = None;
        return None;
    }

    if (clicked || enter) && modal.success.is_none() {
        if modal.old_password.is_empty()
            || modal.new_password.is_empty()
            || modal.confirm_password.is_empty()
        {
            modal.error = Some("Please fill in all fields.".to_owned());
            return None;
        }
        if modal.new_password != modal.confirm_password {
            modal.error = Some("New passwords do not match.".to_owned());
            return None;
        }
        if modal.new_password.chars().count() < crate::core::model::MIN_MASTER_PASSWORD_LEN {
            modal.error = Some(crate::core::model::VaultError::WeakPassword.to_string());
            return None;
        }
        modal.error = None;
        return Some((modal.old_password.clone(), modal.new_password.clone()));
    }

    None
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
        theme::palette().text_main,
    );
    let size = Vec2::new(galley.size().x + 32.0, 34.0);
    let rect = Rect::from_min_size(
        Pos2::new(right_center.x - size.x, right_center.y - size.y * 0.5),
        size,
    );
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let (bg, border) = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        (
            theme::palette().border_subtle,
            theme::palette().border_focus,
        )
    } else {
        (Color32::TRANSPARENT, theme::palette().border_strong)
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
            rect.center().y - galley.size().y * 0.5 - 1.0,
        ),
        galley,
        theme::palette().text_main,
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
        theme::palette().border_focus
    } else {
        theme::palette().border_strong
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
        theme::palette().text_main,
    );
    let ax = rect.right() - 16.0;
    let ay = rect.center().y;
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(ax - 4.0, ay - 2.0),
            Pos2::new(ax + 4.0, ay - 2.0),
            Pos2::new(ax, ay + 2.5),
        ],
        theme::palette().text_muted,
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
                .fill(theme::palette().bg_surface)
                .stroke(Stroke::new(1.0, theme::palette().border_strong))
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
                                theme::palette().bg_active,
                            );
                        } else if is_selected {
                            ui.painter().rect_filled(
                                opt_rect,
                                CornerRadius::same(6),
                                theme::palette().border_subtle,
                            );
                        }
                        ui.painter().text(
                            Pos2::new(opt_rect.left() + 8.0, opt_rect.center().y - 1.0),
                            Align2::LEFT_CENTER,
                            opt,
                            FontId::proportional(13.0),
                            theme::palette().text_main,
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
