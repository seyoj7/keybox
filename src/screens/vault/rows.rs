use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::components::icons::{
    paint_clipped_text, paint_eye_icon, paint_pencil_icon, paint_trash_icon,
};
use crate::theme;

use super::state::{
    HOLD_ITEM_DELETE_SECS, HOLD_PROFILE_DELETE_SECS, HOLD_ROW_DRAG_SECS, HoldTarget,
};

pub fn shorten_wallet_address(addr: &str) -> String {
    let trimmed = addr.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 9 {
        return trimmed.to_owned();
    }
    let start: String = chars[..4].iter().collect();
    let end: String = chars[chars.len() - 5..].iter().collect();
    format!("{start}...{end}")
}

pub(super) fn move_item<T: PartialEq + Clone>(
    items: &[T],
    src: &T,
    target: &T,
    above: bool,
) -> Option<Vec<T>> {
    if src == target {
        return None;
    }
    let mut next: Vec<T> = items.iter().filter(|item| *item != src).cloned().collect();
    let pos = next.iter().position(|item| item == target)?;
    let insert_at = if above { pos } else { pos + 1 };
    next.insert(insert_at, src.clone());
    (next != items).then_some(next)
}

pub fn move_id(ids: &[i64], src: i64, target: i64, above: bool) -> Option<Vec<i64>> {
    move_item(ids, &src, &target, above)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_item_row(
    ui: &mut egui::Ui,
    width: f32,
    target: HoldTarget,
    title: &str,
    subtitle: &str,
    secret_display: &str,
    holding_delete: &mut Option<(HoldTarget, f64)>,
    holding_drag: &mut Option<(HoldTarget, f64)>,
    dragging_item: &mut Option<HoldTarget>,
) -> (bool, bool, bool, bool, Option<(i64, bool)>) {
    let id = match target {
        HoldTarget::Entry(i) => ("entry", i),
        HoldTarget::Phrase(i) => ("phrase", i),
        HoldTarget::Profile(i) => ("profile", i as i64),
    };
    let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::click_and_drag());

    let now = ui.input(|i| i.time);
    let pointer_down = resp.is_pointer_button_down_on();
    if dragging_item.is_none() {
        let is_this_holding = holding_drag.is_some_and(|(t, _)| t == target);
        if pointer_down && !is_this_holding {
            *holding_drag = Some((target, now));
            ui.ctx().request_repaint();
        } else if !pointer_down && is_this_holding {
            *holding_drag = None;
        } else if let Some((t, start)) = *holding_drag
            && t == target
            && pointer_down
        {
            if now - start >= HOLD_ROW_DRAG_SECS {
                *dragging_item = Some(target);
                *holding_drag = None;
            } else {
                ui.ctx().request_repaint();
            }
        }
    }
    let is_dragging_self = *dragging_item == Some(target);
    if is_dragging_self || holding_drag.is_some_and(|(t, _)| t == target) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let mut drop_event: Option<(i64, bool)> = None;
    let mut drop_line_y: Option<f32> = None;
    if let (Some(src), Some(ptr)) = (*dragging_item, ui.input(|i| i.pointer.hover_pos()))
        && src != target
        && row_rect.contains(ptr)
    {
        let src_same_kind = match (src, target) {
            (HoldTarget::Entry(sid), HoldTarget::Entry(_)) => Some(sid),
            (HoldTarget::Phrase(sid), HoldTarget::Phrase(_)) => Some(sid),
            _ => None,
        };
        if let Some(src_id) = src_same_kind {
            let above = ptr.y < row_rect.center().y;
            drop_line_y = Some(if above {
                row_rect.top() - 4.0
            } else {
                row_rect.bottom() + 4.0
            });
            if ui.input(|i| i.pointer.any_released()) {
                drop_event = Some((src_id, above));
            }
        }
    }

    let border = if is_dragging_self {
        theme::palette().border_focus
    } else if resp.hovered() {
        theme::palette().border_medium
    } else {
        theme::palette().border_subtle
    };
    let rp = ui.painter();
    rp.rect_filled(
        row_rect,
        CornerRadius::same(12),
        theme::palette().bg_surface,
    );
    rp.rect_stroke(
        row_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    if let Some(y) = drop_line_y {
        rp.line_segment(
            [
                Pos2::new(row_rect.left(), y),
                Pos2::new(row_rect.right(), y),
            ],
            Stroke::new(2.0, theme::palette().accent_primary),
        );
    }

    let icon_rect = Rect::from_center_size(
        Pos2::new(row_rect.left() + 34.0, row_rect.center().y),
        Vec2::splat(32.0),
    );
    rp.rect_filled(
        icon_rect,
        CornerRadius::same(8),
        theme::palette().border_subtle,
    );
    let initial = title
        .chars()
        .next()
        .unwrap_or('?')
        .to_ascii_uppercase()
        .to_string();
    rp.text(
        Pos2::new(icon_rect.center().x, icon_rect.center().y - 2.0),
        Align2::CENTER_CENTER,
        initial,
        theme::bold_font(14.0),
        theme::palette().text_main,
    );

    let cy = row_rect.center().y;
    let del_cx = row_rect.right() - 24.0;
    let del_rect = Rect::from_center_size(Pos2::new(del_cx, cy), Vec2::splat(28.0));
    let edit_rect = Rect::from_center_size(Pos2::new(del_cx - 34.0, cy), Vec2::splat(26.0));
    let eye_rect = Rect::from_center_size(Pos2::new(del_cx - 68.0, cy), Vec2::splat(26.0));

    let content_left = icon_rect.right() + 18.0;
    let content_right = eye_rect.left() - 16.0;
    let content_w = (content_right - content_left).max(60.0);
    let col_gap = 12.0;
    let title_w = 115.0_f32.min(content_w * 0.26).max(20.0);
    let field_w = ((content_w - title_w - col_gap * 2.0) * 0.5).max(20.0);

    let display_title = if subtitle.is_empty() {
        shorten_wallet_address(title)
    } else {
        title.to_owned()
    };
    paint_clipped_text(
        rp,
        Pos2::new(content_left, cy - 0.5),
        title_w,
        &display_title,
        theme::bold_font(15.0),
        theme::palette().text_main,
        false,
    );
    let mut copy_secret = false;
    if !subtitle.is_empty() {
        let user_cx = content_left + title_w + col_gap + field_w * 0.5;
        let secret_cx = content_left + title_w + col_gap * 2.0 + field_w * 1.5;

        let user_rect = Rect::from_center_size(Pos2::new(user_cx, cy), Vec2::new(field_w, 28.0));
        let user_resp = ui
            .interact(
                user_rect,
                ui.scope_id().with((id, "copy_user")),
                Sense::click(),
            )
            .on_hover_text("Click to copy username");
        let user_col = if user_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::palette().text_main
        } else {
            theme::palette().text_muted
        };
        if user_resp.clicked() {
            ui.ctx().copy_text(subtitle.to_owned());
        }

        let secret_rect =
            Rect::from_center_size(Pos2::new(secret_cx, cy), Vec2::new(field_w, 28.0));
        let secret_resp = ui
            .interact(
                secret_rect,
                ui.scope_id().with((id, "copy_secret")),
                Sense::click(),
            )
            .on_hover_text("Click to copy password");
        if secret_resp.clicked() {
            copy_secret = true;
        }
        let secret_col = if secret_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::palette().text_main
        } else {
            theme::palette().text_muted
        };

        let rp = ui.painter();
        paint_clipped_text(
            rp,
            Pos2::new(user_cx, cy - 2.0),
            field_w,
            subtitle,
            FontId::proportional(14.0),
            user_col,
            true,
        );
        paint_clipped_text(
            rp,
            Pos2::new(secret_cx, cy + 0.5),
            field_w,
            secret_display,
            FontId::monospace(12.5),
            secret_col,
            true,
        );
    } else {
        let addr_rect =
            Rect::from_min_size(Pos2::new(content_left, cy - 14.0), Vec2::new(title_w, 28.0));
        let addr_resp = ui
            .interact(
                addr_rect,
                ui.scope_id().with((id, "copy_addr")),
                Sense::click(),
            )
            .on_hover_text("Click to copy wallet address");
        if addr_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if addr_resp.clicked() {
            ui.ctx().copy_text(title.to_owned());
        }

        let phrase_left = content_left + title_w + col_gap;
        let phrase_w = (content_right - phrase_left).max(20.0);
        let phrase_rect =
            Rect::from_min_size(Pos2::new(phrase_left, cy - 14.0), Vec2::new(phrase_w, 28.0));
        let phrase_resp = ui
            .interact(
                phrase_rect,
                ui.scope_id().with((id, "copy_phrase")),
                Sense::click(),
            )
            .on_hover_text("Click to copy seed phrase");
        if phrase_resp.clicked() {
            copy_secret = true;
        }
        let phrase_col = if phrase_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::palette().text_main
        } else {
            theme::palette().text_muted
        };
        paint_clipped_text(
            ui.painter(),
            Pos2::new(phrase_left + phrase_w * 0.5, cy + 0.5),
            phrase_w,
            secret_display,
            FontId::monospace(12.5),
            phrase_col,
            true,
        );
    }

    let eye_resp = ui.interact(eye_rect, ui.scope_id().with((id, "eye")), Sense::click());
    let eye_col = if eye_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().text_main
    } else {
        theme::palette().text_muted
    };
    paint_eye_icon(
        ui.painter(),
        eye_rect.center(),
        15.6,
        !secret_display.starts_with('•'),
        eye_col,
    );

    let edit_resp = ui
        .interact(edit_rect, ui.scope_id().with((id, "edit")), Sense::click())
        .on_hover_text("Edit");
    let edit_col = if edit_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().text_main
    } else {
        theme::palette().text_muted
    };
    paint_pencil_icon(ui.painter(), edit_rect.center(), edit_col);

    let del_clicked = draw_hold_delete_button(ui, del_rect, target, id, holding_delete);
    if is_dragging_self {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (
        copy_secret,
        eye_resp.clicked(),
        edit_resp.clicked(),
        del_clicked,
        drop_event,
    )
}

pub(super) fn draw_hold_delete_button(
    ui: &mut egui::Ui,
    rect: Rect,
    target: HoldTarget,
    id: (&str, i64),
    holding_delete: &mut Option<(HoldTarget, f64)>,
) -> bool {
    let (hold_secs, tip) = match target {
        HoldTarget::Profile(_) => (HOLD_PROFILE_DELETE_SECS, "Hold 2.5 seconds to delete"),
        HoldTarget::Entry(_) | HoldTarget::Phrase(_) => {
            (HOLD_ITEM_DELETE_SECS, "Hold 2.5 seconds to delete")
        }
    };
    let resp = ui
        .interact(
            rect,
            ui.scope_id().with((id, "del")),
            Sense::click_and_drag(),
        )
        .on_hover_text(tip);
    let now = ui.input(|i| i.time);
    let pointer_down = resp.is_pointer_button_down_on();
    let is_this_holding = holding_delete.is_some_and(|(t, _)| t == target);

    if pointer_down && !is_this_holding {
        *holding_delete = Some((target, now));
    } else if !pointer_down && is_this_holding {
        *holding_delete = None;
    }

    let progress = match *holding_delete {
        Some((t, start)) if t == target && pointer_down => {
            ui.ctx().request_repaint();
            ((now - start) / hold_secs).clamp(0.0, 1.0) as f32
        }
        _ => 0.0,
    };

    let holding = progress > 0.0;
    let c = rect.center();
    let r = rect.width() * 0.5 * if holding { 1.08 } else { 1.0 };
    let p = ui.painter();

    if holding {
        p.circle_filled(c, r, theme::DELETE_BG_HOLD);
        p.circle_stroke(c, r - 1.1, Stroke::new(2.2, theme::DELETE_RING_BG));

        let steps = ((progress * 48.0).ceil() as usize).max(2);
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let frac = (i as f32 / steps as f32) * progress;
                let angle = -std::f32::consts::FRAC_PI_2 + frac * std::f32::consts::TAU;
                Pos2::new(c.x + angle.cos() * (r - 1.1), c.y + angle.sin() * (r - 1.1))
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(2.2, theme::TEXT_ERROR)));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    } else if resp.hovered() {
        p.circle_filled(c, r, theme::DELETE_BG_HOVER);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let icon_col = if holding || resp.hovered() {
        theme::TEXT_ERROR
    } else {
        theme::palette().text_muted
    };
    let icon_scale = if holding { 0.9 } else { 1.0 };
    paint_trash_icon(p, c, icon_scale, icon_col);

    if progress >= 1.0 {
        *holding_delete = None;
        return true;
    }
    false
}
