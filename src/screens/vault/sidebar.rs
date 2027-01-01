use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Vec2,
};

use crate::components::navbar;
use crate::theme;

use super::icons::{paint_gear, paint_pencil_icon, paint_plus};
use super::rows::draw_hold_delete_button;
use super::{HoldTarget, VaultState};

pub(super) fn draw_sidebar(
    ui: &mut egui::Ui,
    rect: Rect,
    logo: &TextureHandle,
    state: &mut VaultState,
) -> (
    Option<String>,
    Option<(String, String)>,
    Option<String>,
    Option<Vec<String>>,
) {
    let mut add_profile = None;
    let mut rename_profile = None;
    let mut delete_profile = None;
    let mut reorder_profiles = None;
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, theme::BG_SIDEBAR);
    p.line_segment(
        [
            Pos2::new(rect.right(), rect.top()),
            Pos2::new(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );

    let brand_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme::NAVBAR_HEIGHT));
    navbar::draw_drag_region(ui, brand_rect, "sidebar_drag");
    navbar::draw_brand(ui, brand_rect, logo);

    let nav_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 16.0, brand_rect.bottom() + 8.0),
        Pos2::new(rect.right() - 16.0, rect.bottom() - 72.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(nav_rect));

    let (hdr_rect, _) =
        child.allocate_exact_size(Vec2::new(nav_rect.width(), 24.0), Sense::hover());
    child.painter().text(
        Pos2::new(hdr_rect.left() + 12.0, hdr_rect.center().y),
        Align2::LEFT_CENTER,
        "PROFILES",
        theme::bold_font(11.5),
        theme::TEXT_MUTED,
    );
    let plus_rect = Rect::from_center_size(
        Pos2::new(hdr_rect.right() - 10.0, hdr_rect.center().y),
        Vec2::splat(20.0),
    );
    let plus_resp = child.interact(
        plus_rect,
        child.scope_id().with("add_profile_btn"),
        Sense::click(),
    );
    let plus_col = if plus_resp.hovered() {
        child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
    };
    paint_plus(child.painter(), plus_rect.center(), 10.0, plus_col);
    if plus_resp.clicked() {
        state.new_profile_name = Some(String::new());
    }
    child.add_space(6.0);

    if let Some(name) = state.new_profile_name.as_mut() {
        let (row_rect, _) =
            child.allocate_exact_size(Vec2::new(nav_rect.width(), 34.0), Sense::hover());
        child
            .painter()
            .rect_filled(row_rect, CornerRadius::same(8), theme::BG_INPUT);
        child.painter().rect_stroke(
            row_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, theme::BORDER_FOCUS),
            StrokeKind::Inside,
        );
        let save_rect = Rect::from_center_size(
            Pos2::new(row_rect.right() - 18.0, row_rect.center().y),
            Vec2::splat(24.0),
        );
        let save_resp = child
            .interact(
                save_rect,
                child.scope_id().with("save_new_profile_btn"),
                Sense::click(),
            )
            .on_hover_text("Save");
        let save_bg = if save_resp.hovered() {
            child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::ACCENT_HOVER
        } else {
            theme::ACCENT_PRIMARY
        };
        let sp = child.painter();
        sp.rect_filled(save_rect, CornerRadius::same(6), save_bg);
        let c = save_rect.center();
        sp.add(egui::Shape::line(
            vec![
                Pos2::new(c.x - 4.5, c.y + 0.5),
                Pos2::new(c.x - 1.5, c.y + 3.5),
                Pos2::new(c.x + 5.0, c.y - 3.0),
            ],
            Stroke::new(1.9, theme::ACCENT_BTN_TEXT),
        ));

        let inner = Rect::from_min_max(
            Pos2::new(row_rect.left() + 10.0, row_rect.top()),
            Pos2::new(save_rect.left() - 6.0, row_rect.bottom()),
        );
        let input_id = child.scope_id().with("new_profile_input");
        let enter_before = child.memory(|m| m.has_focus(input_id))
            && child.input(|i| i.key_pressed(egui::Key::Enter));
        let mut p_ui = child.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let resp = p_ui.add_sized(
            inner.size(),
            TextEdit::singleline(name)
                .id(input_id)
                .frame(egui::Frame::NONE)
                .align(egui::Align2::LEFT_CENTER)
                .font(FontId::proportional(13.0))
                .text_color(theme::TEXT_MAIN)
                .hint_text(
                    egui::RichText::new("Profile name")
                        .font(FontId::proportional(13.0))
                        .color(theme::TEXT_DIM),
                ),
        );
        let enter = enter_before
            || (resp.lost_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)));
        let esc = child.input(|i| i.key_pressed(egui::Key::Escape));
        let clicked_outside = !plus_resp.clicked()
            && !save_resp.clicked()
            && child.input(|i| i.pointer.any_pressed())
            && !child.rect_contains_pointer(row_rect);
        if (enter || save_resp.clicked()) && !name.trim().is_empty() {
            add_profile = Some(name.trim().to_owned());
            state.new_profile_name = None;
        } else if esc || clicked_outside {
            state.new_profile_name = None;
        }
        child.add_space(6.0);
    }

    let profile_names = state.profiles.clone();
    let mut profile_drop: Option<(String, String, bool)> = None;
    for (idx, profile_name) in profile_names.iter().enumerate() {
        let is_editing_this = state
            .editing_profile
            .as_ref()
            .is_some_and(|(orig, _)| orig == profile_name);
        if is_editing_this {
            let (row_rect, _) =
                child.allocate_exact_size(Vec2::new(nav_rect.width(), 40.0), Sense::hover());
            child
                .painter()
                .rect_filled(row_rect, CornerRadius::same(8), theme::BG_ACTIVE);
            child.painter().rect_stroke(
                row_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, theme::BORDER_FOCUS),
                StrokeKind::Inside,
            );

            let save_rect = Rect::from_center_size(
                Pos2::new(row_rect.right() - 20.0, row_rect.center().y),
                Vec2::splat(26.0),
            );
            let save_resp = child
                .interact(
                    save_rect,
                    child.scope_id().with(("save_profile_btn", idx)),
                    Sense::click(),
                )
                .on_hover_text("Save");
            let save_bg = if save_resp.hovered() {
                child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                theme::ACCENT_HOVER
            } else {
                theme::ACCENT_PRIMARY
            };
            let sp = child.painter();
            sp.rect_filled(save_rect, CornerRadius::same(6), save_bg);
            let c = save_rect.center();
            sp.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - 5.0, c.y + 0.5),
                    Pos2::new(c.x - 1.5, c.y + 4.0),
                    Pos2::new(c.x + 5.5, c.y - 3.5),
                ],
                Stroke::new(2.0, theme::ACCENT_BTN_TEXT),
            ));

            let input_rect = Rect::from_min_max(
                Pos2::new(row_rect.left() + 10.0, row_rect.top() + 5.0),
                Pos2::new(save_rect.left() - 8.0, row_rect.bottom() - 5.0),
            );
            let mut close_edit = false;
            if let Some((orig, draft)) = state.editing_profile.as_mut() {
                let input_id = child.scope_id().with(("edit_profile", idx));
                let enter_before = child.memory(|m| m.has_focus(input_id))
                    && child.input(|i| i.key_pressed(egui::Key::Enter));
                let mut e_ui = child.new_child(
                    egui::UiBuilder::new()
                        .max_rect(input_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                let resp = e_ui.add_sized(
                    input_rect.size(),
                    TextEdit::singleline(draft)
                        .id(input_id)
                        .frame(egui::Frame::NONE)
                        .align(egui::Align2::LEFT_CENTER)
                        .font(FontId::proportional(13.5))
                        .text_color(theme::TEXT_MAIN),
                );
                let enter = enter_before
                    || (resp.lost_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)));
                let esc = child.input(|i| i.key_pressed(egui::Key::Escape));
                if (enter || save_resp.clicked()) && !draft.trim().is_empty() {
                    rename_profile = Some((orig.clone(), draft.trim().to_owned()));
                    close_edit = true;
                } else if esc {
                    close_edit = true;
                }
            }
            if close_edit {
                state.editing_profile = None;
            }
            child.add_space(4.0);
            continue;
        }

        let count = state
            .entries
            .iter()
            .filter(|e| e.profile == *profile_name)
            .count()
            + state
                .phrases
                .iter()
                .filter(|p| p.profile == *profile_name)
                .count();
        let (row_rect, resp) =
            child.allocate_exact_size(Vec2::new(nav_rect.width(), 40.0), Sense::click_and_drag());
        if resp.drag_started_by(egui::PointerButton::Primary) {
            state.dragging_profile = Some(profile_name.clone());
        }
        let is_dragging_self = state.dragging_profile.as_deref() == Some(profile_name.as_str());
        if is_dragging_self {
            child.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }

        let mut drop_line_y: Option<f32> = None;
        if let (Some(src), Some(ptr)) = (
            &state.dragging_profile,
            child.input(|i| i.pointer.hover_pos()),
        ) && src != profile_name
            && row_rect.contains(ptr)
        {
            let above = ptr.y < row_rect.center().y;
            drop_line_y = Some(if above {
                row_rect.top() - 2.0
            } else {
                row_rect.bottom() + 2.0
            });
            if child.input(|i| i.pointer.any_released()) {
                profile_drop = Some((src.clone(), profile_name.clone(), above));
            }
        }

        let active = !state.settings_open && state.selected_profile == *profile_name;
        let bg = if active {
            theme::BG_ACTIVE
        } else if resp.hovered() {
            theme::BORDER_SUBTLE
        } else {
            Color32::TRANSPARENT
        };
        if resp.hovered() && !is_dragging_self {
            child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.select_profile(profile_name);
        }

        let cp = child.painter();
        cp.rect_filled(row_rect, CornerRadius::same(8), bg);
        if is_dragging_self {
            cp.rect_stroke(
                row_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, theme::BORDER_FOCUS),
                StrokeKind::Inside,
            );
        }
        if let Some(y) = drop_line_y {
            cp.line_segment(
                [
                    Pos2::new(row_rect.left(), y),
                    Pos2::new(row_rect.right(), y),
                ],
                Stroke::new(2.0, theme::ACCENT_PRIMARY),
            );
        }
        let icon_rect = Rect::from_center_size(
            Pos2::new(row_rect.left() + 24.0, row_rect.center().y),
            Vec2::splat(24.0),
        );
        let color = theme::PROFILE_COLORS[idx % theme::PROFILE_COLORS.len()];
        cp.rect_filled(icon_rect, CornerRadius::same(6), color);
        let initial = profile_name
            .chars()
            .next()
            .unwrap_or('?')
            .to_ascii_uppercase()
            .to_string();
        cp.text(
            Pos2::new(icon_rect.center().x, icon_rect.center().y - 1.5),
            Align2::CENTER_CENTER,
            initial,
            theme::bold_font(13.5),
            theme::TEXT_MAIN,
        );
        let fg = if active || resp.hovered() {
            theme::TEXT_MAIN
        } else {
            theme::TEXT_MUTED
        };
        cp.text(
            Pos2::new(icon_rect.right() + 12.0, row_rect.center().y - 1.5),
            Align2::LEFT_CENTER,
            profile_name,
            FontId::proportional(14.0),
            fg,
        );
        cp.text(
            Pos2::new(row_rect.right() - 12.0, row_rect.center().y - 1.5),
            Align2::RIGHT_CENTER,
            count.to_string(),
            FontId::proportional(12.0),
            fg,
        );

        let is_default = profile_name.eq_ignore_ascii_case("Default");
        let del_rect = Rect::from_center_size(
            Pos2::new(row_rect.right() - 36.0, row_rect.center().y),
            Vec2::splat(22.0),
        );
        let edit_x = if is_default {
            row_rect.right() - 36.0
        } else {
            del_rect.left() - 12.0
        };
        let edit_rect =
            Rect::from_center_size(Pos2::new(edit_x, row_rect.center().y), Vec2::splat(22.0));
        let is_holding_this = state
            .holding_delete
            .is_some_and(|(t, _)| t == HoldTarget::Profile(idx));
        let show_actions = resp.hovered()
            || is_holding_this
            || child.rect_contains_pointer(edit_rect)
            || (!is_default && child.rect_contains_pointer(del_rect));

        if show_actions {
            let edit_resp = child
                .interact(
                    edit_rect,
                    child.scope_id().with(("edit_profile_btn", idx)),
                    Sense::click(),
                )
                .on_hover_text("Rename profile");
            let edit_col = if edit_resp.hovered() {
                child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                theme::TEXT_MAIN
            } else {
                theme::TEXT_MUTED
            };
            paint_pencil_icon(child.painter(), edit_rect.center(), edit_col);
            if edit_resp.clicked() {
                state.editing_profile = Some((profile_name.clone(), profile_name.clone()));
            }

            if !is_default
                && draw_hold_delete_button(
                    &mut child,
                    del_rect,
                    HoldTarget::Profile(idx),
                    ("profile", idx as i64),
                    &mut state.holding_delete,
                )
            {
                delete_profile = Some(profile_name.clone());
            }
        }
        child.add_space(4.0);
    }
    if let Some((src, target, above)) = profile_drop {
        let mut next: Vec<String> = state
            .profiles
            .iter()
            .filter(|p| **p != src)
            .cloned()
            .collect();
        if let Some(pos) = next.iter().position(|p| *p == target) {
            next.insert(if above { pos } else { pos + 1 }, src);
            if next != state.profiles {
                reorder_profiles = Some(next);
            }
        }
    }
    if child.input(|i| i.pointer.any_released()) {
        state.dragging_profile = None;
    }

    let settings_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 16.0, rect.bottom() - 62.0),
        Vec2::new(rect.width() - 32.0, 40.0),
    );
    let s_resp = ui.interact(
        settings_rect,
        ui.scope_id().with("nav_settings"),
        Sense::click(),
    );
    if s_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if s_resp.clicked() {
        state.settings_open = true;
    }
    let s_bg = if state.settings_open {
        theme::BG_ACTIVE
    } else if s_resp.hovered() {
        theme::BORDER_SUBTLE
    } else {
        Color32::TRANSPARENT
    };
    let s_fg = if state.settings_open || s_resp.hovered() {
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
    };
    let p = ui.painter();
    p.rect_filled(settings_rect, CornerRadius::same(8), s_bg);
    paint_gear(
        p,
        Pos2::new(settings_rect.left() + 21.0, settings_rect.center().y),
        s_fg,
    );
    p.text(
        Pos2::new(settings_rect.left() + 42.0, settings_rect.center().y - 1.5),
        Align2::LEFT_CENTER,
        "Settings",
        theme::bold_font(14.0),
        s_fg,
    );

    (
        add_profile,
        rename_profile,
        delete_profile,
        reorder_profiles,
    )
}
