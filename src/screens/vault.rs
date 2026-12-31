use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Vec2,
};

use crate::components::navbar;
use crate::core::model::{
    EntryData, EntrySummary, SeedPhraseData, SeedPhraseEntry, VaultEntry, VaultSeedPhrase,
};
use crate::theme;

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

const HOLD_ITEM_DELETE_SECS: f64 = 2.5;
const HOLD_PROFILE_DELETE_SECS: f64 = 5.0;
const HOLD_ROW_DRAG_SECS: f64 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HoldTarget {
    Entry(i64),
    Phrase(i64),
    Profile(usize),
}

pub struct VaultState {
    profiles: Vec<String>,
    selected_profile: String,
    new_profile_name: Option<String>,
    editing_profile: Option<(String, String)>,
    entries: Vec<EntrySummary>,
    phrases: Vec<VaultSeedPhrase>,
    search: String,
    settings_open: bool,
    open_dropdown: Option<&'static str>,
    auto_lock: &'static str,
    theme_mode: &'static str,
    sidebar_width: f32,
    vault_path: String,
    pass_form: Option<PassForm>,
    phrase_form: Option<PhraseForm>,
    editing_entry: Option<(i64, PassForm)>,
    editing_phrase: Option<(i64, PhraseForm)>,
    revealed_entry: Option<(i64, String)>,
    revealed_phrase: Option<(i64, String)>,
    holding_delete: Option<(HoldTarget, f64)>,
    holding_drag: Option<(HoldTarget, f64)>,
    dragging_item: Option<HoldTarget>,
    dragging_profile: Option<String>,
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
            theme_mode: "Dark",
            sidebar_width: theme::SIDEBAR_WIDTH,
            vault_path: String::new(),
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

    pub fn is_entry_revealed(&self, id: i64) -> bool {
        self.revealed_entry
            .as_ref()
            .is_some_and(|(rid, _)| *rid == id)
    }

    pub fn set_revealed_entry(&mut self, id: i64, password: String) {
        self.revealed_entry = Some((id, password));
    }

    pub fn clear_revealed_entry(&mut self, id: i64) {
        if self.is_entry_revealed(id) {
            self.revealed_entry = None;
        }
    }

    pub fn is_phrase_revealed(&self, id: i64) -> bool {
        self.revealed_phrase
            .as_ref()
            .is_some_and(|(rid, _)| *rid == id)
    }

    pub fn set_revealed_phrase(&mut self, id: i64, phrase: String) {
        self.revealed_phrase = Some((id, phrase));
    }

    pub fn clear_revealed_phrase(&mut self, id: i64) {
        if self.is_phrase_revealed(id) {
            self.revealed_phrase = None;
        }
    }

    pub fn clear_sensitive(&mut self) {
        self.profiles = vec!["Default".to_owned()];
        self.selected_profile = "Default".to_owned();
        self.new_profile_name = None;
        self.editing_profile = None;
        self.entries.clear();
        self.phrases.clear();
        self.revealed_entry = None;
        self.revealed_phrase = None;
        self.pass_form = None;
        self.phrase_form = None;
        self.holding_delete = None;
        self.holding_drag = None;
        self.error = None;
    }
}

pub fn draw(
    ui: &mut egui::Ui,
    rect: Rect,
    logo: &TextureHandle,
    state: &mut VaultState,
) -> VaultAction {
    let sidebar_rect = Rect::from_min_size(rect.min, Vec2::new(state.sidebar_width, rect.height()));
    let main_rect = Rect::from_min_max(Pos2::new(sidebar_rect.right(), rect.top()), rect.max);

    let (add_profile, rename_profile, delete_profile, reorder_profiles) =
        draw_sidebar(ui, sidebar_rect, logo, state);
    let mut action = draw_main(ui, main_rect, state);
    action.add_profile = add_profile;
    action.rename_profile = rename_profile;
    action.delete_profile = delete_profile;
    action.reorder_profiles = reorder_profiles;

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
            Stroke::new(2.0, theme::BORDER_FOCUS),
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
    p.rect_filled(rect, CornerRadius::same(10), theme::BG_SURFACE);
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, theme::TEXT_ERROR),
        StrokeKind::Inside,
    );
    p.galley(rect.min + pad, galley, theme::TEXT_ERROR);
}

fn draw_sidebar(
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
        let (input_rect, _) =
            child.allocate_exact_size(Vec2::new(nav_rect.width(), 34.0), Sense::hover());
        child
            .painter()
            .rect_filled(input_rect, CornerRadius::same(8), theme::BG_INPUT);
        child.painter().rect_stroke(
            input_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, theme::BORDER_FOCUS),
            StrokeKind::Inside,
        );
        let inner = input_rect.shrink2(Vec2::new(10.0, 0.0));
        let mut p_ui = child.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let resp = p_ui.add_sized(
            inner.size(),
            TextEdit::singleline(name)
                .id(child.scope_id().with("new_profile_input"))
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
        let enter = resp.lost_focus() && child.input(|i| i.key_pressed(egui::Key::Enter));
        let esc = child.input(|i| i.key_pressed(egui::Key::Escape));
        let clicked_outside = !plus_resp.clicked()
            && child.input(|i| i.pointer.any_pressed())
            && !child.rect_contains_pointer(input_rect);
        if enter && !name.trim().is_empty() {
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

fn draw_main(ui: &mut egui::Ui, rect: Rect, state: &mut VaultState) -> VaultAction {
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::BG_CONTENT);

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme::NAVBAR_HEIGHT));
    navbar::draw_drag_region(ui, header_rect, "vault_header_drag");
    let mut action = VaultAction {
        lock_clicked: navbar::draw_window_controls(ui, header_rect, true),
        ..Default::default()
    };

    if state.settings_open {
        draw_settings(ui, rect, header_rect, state);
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
        sp.rect_filled(search_rect, CornerRadius::same(8), theme::BG_SURFACE);
        sp.rect_stroke(
            search_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, theme::BORDER_SUBTLE),
            StrokeKind::Inside,
        );
        paint_search_icon(
            sp,
            Pos2::new(search_rect.left() + 20.0, search_rect.center().y),
            theme::TEXT_MUTED,
        );
        let text_rect = Rect::from_min_max(
            Pos2::new(search_rect.left() + 38.0, search_rect.top()),
            Pos2::new(search_rect.right() - 12.0, search_rect.bottom()),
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
                .align(egui::Align2::LEFT_CENTER)
                .font(FontId::proportional(14.0))
                .text_color(theme::TEXT_MAIN)
                .hint_text(
                    egui::RichText::new(format!("Search in {}...", state.selected_profile))
                        .font(FontId::proportional(14.0))
                        .color(theme::TEXT_DIM),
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
                let (save, cancel) = draw_pass_form(ui, width, form, true);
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
                        name: shorten_wallet_address(&form.name),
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
                            .color(theme::TEXT_MUTED),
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
                    .filter(|(id, _)| *id == entry.id)
                    .map(|(_, pw)| pw.as_str());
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
                                    name: shorten_wallet_address(&form.name),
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
                    .filter(|(id, _)| *id == phrase.id)
                    .map(|(_, text)| text.as_str());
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
    p.rect_filled(rect, CornerRadius::same(12), theme::BG_SURFACE);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::BORDER_FOCUS),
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
    p.rect_filled(rect, CornerRadius::same(12), theme::BG_SURFACE);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::BORDER_FOCUS),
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

fn draw_inline_input(
    ui: &mut egui::Ui,
    rect: Rect,
    id: &str,
    hint: &str,
    value: &mut String,
    masked: bool,
) -> bool {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), theme::BG_INPUT);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_STRONG),
        StrokeKind::Inside,
    );
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let input_id = ui.scope_id().with(id);
    let enter_pressed = ui.memory(|m| m.has_focus(input_id))
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let resp = child.add_sized(
        inner.size(),
        TextEdit::singleline(value)
            .id(input_id)
            .password(masked)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::LEFT_CENTER)
            .font(FontId::proportional(13.0))
            .text_color(theme::TEXT_MAIN)
            .hint_text(
                egui::RichText::new(hint)
                    .font(FontId::proportional(13.0))
                    .color(theme::TEXT_DIM),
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
        theme::ACCENT_HOVER
    } else {
        theme::ACCENT_PRIMARY
    };
    ui.painter()
        .rect_filled(save_rect, CornerRadius::same(8), save_bg);
    ui.painter().text(
        save_rect.center(),
        Align2::CENTER_CENTER,
        "Save",
        theme::bold_font(13.0),
        theme::ACCENT_BTN_TEXT,
    );

    let cancel_resp = ui.interact(
        cancel_rect,
        ui.scope_id().with((prefix, "cancel")),
        Sense::click(),
    );
    if cancel_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter()
            .rect_filled(cancel_rect, CornerRadius::same(8), theme::BORDER_SUBTLE);
    }
    ui.painter().rect_stroke(
        cancel_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_STRONG),
        StrokeKind::Inside,
    );
    ui.painter().text(
        cancel_rect.center(),
        Align2::CENTER_CENTER,
        "Cancel",
        FontId::proportional(13.0),
        theme::TEXT_MUTED,
    );

    (save_resp.clicked(), cancel_resp.clicked())
}

fn shorten_wallet_address(addr: &str) -> String {
    let trimmed = addr.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 9 {
        return trimmed.to_owned();
    }
    let start: String = chars[..4].iter().collect();
    let end: String = chars[chars.len() - 5..].iter().collect();
    format!("{start}...{end}")
}

fn move_id(ids: &[i64], src: i64, target: i64, above: bool) -> Option<Vec<i64>> {
    if src == target {
        return None;
    }
    let mut next: Vec<i64> = ids.iter().copied().filter(|&id| id != src).collect();
    let pos = next.iter().position(|&id| id == target)?;
    let insert_at = if above { pos } else { pos + 1 };
    next.insert(insert_at, src);
    (next != ids).then_some(next)
}

#[allow(clippy::too_many_arguments)]
fn draw_item_row(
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
        theme::BORDER_FOCUS
    } else if resp.hovered() {
        theme::BORDER_MEDIUM
    } else {
        theme::BORDER_SUBTLE
    };
    let rp = ui.painter();
    rp.rect_filled(row_rect, CornerRadius::same(12), theme::BG_SURFACE);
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
            Stroke::new(2.0, theme::ACCENT_PRIMARY),
        );
    }

    let icon_rect = Rect::from_center_size(
        Pos2::new(row_rect.left() + 34.0, row_rect.center().y),
        Vec2::splat(32.0),
    );
    rp.rect_filled(icon_rect, CornerRadius::same(8), theme::BORDER_SUBTLE);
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
        theme::TEXT_MAIN,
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

    paint_clipped_text(
        rp,
        Pos2::new(content_left, cy - 0.5),
        title_w,
        title,
        theme::bold_font(15.0),
        theme::TEXT_MAIN,
        false,
    );
    let mut copy_secret = false;
    if !subtitle.is_empty() {
        let user_cx = content_left + title_w + col_gap + field_w * 0.5;
        let secret_cx = content_left + title_w + col_gap * 2.0 + field_w * 1.5;

        let user_rect = Rect::from_center_size(Pos2::new(user_cx, cy), Vec2::new(field_w, 28.0));
        let user_resp = ui
            .interact(user_rect, ui.scope_id().with((id, "copy_user")), Sense::click())
            .on_hover_text("Click to copy username");
        let user_col = if user_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            theme::TEXT_MAIN
        } else {
            theme::TEXT_MUTED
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
            theme::TEXT_MAIN
        } else {
            theme::TEXT_MUTED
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
        let addr_rect = Rect::from_min_size(
            Pos2::new(content_left, cy - 14.0),
            Vec2::new(title_w, 28.0),
        );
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
        let phrase_rect = Rect::from_min_size(
            Pos2::new(phrase_left, cy - 14.0),
            Vec2::new(phrase_w, 28.0),
        );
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
            theme::TEXT_MAIN
        } else {
            theme::TEXT_MUTED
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
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
    };
    paint_eye_icon(
        ui.painter(),
        eye_rect.center(),
        !secret_display.starts_with('•'),
        eye_col,
    );

    let edit_resp = ui
        .interact(edit_rect, ui.scope_id().with((id, "edit")), Sense::click())
        .on_hover_text("Edit");
    let edit_col = if edit_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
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

fn draw_hold_delete_button(
    ui: &mut egui::Ui,
    rect: Rect,
    target: HoldTarget,
    id: (&str, i64),
    holding_delete: &mut Option<(HoldTarget, f64)>,
) -> bool {
    let (hold_secs, tip) = match target {
        HoldTarget::Profile(_) => (HOLD_PROFILE_DELETE_SECS, "Hold 5 seconds to delete"),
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
        theme::TEXT_MUTED
    };
    let icon_scale = if holding { 0.9 } else { 1.0 };
    paint_trash_icon(p, c, icon_scale, icon_col);

    if progress >= 1.0 {
        *holding_delete = None;
        return true;
    }
    false
}

fn paint_trash_icon(p: &egui::Painter, c: Pos2, scale: f32, color: Color32) {
    let s = 0.56 * scale;
    let pt = |x: f32, y: f32| Pos2::new(c.x + (x - 12.0) * s, c.y + (y - 12.0) * s);
    let st = Stroke::new(1.3, color);

    p.line_segment([pt(3.0, 6.0), pt(21.0, 6.0)], st);
    p.add(egui::Shape::line(
        vec![
            pt(8.0, 6.0),
            pt(8.0, 3.2),
            pt(9.2, 2.0),
            pt(14.8, 2.0),
            pt(16.0, 3.2),
            pt(16.0, 6.0),
        ],
        st,
    ));
    p.add(egui::Shape::line(
        vec![
            pt(5.0, 6.0),
            pt(5.0, 20.0),
            pt(6.8, 22.0),
            pt(17.2, 22.0),
            pt(19.0, 20.0),
            pt(19.0, 6.0),
        ],
        st,
    ));
    p.line_segment([pt(10.0, 11.0), pt(10.0, 17.0)], st);
    p.line_segment([pt(14.0, 11.0), pt(14.0, 17.0)], st);
}

fn paint_pencil_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = 0.56;
    let pt = |x: f32, y: f32| Pos2::new(c.x + (x - 11.9) * s, c.y + (y - 12.1) * s);
    let outline = vec![
        pt(17.0, 3.0),
        pt(18.5, 2.2),
        pt(20.5, 2.5),
        pt(21.5, 3.5),
        pt(21.8, 5.5),
        pt(21.0, 7.0),
        pt(7.5, 20.5),
        pt(2.0, 22.0),
        pt(3.5, 16.5),
    ];
    p.add(egui::Shape::closed_line(outline, Stroke::new(1.3, color)));
}

fn draw_settings(ui: &mut egui::Ui, rect: Rect, header_rect: Rect, state: &mut VaultState) {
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

fn draw_add_button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let bg = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::ACCENT_HOVER
    } else {
        theme::ACCENT_PRIMARY
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg);
    let galley = p.layout_no_wrap(
        label.to_owned(),
        theme::bold_font(13.0),
        theme::ACCENT_BTN_TEXT,
    );
    let start_x = rect.center().x - (galley.size().x + 16.0) * 0.5;
    paint_plus(
        p,
        Pos2::new(start_x + 5.0, rect.center().y),
        9.0,
        theme::ACCENT_BTN_TEXT,
    );
    p.galley(
        Pos2::new(
            start_x + 16.0,
            rect.center().y - galley.size().y * 0.5 - 1.0,
        ),
        galley,
        theme::ACCENT_BTN_TEXT,
    );
    resp.clicked()
}

fn paint_clipped_text(
    p: &egui::Painter,
    anchor: Pos2,
    max_width: f32,
    text: &str,
    font: FontId,
    color: Color32,
    centered: bool,
) {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::TextFormat::simple(font, color),
    );
    job.wrap = egui::text::TextWrapping {
        max_width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = p.layout_job(job);
    let x = if centered {
        anchor.x - galley.size().x * 0.5
    } else {
        anchor.x
    };
    p.galley(
        Pos2::new(x, anchor.y - galley.size().y * 0.5),
        galley,
        color,
    );
}

fn paint_plus(p: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    let s = Stroke::new(1.7, color);
    p.line_segment([Pos2::new(c.x - h, c.y), Pos2::new(c.x + h, c.y)], s);
    p.line_segment([Pos2::new(c.x, c.y - h), Pos2::new(c.x, c.y + h)], s);
}

fn paint_search_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    p.circle_stroke(Pos2::new(c.x - 1.5, c.y - 1.5), 5.0, s);
    p.line_segment(
        [
            Pos2::new(c.x + 2.2, c.y + 2.2),
            Pos2::new(c.x + 6.0, c.y + 6.0),
        ],
        s,
    );
}

fn paint_gear(p: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.35, color);
    let teeth = 6;
    let r_inner = 5.4;
    let r_outer = 7.4;
    let mut pts = Vec::with_capacity(teeth * 4);
    let step = std::f32::consts::TAU / teeth as f32;
    for i in 0..teeth {
        let base = i as f32 * step - std::f32::consts::FRAC_PI_2;
        for (offset, r) in [
            (-0.28, r_inner),
            (-0.14, r_outer),
            (0.14, r_outer),
            (0.28, r_inner),
        ] {
            let a = base + offset * step;
            pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
        }
    }
    p.add(egui::Shape::closed_line(pts, st));
    p.circle_stroke(c, 2.3, st);
}

fn paint_eye_icon(p: &egui::Painter, c: Pos2, open: bool, color: Color32) {
    let s = 0.65;
    let pt = |x: f32, y: f32| Pos2::new(c.x + (x - 12.0) * s, c.y + (y - 12.0) * s);
    let st = Stroke::new(1.35, color);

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
        p.add(egui::Shape::line(pts, st));
    }
    p.circle_stroke(pt(12.0, 12.0), 3.0 * s, st);
    if !open {
        p.line_segment([pt(3.0, 3.0), pt(21.0, 21.0)], st);
    }
}
