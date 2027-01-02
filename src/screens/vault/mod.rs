mod forms;
mod rows;
mod settings;
mod sidebar;
mod state;

use eframe::egui::{
    self, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit, TextureHandle,
    Vec2,
};
use std::time::{Duration, Instant};
use zeroize::Zeroize;

use crate::components::{icons, navbar};
use crate::core::model::{EntryData, EntrySummary, SeedPhraseData, VaultSeedPhrase};
use crate::theme;

use forms::{draw_pass_form, draw_phrase_form};
use rows::draw_item_row;
use settings::draw_settings;
use sidebar::draw_sidebar;
use state::{HoldTarget, PassForm, PhraseForm, REVEAL_TIMEOUT_SECS};

pub use rows::{move_id, shorten_wallet_address};
pub use state::{VaultAction, VaultState};

fn tick_revealed(ctx: &egui::Context, slot: &mut Option<(i64, String, Instant)>) {
    let Some((_, _, revealed_at)) = slot.as_ref() else {
        return;
    };
    let elapsed = revealed_at.elapsed().as_secs_f64();
    if elapsed >= REVEAL_TIMEOUT_SECS {
        if let Some((_, mut secret, _)) = slot.take() {
            secret.zeroize();
        }
    } else {
        ctx.request_repaint_after(Duration::from_secs_f64(REVEAL_TIMEOUT_SECS - elapsed));
    }
}

pub fn draw(
    ui: &mut egui::Ui,
    rect: Rect,
    logo: &TextureHandle,
    state: &mut VaultState,
) -> VaultAction {
    tick_revealed(ui.ctx(), &mut state.revealed_entry);
    tick_revealed(ui.ctx(), &mut state.revealed_phrase);

    let sidebar_rect = Rect::from_min_size(rect.min, Vec2::new(state.sidebar_width, rect.height()));
    let main_rect = Rect::from_min_max(Pos2::new(sidebar_rect.right(), rect.top()), rect.max);

    let sidebar_action = draw_sidebar(ui, sidebar_rect, logo, state);
    let mut action = draw_main(ui, main_rect, state);
    action.add_profile = sidebar_action.add_profile;
    action.rename_profile = sidebar_action.rename_profile;
    action.delete_profile = sidebar_action.delete_profile;
    action.reorder_profiles = sidebar_action.reorder_profiles;

    let handle_rect = Rect::from_center_size(
        Pos2::new(sidebar_rect.right(), sidebar_rect.center().y),
        Vec2::new(8.0, sidebar_rect.height()),
    );
    let handle_resp = ui.interact(
        handle_rect,
        ui.scope_id().with("sidebar_resize"),
        Sense::drag(),
    );
    if handle_resp.hovered() || handle_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        ui.painter().line_segment(
            [
                Pos2::new(sidebar_rect.right(), sidebar_rect.top()),
                Pos2::new(sidebar_rect.right(), sidebar_rect.bottom()),
            ],
            Stroke::new(2.0, theme::palette().border_focus),
        );
    }
    if handle_resp.dragged() {
        state.sidebar_width = (state.sidebar_width + handle_resp.drag_delta().x)
            .clamp(theme::SIDEBAR_MIN_WIDTH, theme::SIDEBAR_WIDTH);
    }

    draw_error_toast(ui, main_rect, &mut state.error);

    action
}

fn draw_add_button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let bg = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().accent_hover
    } else {
        theme::palette().accent_primary
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg);
    let galley = p.layout_no_wrap(
        label.to_owned(),
        theme::bold_font(13.0),
        theme::palette().accent_btn_text,
    );
    let start_x = rect.center().x - (galley.size().x + 16.0) * 0.5;
    icons::paint_plus(
        p,
        Pos2::new(start_x + 5.0, rect.center().y),
        9.0,
        theme::palette().accent_btn_text,
    );
    p.galley(
        Pos2::new(
            start_x + 16.0,
            rect.center().y - galley.size().y * 0.5 - 1.0,
        ),
        galley,
        theme::palette().accent_btn_text,
    );
    resp.clicked()
}

fn draw_error_toast(ui: &egui::Ui, area: Rect, error: &mut Option<(String, Option<f64>)>) {
    let now = ui.input(|i| i.time);
    let Some((msg, started)) = error.as_mut() else {
        return;
    };
    let start = *started.get_or_insert(now);
    if now - start >= 2.5 {
        *error = None;
        return;
    }
    ui.ctx().request_repaint_after(Duration::from_millis(100));

    let p = ui.painter();
    let galley = p.layout_no_wrap(msg.clone(), FontId::proportional(13.0), theme::TEXT_ERROR);
    let pad = Vec2::new(16.0, 10.0);
    let size = galley.size() + pad * 2.0;
    let rect = Rect::from_min_size(
        Pos2::new(area.right() - size.x - 24.0, area.bottom() - size.y - 24.0),
        size,
    );
    p.rect_filled(rect, CornerRadius::same(10), theme::palette().bg_surface);
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, theme::TEXT_ERROR),
        StrokeKind::Inside,
    );
    p.galley(rect.min + pad, galley, theme::TEXT_ERROR);
}

fn draw_main(ui: &mut egui::Ui, rect: Rect, state: &mut VaultState) -> VaultAction {
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::palette().bg_content);

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme::NAVBAR_HEIGHT));
    navbar::draw_drag_region(ui, header_rect, "vault_header_drag");
    let mut action = VaultAction {
        lock_clicked: navbar::draw_window_controls(ui, header_rect, true),
        ..Default::default()
    };

    if state.settings_open {
        let (change_pw, move_db) = draw_settings(ui, rect, header_rect, state);
        action.change_password = change_pw;
        action.move_db = move_db;
        return action;
    }

    let controls_left = header_rect.right() - 230.0;
    let phrase_btn = Rect::from_center_size(
        Pos2::new(controls_left - 58.0, header_rect.center().y),
        Vec2::new(108.0, 32.0),
    );
    let pass_btn = Rect::from_center_size(
        Pos2::new(phrase_btn.left() - 56.0, header_rect.center().y),
        Vec2::new(96.0, 32.0),
    );

    if draw_add_button(ui, pass_btn, "add_pass_btn", "Add Pass") {
        state.phrase_form = None;
        state.pass_form = Some(PassForm::default());
        state.error = None;
    }
    if draw_add_button(ui, phrase_btn, "add_phrase_btn", "Add Phrase") {
        state.pass_form = None;
        state.phrase_form = Some(PhraseForm::default());
        state.error = None;
    }

    let search_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, header_rect.center().y - 16.0),
        Pos2::new(pass_btn.left() - 10.0, header_rect.center().y + 16.0),
    );
    if search_rect.width() > 80.0 {
        let sp = ui.painter();
        sp.rect_filled(
            search_rect,
            CornerRadius::same(8),
            theme::palette().bg_surface,
        );
        sp.rect_stroke(
            search_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, theme::palette().border_subtle),
            StrokeKind::Inside,
        );
        icons::paint_search_icon(
            sp,
            Pos2::new(search_rect.left() + 20.0, search_rect.center().y + 0.5),
            theme::palette().text_muted,
        );
        let text_rect = Rect::from_min_max(
            Pos2::new(search_rect.left() + 38.0, search_rect.top() - 2.0),
            Pos2::new(search_rect.right() - 12.0, search_rect.bottom() - 2.0),
        );
        let mut s_child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(text_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        s_child.add_sized(
            text_rect.size(),
            TextEdit::singleline(&mut state.search)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .align(egui::Align2::LEFT_CENTER)
                .font(FontId::proportional(14.0))
                .text_color(theme::palette().text_main)
                .hint_text(
                    egui::RichText::new(format!("Search in {}...", state.selected_profile))
                        .font(FontId::proportional(14.0))
                        .color(theme::palette().text_dim),
                ),
        );
    }

    let list_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, header_rect.bottom() + 8.0),
        Pos2::new(rect.right() - 32.0, rect.bottom() - 24.0),
    );
    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
    let width = list_rect.width();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut list_ui, |ui| {
            if let Some(form) = state.pass_form.as_mut() {
                let (save, cancel) = draw_pass_form(ui, width, form);
                if save && !form.website.trim().is_empty() && !form.password.is_empty() {
                    action.add_entry = Some(EntryData {
                        website: form.website.trim().to_owned(),
                        username: form.username.trim().to_owned(),
                        password: form.password.clone(),
                        profile: state.selected_profile.clone(),
                        icon: None,
                        color: None,
                    });
                    state.pass_form = None;
                } else if cancel {
                    state.pass_form = None;
                }
                ui.add_space(8.0);
            }

            if let Some(form) = state.phrase_form.as_mut() {
                let (save, cancel) = draw_phrase_form(ui, width, form);
                if save && !form.name.trim().is_empty() && !form.phrase.trim().is_empty() {
                    action.add_phrase = Some(SeedPhraseData {
                        name: form.name.trim().to_owned(),
                        phrase: form.phrase.trim().to_owned(),
                        profile: state.selected_profile.clone(),
                    });
                    state.phrase_form = None;
                } else if cancel {
                    state.phrase_form = None;
                }
                ui.add_space(8.0);
            }

            let query = state.search.trim().to_ascii_lowercase();
            let filtered_entries: Vec<EntrySummary> = state
                .entries
                .iter()
                .filter(|e| {
                    e.profile == state.selected_profile
                        && (query.is_empty()
                            || e.website.to_ascii_lowercase().contains(&query)
                            || e.username.to_ascii_lowercase().contains(&query))
                })
                .cloned()
                .collect();
            let filtered_phrases: Vec<VaultSeedPhrase> = state
                .phrases
                .iter()
                .filter(|p| {
                    p.profile == state.selected_profile
                        && (query.is_empty() || p.name.to_ascii_lowercase().contains(&query))
                })
                .cloned()
                .collect();

            if filtered_entries.is_empty()
                && filtered_phrases.is_empty()
                && state.pass_form.is_none()
                && state.phrase_form.is_none()
            {
                ui.add_space((list_rect.height() * 0.4).max(24.0));
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("No passwords yet. Click Add Pass or Add Phrase.")
                            .font(FontId::proportional(14.0))
                            .color(theme::palette().text_muted),
                    );
                });
                return;
            }

            let mut entry_drop: Option<(i64, i64, bool)> = None;
            for entry in &filtered_entries {
                if state
                    .editing_entry
                    .as_ref()
                    .is_some_and(|(id, _)| *id == entry.id)
                {
                    let mut close = false;
                    if let Some((id, form)) = state.editing_entry.as_mut() {
                        let (save, cancel) = draw_pass_form(ui, width, form);
                        if save && !form.website.trim().is_empty() && !form.password.is_empty() {
                            action.update_entry = Some((
                                *id,
                                EntryData {
                                    website: form.website.trim().to_owned(),
                                    username: form.username.trim().to_owned(),
                                    password: form.password.clone(),
                                    profile: entry.profile.clone(),
                                    icon: entry.icon.clone(),
                                    color: entry.color.clone(),
                                },
                            ));
                            close = true;
                        } else if cancel {
                            close = true;
                        }
                    }
                    if close {
                        state.editing_entry = None;
                    }
                    ui.add_space(8.0);
                    continue;
                }

                let revealed = state
                    .revealed_entry
                    .as_ref()
                    .filter(|(id, _, _)| *id == entry.id)
                    .map(|(_, pw, _)| pw.as_str());
                let (copy_secret, toggle, edit, delete, drop_above) = draw_item_row(
                    ui,
                    width,
                    HoldTarget::Entry(entry.id),
                    &entry.website,
                    &entry.username,
                    revealed.unwrap_or("••••••••••••"),
                    &mut state.holding_delete,
                    &mut state.holding_drag,
                    &mut state.dragging_item,
                );
                if copy_secret {
                    action.copy_entry_password = Some(entry.id);
                }
                if toggle {
                    action.toggle_reveal_entry = Some(entry.id);
                }
                if edit {
                    action.start_edit_entry = Some(entry.id);
                }
                if delete {
                    action.delete_entry = Some(entry.id);
                }
                if let Some((src, above)) = drop_above {
                    entry_drop = Some((src, entry.id, above));
                }
                ui.add_space(8.0);
            }
            if let Some((src_id, target_id, above)) = entry_drop {
                let ids: Vec<i64> = state.entries.iter().map(|e| e.id).collect();
                action.reorder_entries = move_id(&ids, src_id, target_id, above);
            }

            let mut phrase_drop: Option<(i64, i64, bool)> = None;
            for phrase in &filtered_phrases {
                if state
                    .editing_phrase
                    .as_ref()
                    .is_some_and(|(id, _)| *id == phrase.id)
                {
                    let mut close = false;
                    if let Some((id, form)) = state.editing_phrase.as_mut() {
                        let (save, cancel) = draw_phrase_form(ui, width, form);
                        if save && !form.name.trim().is_empty() && !form.phrase.trim().is_empty() {
                            action.update_phrase = Some((
                                *id,
                                SeedPhraseData {
                                    name: form.name.trim().to_owned(),
                                    phrase: form.phrase.trim().to_owned(),
                                    profile: phrase.profile.clone(),
                                },
                            ));
                            close = true;
                        } else if cancel {
                            close = true;
                        }
                    }
                    if close {
                        state.editing_phrase = None;
                    }
                    ui.add_space(8.0);
                    continue;
                }

                let revealed = state
                    .revealed_phrase
                    .as_ref()
                    .filter(|(id, _, _)| *id == phrase.id)
                    .map(|(_, text, _)| text.as_str());
                let (copy_secret, toggle, edit, delete, drop_above) = draw_item_row(
                    ui,
                    width,
                    HoldTarget::Phrase(phrase.id),
                    &phrase.name,
                    "",
                    revealed.unwrap_or("•••• •••• •••• ••••"),
                    &mut state.holding_delete,
                    &mut state.holding_drag,
                    &mut state.dragging_item,
                );
                if copy_secret {
                    action.copy_phrase = Some(phrase.id);
                }
                if toggle {
                    action.toggle_reveal_phrase = Some(phrase.id);
                }
                if edit {
                    action.start_edit_phrase = Some(phrase.id);
                }
                if delete {
                    action.delete_phrase = Some(phrase.id);
                }
                if let Some((src, above)) = drop_above {
                    phrase_drop = Some((src, phrase.id, above));
                }
                ui.add_space(8.0);
            }
            if let Some((src_id, target_id, above)) = phrase_drop {
                let ids: Vec<i64> = state.phrases.iter().map(|p| p.id).collect();
                action.reorder_phrases = move_id(&ids, src_id, target_id, above);
            }

            if ui.input(|i| i.pointer.any_released()) {
                state.dragging_item = None;
                state.holding_drag = None;
            }
        });

    action
}
