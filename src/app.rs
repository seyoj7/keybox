use eframe::egui::{self, Pos2, Rect, Vec2};
use std::path::Path;
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

use keybox::components::{footer, navbar, side_rays, window};
use keybox::core::config::{self, AppConfig, UiState};
use keybox::core::crypto::KEY_LEN;
use keybox::core::model::{self, DEFAULT_PROFILE, EntryData, SeedPhraseData, Vault};
use keybox::core::storage::{self, Database, Table};
use keybox::screens::{login, vault};
use keybox::theme;

const CLIPBOARD_CLEAR_SECS: f64 = 30.0;

pub struct App {
    logo: egui::TextureHandle,
    logo_light: egui::TextureHandle,
    password: String,
    confirm_password: String,
    show_password: bool,
    show_confirm_password: bool,
    error: Option<String>,
    init_error: Option<String>,
    unlocked: bool,
    is_setup_mode: bool,
    config: AppConfig,
    db: Option<Database>,
    vault_key: Option<Zeroizing<[u8; KEY_LEN]>>,
    vault: vault::VaultState,
    window_size: [f32; 2],
    window_pos: Option<[f32; 2]>,
    last_activity: Instant,
    last_copied_secret: Option<(Zeroizing<String>, Instant)>,
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        window_size: [f32; 2],
        window_pos: Option<[f32; 2]>,
        sidebar_width: f32,
        config_result: Result<AppConfig, storage::DbError>,
    ) -> Self {
        let (config, db, is_setup_mode, init_error) = match config_result {
            Ok(config) => {
                let db_path = Path::new(&config.db_path);
                if !db_path.exists() {
                    (config, None, true, None)
                } else {
                    match Database::open(db_path) {
                        Ok(db) => match model::is_vault_initialized(&db) {
                            Ok(initialized) => (config, Some(db), !initialized, None),
                            Err(err) => (config, None, false, Some(err.to_string())),
                        },
                        Err(err) => (config, None, false, Some(err.to_string())),
                    }
                }
            }
            Err(err) => (
                AppConfig::default(),
                None,
                false,
                Some(format!("Failed to load config.json: {err}")),
            ),
        };

        Self {
            logo: navbar::load_logo(ctx),
            logo_light: navbar::load_logo_light(ctx),
            password: String::new(),
            confirm_password: String::new(),
            show_password: false,
            show_confirm_password: false,
            error: None,
            init_error,
            unlocked: false,
            is_setup_mode,
            db,
            vault_key: None,
            vault: vault::VaultState::default()
                .with_sidebar_width(sidebar_width)
                .with_auto_lock(Some(&config.auto_lock))
                .with_theme(Some(&config.theme))
                .with_vault_path(config.db_path.clone()),
            config,
            window_size,
            window_pos,
            last_activity: Instant::now(),
            last_copied_secret: None,
        }
    }

    fn try_unlock(&mut self) {
        if self.password.is_empty() {
            self.error = Some("Please enter your master password.".to_owned());
            return;
        }
        let result = if self.is_setup_mode {
            if self.password.chars().count() < model::MIN_MASTER_PASSWORD_LEN {
                self.error = Some(model::VaultError::WeakPassword.to_string());
                return;
            }
            if self.password != self.confirm_password {
                self.error = Some("Passwords do not match.".to_owned());
                return;
            }
            if self.db.is_none() {
                match Database::open(&self.config.db_path) {
                    Ok(db) => self.db = Some(db),
                    Err(err) => {
                        self.error = Some(err.to_string());
                        return;
                    }
                }
            }
            let Some(db) = self.db.as_ref() else {
                self.error = Some("Database is not available.".to_owned());
                return;
            };
            model::setup_vault(db, &self.password)
        } else {
            let Some(db) = self.db.as_ref() else {
                self.error = Some("Database is not available.".to_owned());
                return;
            };
            model::unlock_vault(db, &self.password)
        };

        match result {
            Ok(key) => {
                self.vault_key = Some(key);
                self.is_setup_mode = false;
                self.unlocked = true;
                self.last_activity = Instant::now();
                self.error = None;
                self.password.zeroize();
                self.confirm_password.zeroize();
                self.refresh_vault_lists();
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }

    fn refresh_vault_lists(&mut self) {
        let (Some(db), Some(key)) = (self.db.as_ref(), self.vault_key.as_ref()) else {
            return;
        };
        let v = Vault::new(db, key.clone());
        let entries = match v.list_entries() {
            Ok(entries) => entries,
            Err(err) => {
                self.vault.set_error(err.to_string());
                return;
            }
        };
        let phrases = match v.list_seed_phrases() {
            Ok(phrases) => phrases,
            Err(err) => {
                self.vault.set_error(err.to_string());
                return;
            }
        };
        self.vault
            .set_items(entries, phrases, &model::load_profiles(db));
    }

    fn handle_vault_action(&mut self, ctx: &egui::Context, action: vault::VaultAction) {
        if action.lock_clicked {
            self.lock();
            return;
        }
        if let Some(target_input) = action.move_db {
            self.relocate_database(&target_input);
            return;
        }
        let (Some(db), Some(key)) = (self.db.as_mut(), self.vault_key.as_ref()) else {
            return;
        };
        let mut changed = false;

        if let Some(ids) = action.reorder_entries {
            match db.reorder_rows(Table::Passwords, &ids) {
                Ok(()) => changed = true,
                Err(err) => self.vault.set_error(err.to_string()),
            }
        }
        if let Some(ids) = action.reorder_phrases {
            match db.reorder_rows(Table::SeedPhrases, &ids) {
                Ok(()) => changed = true,
                Err(err) => self.vault.set_error(err.to_string()),
            }
        }

        let v = Vault::new(db, key.clone());
        changed |= handle_profile_actions(
            db,
            &v,
            &mut self.vault,
            action.reorder_profiles,
            action.rename_profile,
            action.delete_profile,
            action.add_profile,
        );
        changed |= handle_entry_actions(
            ctx,
            &v,
            &mut self.vault,
            &mut self.last_copied_secret,
            action.add_entry,
            action.update_entry,
            action.start_edit_entry,
            action.delete_entry,
            action.copy_entry_password,
            action.toggle_reveal_entry,
        );
        changed |= handle_phrase_actions(
            ctx,
            &v,
            &mut self.vault,
            &mut self.last_copied_secret,
            action.add_phrase,
            action.update_phrase,
            action.start_edit_phrase,
            action.delete_phrase,
            action.copy_phrase,
            action.toggle_reveal_phrase,
        );

        if let Some((old_pw, new_pw)) = action.change_password {
            let old_pw = Zeroizing::new(old_pw);
            let new_pw = Zeroizing::new(new_pw);
            match model::change_master_password(db, &old_pw, &new_pw) {
                Ok(new_key) => {
                    self.vault_key = Some(new_key);
                    self.vault.set_password_modal_success(
                        "Master password updated successfully!".to_owned(),
                    );
                }
                Err(err) => {
                    self.vault.set_password_modal_error(err.to_string());
                }
            }
        }
        if changed {
            self.refresh_vault_lists();
        }
    }

    fn locate_database(&mut self) {
        let Some(selected) = rfd::FileDialog::new()
            .set_title("Locate existing Keybox database")
            .add_filter("Keybox Database", &["db"])
            .pick_file()
        else {
            return;
        };
        if let Err(err) = Database::validate_existing_db(&selected) {
            self.error = Some(format!("Unable to use selected database: {err}"));
            return;
        }
        let new_db = match Database::open(&selected) {
            Ok(db) => db,
            Err(err) => {
                self.error = Some(format!("Failed to open database: {err}"));
                return;
            }
        };
        let initialized = match model::is_vault_initialized(&new_db) {
            Ok(init) => init,
            Err(err) => {
                self.error = Some(format!("Failed to read database status: {err}"));
                return;
            }
        };
        let selected_str = selected.to_string_lossy().into_owned();
        let mut next_config = self.config.clone();
        next_config.db_path = selected_str.clone();
        if let Err(err) = config::save_config(&next_config) {
            self.error = Some(format!("Failed to save config: {err}"));
            return;
        }
        self.db = Some(new_db);
        self.config = next_config;
        self.vault.set_vault_path(selected_str);
        self.is_setup_mode = !initialized;
        self.password.zeroize();
        self.confirm_password.zeroize();
        self.error = None;
    }

    fn relocate_database(&mut self, input: &str) {
        let old_path = Path::new(&self.config.db_path).to_path_buf();
        let target = storage::resolve_target_db_path(input);
        let same_location = target == old_path
            || match (canonical_db_path(&old_path), canonical_db_path(&target)) {
                (Some(old_canon), Some(target_canon)) => old_canon == target_canon,
                _ => false,
            };
        if same_location {
            self.vault
                .set_db_modal_error("Database is already at that location.".to_owned());
            return;
        }
        if target.exists() {
            self.vault
                .set_db_modal_error("A file already exists at that location.".to_owned());
            return;
        }

        if let Some(db) = self.db.as_ref()
            && let Err(err) = db.checkpoint()
        {
            self.vault
                .set_db_modal_error(format!("Failed to checkpoint database: {err}"));
            return;
        }

        self.db = None;

        if let Err(err) = storage::copy_and_verify_db(&old_path, &target) {
            self.restore_old_db(
                &old_path,
                &target,
                format!("Failed to copy database: {err}"),
            );
            return;
        }

        let target_str = target.to_string_lossy().into_owned();
        let mut next_config = self.config.clone();
        next_config.db_path = target_str.clone();
        if let Err(err) = config::save_config(&next_config) {
            self.restore_old_db(&old_path, &target, format!("Failed to save config: {err}"));
            return;
        }

        match Database::open(&target) {
            Ok(new_db) => {
                self.db = Some(new_db);
                self.config = next_config;
                self.vault.set_vault_path(target_str);
                let warnings = storage::remove_db_files(&old_path);
                if warnings.is_empty() {
                    self.vault
                        .set_db_modal_success("Database moved successfully!".to_owned());
                } else {
                    self.vault.set_db_modal_success(
                        "Database moved, but old files could not be removed.".to_owned(),
                    );
                    self.vault.set_error(format!(
                        "Could not remove old database files: {}",
                        warnings.join(", ")
                    ));
                }
                self.refresh_vault_lists();
            }
            Err(err) => {
                let _ = config::save_config(&self.config);
                self.restore_old_db(
                    &old_path,
                    &target,
                    format!("Failed to reopen database: {err}"),
                );
            }
        }
    }

    fn restore_old_db(&mut self, old_path: &Path, target: &Path, message: String) {
        let _ = std::fs::remove_file(target);
        self.db = Database::open(old_path).ok();
        self.vault.set_db_modal_error(message);
    }

    fn clear_clipboard_if_owned(&mut self) {
        let Some((copied, _)) = self.last_copied_secret.take() else {
            return;
        };
        if let Ok(mut cb) = arboard::Clipboard::new()
            && let Ok(current) = cb.get_text()
            && current == *copied
        {
            let _ = cb.clear();
        }
    }

    fn lock(&mut self) {
        self.clear_clipboard_if_owned();
        self.unlocked = false;
        self.vault_key = None;
        self.vault.clear_sensitive();
        self.password.zeroize();
        self.confirm_password.zeroize();
        self.show_password = false;
        self.show_confirm_password = false;
        self.error = None;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.vault.theme());
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::palette().grad_outer))
            .show(ui, |ui| {
                let full_rect = ui.max_rect();

                let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                if !is_max {
                    self.window_size = [full_rect.width(), full_rect.height()];
                    if let Some(outer) = ui.input(|i| i.viewport().outer_rect) {
                        self.window_pos = Some([outer.min.x, outer.min.y]);
                    }
                }

                if let Some((_, copied_at)) = &self.last_copied_secret {
                    let elapsed = copied_at.elapsed().as_secs_f64();
                    if elapsed >= CLIPBOARD_CLEAR_SECS {
                        self.clear_clipboard_if_owned();
                    } else {
                        ui.ctx().request_repaint_after(Duration::from_secs_f64(
                            CLIPBOARD_CLEAR_SECS - elapsed,
                        ));
                    }
                }

                if self.unlocked {
                    let has_activity = ui.input(|i| {
                        i.pointer.any_pressed()
                            || i.pointer.any_released()
                            || i.pointer.delta() != Vec2::ZERO
                            || i.smooth_scroll_delta != Vec2::ZERO
                            || i.events.iter().any(|e| {
                                matches!(
                                    e,
                                    egui::Event::Key { pressed: true, .. }
                                        | egui::Event::Text(_)
                                        | egui::Event::Paste(_)
                                )
                            })
                    });
                    if has_activity {
                        self.last_activity = Instant::now();
                    }
                    if let Some(limit) = self.vault.auto_lock_secs() {
                        let elapsed = self.last_activity.elapsed().as_secs_f64();
                        if elapsed >= limit {
                            self.lock();
                            return;
                        }
                        ui.ctx().request_repaint_after(Duration::from_secs_f64(
                            (limit - elapsed).min(30.0),
                        ));
                    }

                    let prev_auto_lock = self.vault.auto_lock();
                    let prev_theme = self.vault.theme();
                    let logo = if theme::is_light() {
                        &self.logo_light
                    } else {
                        &self.logo
                    };
                    let action = vault::draw(ui, full_rect, logo, &mut self.vault);
                    if self.vault.auto_lock() != prev_auto_lock || self.vault.theme() != prev_theme
                    {
                        self.config.auto_lock = self.vault.auto_lock().to_owned();
                        self.config.theme = self.vault.theme().to_owned();
                        let _ = config::save_config(&self.config);
                    }
                    self.handle_vault_action(ui.ctx(), action);
                    window::handle_window_resize(ui, full_rect);
                    return;
                }

                side_rays::paint(ui, full_rect);

                let navbar_rect = Rect::from_min_size(
                    full_rect.min,
                    Vec2::new(full_rect.width(), theme::NAVBAR_HEIGHT),
                );
                let logo = if theme::is_light() {
                    &self.logo_light
                } else {
                    &self.logo
                };
                navbar::draw(ui, navbar_rect, false, logo);

                window::handle_window_resize(ui, full_rect);

                let footer_rect = Rect::from_min_size(
                    Pos2::new(full_rect.left(), full_rect.bottom() - theme::FOOTER_HEIGHT),
                    Vec2::new(full_rect.width(), theme::FOOTER_HEIGHT),
                );
                footer::draw(ui, footer_rect);

                let content_rect = Rect::from_min_max(
                    Pos2::new(full_rect.left(), navbar_rect.bottom()),
                    Pos2::new(full_rect.right(), footer_rect.top()),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(err) = self.init_error.as_deref() {
                            draw_init_error(ui, content_rect.height(), err);
                        } else {
                            let action = login::draw(
                                ui,
                                content_rect.height(),
                                self.is_setup_mode,
                                &mut self.password,
                                &mut self.confirm_password,
                                &mut self.show_password,
                                &mut self.show_confirm_password,
                                &mut self.error,
                            );
                            if action.locate_db {
                                self.locate_database();
                            } else if action.submit {
                                self.try_unlock();
                            }
                        }
                    });
                });
            });
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.clear_clipboard_if_owned();
        self.password.zeroize();
        self.confirm_password.zeroize();
        config::save_ui_state(&UiState {
            window_width: self.window_size[0],
            window_height: self.window_size[1],
            window_x: self.window_pos.map(|p| p[0]),
            window_y: self.window_pos.map(|p| p[1]),
            sidebar_width: self.vault.sidebar_width(),
        });
    }
}

fn handle_profile_actions(
    db: &Database,
    v: &Vault<'_>,
    vault_state: &mut vault::VaultState,
    reorder_profiles: Option<Vec<String>>,
    rename_profile: Option<(String, String)>,
    delete_profile: Option<String>,
    add_profile: Option<String>,
) -> bool {
    let mut changed = false;

    if let Some(names) = reorder_profiles {
        model::save_profiles(db, &names);
        changed = true;
    }

    if let Some((old_name, new_name)) = rename_profile {
        let trimmed = new_name.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(&old_name) {
            let mut profiles = model::load_profiles(db);
            if model::profile_exists(&profiles, trimmed) {
                vault_state.set_error(format!("Profile \"{trimmed}\" already exists."));
            } else {
                for summary in v
                    .list_entries()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|e| e.profile == old_name)
                {
                    if let Ok(entry) = v.get_entry(summary.id) {
                        let _ = v.update_entry(
                            entry.id,
                            &EntryData {
                                website: entry.website,
                                username: entry.username,
                                password: entry.password,
                                profile: trimmed.to_owned(),
                                icon: entry.icon,
                                color: entry.color,
                            },
                        );
                    }
                }
                for summary in v
                    .list_seed_phrases()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|p| p.profile == old_name)
                {
                    if let Ok(phrase) = v.get_seed_phrase(summary.id) {
                        let _ = v.update_seed_phrase(
                            phrase.id,
                            &SeedPhraseData {
                                name: phrase.name,
                                phrase: phrase.phrase,
                                profile: trimmed.to_owned(),
                            },
                        );
                    }
                }
                if let Some(slot) = profiles
                    .iter_mut()
                    .find(|p| p.eq_ignore_ascii_case(&old_name))
                {
                    *slot = trimmed.to_owned();
                } else {
                    profiles.push(trimmed.to_owned());
                }
                model::save_profiles(db, &profiles);
                vault_state.select_profile(trimmed);
                vault_state.clear_error();
                changed = true;
            }
        }
    }

    if let Some(name) = delete_profile
        && !name.eq_ignore_ascii_case(DEFAULT_PROFILE)
    {
        for e in v
            .list_entries()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.profile == name)
        {
            let _ = v.delete_entry(e.id);
        }
        for p in v
            .list_seed_phrases()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.profile == name)
        {
            let _ = v.delete_seed_phrase(p.id);
        }
        let mut profiles = model::load_profiles(db);
        profiles.retain(|p| !p.eq_ignore_ascii_case(&name));
        model::save_profiles(db, &profiles);
        vault_state.select_profile(DEFAULT_PROFILE);
        changed = true;
    }

    if let Some(name) = add_profile {
        let trimmed = name.trim();
        let mut profiles = model::load_profiles(db);
        if model::profile_exists(&profiles, trimmed) {
            vault_state.set_error(format!("Profile \"{trimmed}\" already exists."));
        } else if !trimmed.is_empty() {
            profiles.push(trimmed.to_owned());
            model::save_profiles(db, &profiles);
            vault_state.select_profile(trimmed);
            vault_state.clear_error();
            changed = true;
        }
    }

    changed
}

#[allow(clippy::too_many_arguments)]
fn handle_entry_actions(
    ctx: &egui::Context,
    v: &Vault<'_>,
    vault_state: &mut vault::VaultState,
    last_copied_secret: &mut Option<(Zeroizing<String>, Instant)>,
    add_entry: Option<EntryData>,
    update_entry: Option<(i64, EntryData)>,
    start_edit_entry: Option<i64>,
    delete_entry: Option<i64>,
    copy_entry_password: Option<i64>,
    toggle_reveal_entry: Option<i64>,
) -> bool {
    let mut changed = false;

    if let Some(entry) = add_entry {
        match v.add_entry(&entry) {
            Ok(_) => changed = true,
            Err(err) => vault_state.set_error(err.to_string()),
        }
    }
    if let Some((id, entry)) = update_entry {
        match v.update_entry(id, &entry) {
            Ok(()) => {
                vault_state.clear_revealed_entry(id);
                changed = true;
            }
            Err(err) => vault_state.set_error(err.to_string()),
        }
    }
    if let Some(id) = start_edit_entry
        && let Ok(entry) = v.get_entry(id)
    {
        vault_state.begin_edit_entry(entry);
    }
    if let Some(id) = delete_entry {
        if let Err(err) = v.delete_entry(id) {
            vault_state.set_error(err.to_string());
        } else {
            vault_state.clear_revealed_entry(id);
            changed = true;
        }
    }
    if let Some(id) = copy_entry_password
        && let Ok(entry) = v.get_entry(id)
    {
        ctx.copy_text(entry.password.clone());
        *last_copied_secret = Some((Zeroizing::new(entry.password), Instant::now()));
    }
    if let Some(id) = toggle_reveal_entry {
        if vault_state.is_entry_revealed(id) {
            vault_state.clear_revealed_entry(id);
        } else if let Ok(entry) = v.get_entry(id) {
            vault_state.set_revealed_entry(id, entry.password);
        }
    }

    changed
}

#[allow(clippy::too_many_arguments)]
fn handle_phrase_actions(
    ctx: &egui::Context,
    v: &Vault<'_>,
    vault_state: &mut vault::VaultState,
    last_copied_secret: &mut Option<(Zeroizing<String>, Instant)>,
    add_phrase: Option<SeedPhraseData>,
    update_phrase: Option<(i64, SeedPhraseData)>,
    start_edit_phrase: Option<i64>,
    delete_phrase: Option<i64>,
    copy_phrase: Option<i64>,
    toggle_reveal_phrase: Option<i64>,
) -> bool {
    let mut changed = false;

    if let Some(phrase) = add_phrase {
        if has_duplicate_phrase(v, &phrase, None) {
            vault_state.set_error(
                "A phrase with this wallet address and seed phrase already exists.".to_owned(),
            );
        } else {
            match v.add_seed_phrase(&phrase) {
                Ok(_) => changed = true,
                Err(err) => vault_state.set_error(err.to_string()),
            }
        }
    }
    if let Some((id, phrase)) = update_phrase {
        if has_duplicate_phrase(v, &phrase, Some(id)) {
            vault_state.set_error(
                "A phrase with this wallet address and seed phrase already exists.".to_owned(),
            );
        } else {
            match v.update_seed_phrase(id, &phrase) {
                Ok(()) => {
                    vault_state.clear_revealed_phrase(id);
                    changed = true;
                }
                Err(err) => vault_state.set_error(err.to_string()),
            }
        }
    }
    if let Some(id) = start_edit_phrase
        && let Ok(phrase) = v.get_seed_phrase(id)
    {
        vault_state.begin_edit_phrase(phrase);
    }
    if let Some(id) = delete_phrase {
        if let Err(err) = v.delete_seed_phrase(id) {
            vault_state.set_error(err.to_string());
        } else {
            vault_state.clear_revealed_phrase(id);
            changed = true;
        }
    }
    if let Some(id) = copy_phrase
        && let Ok(phrase) = v.get_seed_phrase(id)
    {
        ctx.copy_text(phrase.phrase.clone());
        *last_copied_secret = Some((Zeroizing::new(phrase.phrase), Instant::now()));
    }
    if let Some(id) = toggle_reveal_phrase {
        if vault_state.is_phrase_revealed(id) {
            vault_state.clear_revealed_phrase(id);
        } else if let Ok(phrase) = v.get_seed_phrase(id) {
            vault_state.set_revealed_phrase(id, phrase.phrase);
        }
    }

    changed
}

fn draw_init_error(ui: &mut egui::Ui, available_h: f32, err: &str) {
    ui.add_space((available_h * 0.35).max(32.0));
    ui.label(
        egui::RichText::new("Unable to open vault")
            .font(theme::bold_font(28.0))
            .color(theme::palette().text_main),
    );
    ui.add_space(12.0);
    ui.label(
        egui::RichText::new(err)
            .font(egui::FontId::proportional(14.0))
            .color(theme::TEXT_ERROR),
    );
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Fix or restore the database file and restart Keybox.")
            .font(egui::FontId::proportional(13.0))
            .color(theme::palette().text_muted),
    );
}

fn canonical_db_path(path: &Path) -> Option<std::path::PathBuf> {
    if let Ok(canon) = std::fs::canonicalize(path) {
        return Some(canon);
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty())?;
    let file_name = path.file_name()?;
    std::fs::canonicalize(parent)
        .ok()
        .map(|p| p.join(file_name))
}

fn has_duplicate_phrase(v: &Vault<'_>, phrase: &SeedPhraseData, exclude_id: Option<i64>) -> bool {
    let name = phrase.name.trim();
    v.list_seed_phrases()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| exclude_id != Some(s.id) && s.name.trim().eq_ignore_ascii_case(name))
        .any(|s| {
            v.get_seed_phrase(s.id).is_ok_and(|existing| {
                existing
                    .phrase
                    .split_whitespace()
                    .eq(phrase.phrase.split_whitespace())
            })
        })
}
