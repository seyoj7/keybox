use eframe::egui::{self, CursorIcon, Pos2, Rect, ResizeDirection, Vec2, ViewportCommand};

use crate::components::{footer, navbar};
use crate::core::storage;
use crate::screens::{login, vault};
use crate::theme;

pub struct App {
    logo: egui::TextureHandle,
    password: String,
    confirm_password: String,
    show_password: bool,
    show_confirm_password: bool,
    error: Option<String>,
    unlocked: bool,
    vault: vault::VaultState,
    window_size: [f32; 2],
}

impl App {
    pub fn new(ctx: &egui::Context, window_size: [f32; 2], sidebar_width: f32) -> Self {
        Self {
            logo: navbar::load_logo(ctx),
            password: String::new(),
            confirm_password: String::new(),
            show_password: false,
            show_confirm_password: false,
            error: None,
            unlocked: false,
            vault: vault::VaultState::default().with_sidebar_width(sidebar_width),
            window_size,
        }
    }

    fn try_unlock(&mut self) {
        if self.password.is_empty() {
            self.error = Some("Please enter your master password.".to_owned());
            return;
        }
        self.error = None;
        self.unlocked = true;
        self.password.clear();
        self.confirm_password.clear();
    }

    fn lock(&mut self) {
        self.unlocked = false;
        self.password.clear();
        self.confirm_password.clear();
        self.show_password = false;
        self.show_confirm_password = false;
        self.error = None;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::GRAD_OUTER))
            .show(ui, |ui| {
                let full_rect = ui.max_rect();

                let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                if !is_max {
                    self.window_size = [full_rect.width(), full_rect.height()];
                }

                if self.unlocked {
                    if vault::draw(ui, full_rect, &self.logo, &mut self.vault) {
                        self.lock();
                    }
                    handle_window_resize(ui, full_rect);
                    return;
                }

                login::paint_background(ui.painter(), full_rect);

                let navbar_rect = Rect::from_min_size(
                    full_rect.min,
                    Vec2::new(full_rect.width(), theme::NAVBAR_HEIGHT),
                );
                navbar::draw(ui, navbar_rect, false, &self.logo);

                handle_window_resize(ui, full_rect);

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
                        if login::draw(
                            ui,
                            content_rect.height(),
                            false,
                            &mut self.password,
                            &mut self.confirm_password,
                            &mut self.show_password,
                            &mut self.show_confirm_password,
                            &mut self.error,
                        ) {
                            self.try_unlock();
                        }
                    });
                });
            });
    }
}

impl Drop for App {
    fn drop(&mut self) {
        storage::save_ui_state(&storage::UiState {
            window_width: self.window_size[0],
            window_height: self.window_size[1],
            sidebar_width: self.vault.sidebar_width(),
        });
    }
}

fn handle_window_resize(ui: &mut egui::Ui, rect: Rect) {
    if ui.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }

    let Some(pos) = ui.input(|i| i.pointer.hover_pos()) else {
        return;
    };

    let border = 6.0;
    let left = pos.x - rect.left() < border;
    let right = rect.right() - pos.x < border;
    let top = pos.y - rect.top() < border;
    let bottom = rect.bottom() - pos.y < border;

    let (dir, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (true, _, _, _) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, true, _, _) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        _ => return,
    };

    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
        ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}
