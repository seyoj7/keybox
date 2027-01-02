use std::time::Instant;
use zeroize::Zeroize;

use crate::core::model::{
    DEFAULT_PROFILE, EntryData, EntrySummary, SeedPhraseData, SeedPhraseEntry, VaultEntry,
    VaultSeedPhrase,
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
pub(super) struct PassForm {
    pub website: String,
    pub username: String,
    pub password: String,
}

impl PassForm {
    fn zeroize_fields(&mut self) {
        self.website.zeroize();
        self.username.zeroize();
        self.password.zeroize();
    }
}

#[derive(Default)]
pub(super) struct PhraseForm {
    pub name: String,
    pub phrase: String,
}

impl PhraseForm {
    fn zeroize_fields(&mut self) {
        self.name.zeroize();
        self.phrase.zeroize();
    }
}

pub(super) const HOLD_ITEM_DELETE_SECS: f64 = 2.5;
pub(super) const HOLD_PROFILE_DELETE_SECS: f64 = 2.5;
pub(super) const HOLD_ROW_DRAG_SECS: f64 = 0.2;
pub(super) const REVEAL_TIMEOUT_SECS: f64 = 15.0;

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
    pub(super) search: String,
    pub(super) settings_open: bool,
    pub(super) open_dropdown: Option<&'static str>,
    pub(super) auto_lock: &'static str,
    pub(super) theme: &'static str,
    pub(super) sidebar_width: f32,
    pub(super) vault_path: String,
    pub(super) password_modal: Option<PasswordModal>,
    pub(super) db_location_modal: Option<DbLocationModal>,
    pub(super) pass_form: Option<PassForm>,
    pub(super) phrase_form: Option<PhraseForm>,
    pub(super) editing_entry: Option<(i64, PassForm)>,
    pub(super) editing_phrase: Option<(i64, PhraseForm)>,
    pub(super) revealed_entry: Option<(i64, String, Instant)>,
    pub(super) revealed_phrase: Option<(i64, String, Instant)>,
    pub(super) holding_delete: Option<(HoldTarget, f64)>,
    pub(super) holding_drag: Option<(HoldTarget, f64)>,
    pub(super) dragging_item: Option<HoldTarget>,
    pub(super) dragging_profile: Option<String>,
    pub(super) error: Option<(String, Option<f64>)>,
}

impl Default for VaultState {
    fn default() -> Self {
        Self {
            profiles: vec![DEFAULT_PROFILE.to_owned()],
            selected_profile: DEFAULT_PROFILE.to_owned(),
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
        if !profiles
            .iter()
            .any(|p| p.eq_ignore_ascii_case(DEFAULT_PROFILE))
        {
            profiles.insert(0, DEFAULT_PROFILE.to_owned());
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
            self.selected_profile = DEFAULT_PROFILE.to_owned();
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
        if let Some(mut form) = self.pass_form.take() {
            form.zeroize_fields();
        }
        if let Some(mut form) = self.phrase_form.take() {
            form.zeroize_fields();
        }
        if let Some((_, mut form)) = self.editing_entry.take() {
            form.zeroize_fields();
        }
        if let Some((_, mut form)) = self.editing_phrase.take() {
            form.zeroize_fields();
        }
        clear_revealed(&mut self.revealed_entry);
        clear_revealed(&mut self.revealed_phrase);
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
            modal.old_password.zeroize();
            modal.new_password.zeroize();
            modal.confirm_password.zeroize();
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
        if self.is_entry_revealed(id) {
            clear_revealed(&mut self.revealed_entry);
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
        if self.is_phrase_revealed(id) {
            clear_revealed(&mut self.revealed_phrase);
        }
    }

    pub fn clear_sensitive(&mut self) {
        clear_revealed(&mut self.revealed_entry);
        clear_revealed(&mut self.revealed_phrase);
        if let Some(mut form) = self.pass_form.take() {
            form.zeroize_fields();
        }
        if let Some(mut form) = self.phrase_form.take() {
            form.zeroize_fields();
        }
        if let Some((_, mut form)) = self.editing_entry.take() {
            form.zeroize_fields();
        }
        if let Some((_, mut form)) = self.editing_phrase.take() {
            form.zeroize_fields();
        }
        if let Some(mut modal) = self.password_modal.take() {
            modal.old_password.zeroize();
            modal.new_password.zeroize();
            modal.confirm_password.zeroize();
        }
        self.profiles = vec![DEFAULT_PROFILE.to_owned()];
        self.selected_profile = DEFAULT_PROFILE.to_owned();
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

fn clear_revealed(slot: &mut Option<(i64, String, Instant)>) {
    if let Some((_, mut secret, _)) = slot.take() {
        secret.zeroize();
    }
}
