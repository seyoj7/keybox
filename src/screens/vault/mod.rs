mod icons;
mod rows;
mod settings;
mod sidebar;

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Vec2,
};

use crate::components::navbar;
use crate::core::model::{
    EntryData, EntrySummary, SeedPhraseData, SeedPhraseEntry, VaultEntry, VaultSeedPhrase,
};
use crate::theme;
use std::time::{Duration, Instant};
use zeroize::Zeroize;

use icons::{draw_add_button, paint_search_icon};
use rows::draw_item_row;
use settings::draw_settings;
use sidebar::draw_sidebar;

pub use rows::{move_id, shorten_wallet_address};
#[derive(Default)]
pub struct VaultAction {
    pub lock_clicked: bool,
    pub add_profile: Option<String>,
    pub rename_profile: Option<(String, String)>,
    pub delete_profile: Option<String>,
    pub reorder_profiles: Option<Vec<String>>,
    pub add_entry: Option<EntryData>,
    pub start_edit_entry: Option<i64>,
    pub update_entry: Option<(i64, EntryData)>,
    pub add_phrase: Option<SeedPhraseData>,
    pub start_edit_phrase: Option<i64>,
    pub update_phrase: Option<(i64, SeedPhraseData)>,
    pub delete_entry: Option<i64>,
    pub delete_phrase: Option<i64>,
    pub toggle_reveal_entry: Option<i64>,
    pub toggle_reveal_phrase: Option<i64>,
    pub copy_entry_password: Option<i64>,
    pub copy_phrase: Option<i64>,
    pub reorder_entries: Option<Vec<i64>>,
    pub reorder_phrases: Option<Vec<i64>>,
    pub change_password: Option<(String, String)>,
    pub move_db: Option<String>,
}

#[derive(Default)]
pub(super) struct PasswordModal {
    pub old_password: String,
    pub new_password: String,
    pub confirm_password: String,
    pub error: Option<String>,
    pub success: Option<(String, Option<f64>)>,
}

#[derive(Default)]
pub(super) struct DbLocationModal {
    pub new_path: String,
    pub error: Option<String>,
    pub success: Option<(String, Option<f64>)>,
}

#[derive(Default)]
struct PassForm {
    website: String,
    username: String,
    password: String,
}

#[derive(Default)]
struct PhraseForm {
    name: String,
    phrase: String,
}

pub(super) const HOLD_ITEM_DELETE_SECS: f64 = 2.5;
pub(super) const HOLD_PROFILE_DELETE_SECS: f64 = 2.5;
pub(super) const HOLD_ROW_DRAG_SECS: f64 = 0.2;
const REVEAL_TIMEOUT_SECS: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HoldTarget {
    Entry(i64),
    Phrase(i64),
    Profile(usize),
}

pub struct VaultState {
    pub(super) profiles: Vec<String>,
    pub(super) selected_profile: String,
    pub(super) new_profile_name: Option<String>,
    pub(super) editing_profile: Option<(String, String)>,
    pub(super) entries: Vec<EntrySummary>,
    pub(super) phrases: Vec<VaultSeedPhrase>,
    search: String,
    pub(super) settings_open: bool,
    pub(super) open_dropdown: Option<&'static str>,
    pub(super) auto_lock: &'static str,
    pub(super) theme: &'static str,
    sidebar_width: f32,
    pub(super) vault_path: String,
    pub(super) password_modal: Option<PasswordModal>,
    pub(super) db_location_modal: Option<DbLocationModal>,
    pass_form: Option<PassForm>,
    phrase_form: Option<PhraseForm>,
    editing_entry: Option<(i64, PassForm)>,
    editing_phrase: Option<(i64, PhraseForm)>,
    revealed_entry: Option<(i64, String, Instant)>,
    revealed_phrase: Option<(i64, String, Instant)>,
    pub(super) holding_delete: Option<(HoldTarget, f64)>,
    pub(super) holding_drag: Option<(HoldTarget, f64)>,
    pub(super) dragging_item: Option<HoldTarget>,
    pub(super) dragging_profile: Option<String>,
    error: Option<(String, Option<f64>)>,
}

impl Default for VaultState {
    fn default() -> Self {
        Self {
            profiles: vec!["Default".to_owned()],
            selected_profile: "Default".to_owned(),
            new_profile_name: None,
            editing_profile: None,
            entries: Vec::new(),
            phrases: Vec::new(),
            search: String::new(),
            settings_open: false,
            open_dropdown: None,
            auto_lock: "5 minutes",
            theme: "System",
            sidebar_width: theme::SIDEBAR_WIDTH,
            vault_path: String::new(),
            password_modal: None,
            db_location_modal: None,
            pass_form: None,
            phrase_form: None,
            editing_entry: None,
            editing_phrase: None,
            revealed_entry: None,
            revealed_phrase: None,
            holding_delete: None,
            holding_drag: None,
            dragging_item: None,
            dragging_profile: None,
            error: None,
        }
    }
}

impl VaultState {
    pub fn with_sidebar_width(mut self, width: f32) -> Self {
        self.sidebar_width = width.clamp(theme::SIDEBAR_MIN_WIDTH, theme::SIDEBAR_WIDTH);
        self
    }

    pub fn sidebar_width(&self) -> f32 {
        self.sidebar_width
    }

    pub fn with_auto_lock(mut self, value: Option<&str>) -> Self {
        self.auto_lock = match value {
            Some("5 minutes") => "5 minutes",
            Some("15 minutes") => "15 minutes",
            Some("1 hour") => "1 hour",
            Some("Never") => "Never",
            _ => "5 minutes",
        };
        self
    }

    pub fn auto_lock(&self) -> &'static str {
        self.auto_lock
    }

    pub fn with_theme(mut self, value: Option<&str>) -> Self {
        self.theme = match value {
            Some("Dark") => "Dark",
            Some("Light") => "Light",
            Some("System") => "System",
            _ => "System",
        };
        self
    }

    pub fn theme(&self) -> &'static str {
        self.theme
    }

    pub fn with_vault_path(mut self, path: String) -> Self {
        self.vault_path = path;
        self
    }

    pub fn set_vault_path(&mut self, path: String) {
        self.vault_path = path;
    }

    pub fn set_db_modal_error(&mut self, msg: String) {
        if let Some(modal) = self.db_location_modal.as_mut() {
            modal.success = None;
            modal.error = Some(msg);
        }
    }

    pub fn set_db_modal_success(&mut self, msg: String) {
        if let Some(modal) = self.db_location_modal.as_mut() {
            modal.error = None;
            modal.success = Some((msg, None));
        }
    }

    pub fn auto_lock_secs(&self) -> Option<f64> {
        match self.auto_lock {
            "5 minutes" => Some(5.0 * 60.0),
            "15 minutes" => Some(15.0 * 60.0),
            "1 hour" => Some(60.0 * 60.0),
            "Never" => None,
            _ => Some(5.0 * 60.0),
        }
    }

    pub fn set_items(
        &mut self,
        entries: Vec<EntrySummary>,
        phrases: Vec<VaultSeedPhrase>,
        saved_profiles: &[String],
    ) {
        let mut profiles = Vec::new();
        for name in saved_profiles {
            if !name.is_empty()
                && !profiles
                    .iter()
                    .any(|p: &String| p.eq_ignore_ascii_case(name))
            {
                profiles.push(name.clone());
            }
        }
        if !profiles.iter().any(|p| p.eq_ignore_ascii_case("Default")) {
            profiles.insert(0, "Default".to_owned());
        }
        for name in entries
            .iter()
            .map(|e| &e.profile)
            .chain(phrases.iter().map(|p| &p.profile))
        {
            if !name.is_empty() && !profiles.iter().any(|p| p.eq_ignore_ascii_case(name)) {
                profiles.push(name.clone());
            }
        }
        self.profiles = profiles;
        if !self.profiles.iter().any(|p| p == &self.selected_profile) {
            self.selected_profile = "Default".to_owned();
        }
        self.entries = entries;
        self.phrases = phrases;
    }

    pub fn begin_edit_entry(&mut self, entry: VaultEntry) {
        self.editing_phrase = None;
        self.editing_entry = Some((
            entry.id,
            PassForm {
                website: entry.website,
                username: entry.username,
                password: entry.password,
            },
        ));
    }

    pub fn begin_edit_phrase(&mut self, phrase: SeedPhraseEntry) {
        self.editing_entry = None;
        self.editing_phrase = Some((
            phrase.id,
            PhraseForm {
                name: phrase.name,
                phrase: phrase.phrase,
            },
        ));
    }

    pub fn select_profile(&mut self, name: &str) {
        self.selected_profile = name.to_owned();
        self.settings_open = false;
        self.open_dropdown = None;
        self.pass_form = None;
        self.phrase_form = None;
        self.editing_entry = None;
        self.editing_phrase = None;
        self.revealed_entry = None;
        self.revealed_phrase = None;
    }

    pub fn set_error(&mut self, msg: String) {
        self.error = Some((msg, None));
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    pub fn set_password_modal_error(&mut self, msg: String) {
        if let Some(modal) = self.password_modal.as_mut() {
            modal.success = None;
            modal.error = Some(msg);
        }
    }

    pub fn set_password_modal_success(&mut self, msg: String) {
        if let Some(modal) = self.password_modal.as_mut() {
            modal.error = None;
            modal.old_password.clear();
            modal.new_password.clear();
            modal.confirm_password.clear();
            modal.success = Some((msg, None));
        }
    }

    pub fn is_entry_revealed(&self, id: i64) -> bool {
        self.revealed_entry
            .as_ref()
            .is_some_and(|(rid, _, _)| *rid == id)
    }

    pub fn set_revealed_entry(&mut self, id: i64, password: String) {
        self.revealed_entry = Some((id, password, Instant::now()));
    }

    pub fn clear_revealed_entry(&mut self, id: i64) {
        if self.is_entry_revealed(id)
            && let Some((_, mut pw, _)) = self.revealed_entry.take()
        {
            pw.zeroize();
        }
    }

    pub fn is_phrase_revealed(&self, id: i64) -> bool {
        self.revealed_phrase
            .as_ref()
            .is_some_and(|(rid, _, _)| *rid == id)
    }

    pub fn set_revealed_phrase(&mut self, id: i64, phrase: String) {
        self.revealed_phrase = Some((id, phrase, Instant::now()));
    }

    pub fn clear_revealed_phrase(&mut self, id: i64) {
        if self.is_phrase_revealed(id)
            && let Some((_, mut phrase, _)) = self.revealed_phrase.take()
        {
            phrase.zeroize();
        }
    }

    pub fn clear_sensitive(&mut self) {
        if let Some((_, mut pw, _)) = self.revealed_entry.take() {
            pw.zeroize();
        }
        if let Some((_, mut phrase, _)) = self.revealed_phrase.take() {
            phrase.zeroize();
        }
        if let Some(mut form) = self.pass_form.take() {
            form.website.zeroize();
            form.username.zeroize();
            form.password.zeroize();
        }
        if let Some(mut form) = self.phrase_form.take() {
            form.name.zeroize();
            form.phrase.zeroize();
        }
        if let Some((_, mut form)) = self.editing_entry.take() {
            form.website.zeroize();
            form.username.zeroize();
            form.password.zeroize();
        }
        if let Some((_, mut form)) = self.editing_phrase.take() {
            form.name.zeroize();
            form.phrase.zeroize();
        }
        if let Some(mut modal) = self.password_modal.take() {
            modal.old_password.zeroize();
            modal.new_password.zeroize();
            modal.confirm_password.zeroize();
        }
        self.profiles = vec!["Default".to_owned()];
        self.selected_profile = "Default".to_owned();
        self.new_profile_name = None;
        self.editing_profile = None;
        self.entries.clear();
        self.phrases.clear();
        self.search.zeroize();
        self.open_dropdown = None;
        self.holding_delete = None;
        self.holding_drag = None;
        self.db_location_modal = None;
        self.error = None;
    }

    pub fn has_sensitive_state(&self) -> bool {
        self.editing_entry.is_some()
            || self.editing_phrase.is_some()
            || self.pass_form.is_some()
            || self.phrase_form.is_some()
            || self.revealed_entry.is_some()
            || self.revealed_phrase.is_some()
            || self.password_modal.is_some()
            || self.open_dropdown.is_some()
            || !self.search.is_empty()
    }

    pub fn set_search_for_test(&mut self, query: &str) {
        self.search = query.to_owned();
    }

    pub fn set_open_dropdown_for_test(&mut self, id: &'static str) {
        self.open_dropdown = Some(id);
    }
}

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
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(100));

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
        paint_search_icon(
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
                let (save, cancel) = draw_pass_form(ui, width, form, false);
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
                        let (save, cancel) = draw_pass_form(ui, width, form, false);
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

fn draw_pass_form(
    ui: &mut egui::Ui,
    width: f32,
    form: &mut PassForm,
    mask_password: bool,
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
        mask_password,
    );

    let (save, cancel) =
        draw_form_buttons(ui, Pos2::new(rect.right() - 16.0, rect.center().y), "pass");
    (save || enter, cancel)
}

fn draw_phrase_form(ui: &mut egui::Ui, width: f32, form: &mut PhraseForm) -> (bool, bool) {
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

    let save_resp = ui.interact(
        save_rect,
        ui.scope_id().with((prefix, "save")),
        Sense::click(),
    );
    let save_bg = if save_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::palette().accent_hover
    } else {
        theme::palette().accent_primary
    };
    ui.painter()
        .rect_filled(save_rect, CornerRadius::same(8), save_bg);
    ui.painter().text(
        save_rect.center(),
        Align2::CENTER_CENTER,
        "Save",
        theme::bold_font(13.0),
        theme::palette().accent_btn_text,
    );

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

    (save_resp.clicked(), cancel_resp.clicked())
}
