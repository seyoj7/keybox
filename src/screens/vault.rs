use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Vec2,
};

use crate::components::navbar;
use crate::theme;

struct Profile {
    name: &'static str,
    color: Color32,
}

pub struct VaultState {
    profiles: Vec<Profile>,
    selected_profile: usize,
    search: String,
    settings_open: bool,
    auto_lock: &'static str,
    theme_mode: &'static str,
    sidebar_width: f32,
    vault_path: String,
}

impl Default for VaultState {
    fn default() -> Self {
        Self {
            profiles: Vec::new(),
            selected_profile: 0,
            search: String::new(),
            settings_open: false,
            auto_lock: "5 minutes",
            theme_mode: "Dark",
            sidebar_width: theme::SIDEBAR_WIDTH,
            vault_path: String::new(),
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
}

/// Draws the unlocked Keybox vault dashboard. Returns `true` when "Lock Vault" is clicked.
pub fn draw(
    ui: &mut egui::Ui,
    rect: Rect,
    logo: &TextureHandle,
    state: &mut VaultState,
) -> bool {
    let sidebar_rect = Rect::from_min_size(rect.min, Vec2::new(state.sidebar_width, rect.height()));
    let main_rect = Rect::from_min_max(
        Pos2::new(sidebar_rect.right(), rect.top()),
        rect.max,
    );

    draw_sidebar(ui, sidebar_rect, logo, state);
    let lock_clicked = draw_main(ui, main_rect, state);

    // Resize handle on the sidebar's right border (shrink-only: min..=default width)
    let handle_rect = Rect::from_center_size(
        Pos2::new(sidebar_rect.right(), sidebar_rect.center().y),
        Vec2::new(8.0, sidebar_rect.height()),
    );
    let handle_resp = ui.interact(handle_rect, ui.scope_id().with("sidebar_resize"), Sense::drag());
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

    lock_clicked
}

fn draw_sidebar(ui: &mut egui::Ui, rect: Rect, logo: &TextureHandle, state: &mut VaultState) {
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, theme::BG_SIDEBAR);
    p.line_segment(
        [Pos2::new(rect.right(), rect.top()), Pos2::new(rect.right(), rect.bottom())],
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

    // "PROFILES" header + "+" button
    let (hdr_rect, _) = child.allocate_exact_size(Vec2::new(nav_rect.width(), 24.0), Sense::hover());
    child.painter().text(
        Pos2::new(hdr_rect.left() + 12.0, hdr_rect.center().y),
        Align2::LEFT_CENTER,
        "PROFILES",
        theme::bold_font(11.5),
        theme::TEXT_MUTED,
    );
    let plus_rect = Rect::from_center_size(Pos2::new(hdr_rect.right() - 10.0, hdr_rect.center().y), Vec2::splat(20.0));
    let plus_resp = child.interact(plus_rect, child.scope_id().with("add_profile"), Sense::click());
    let plus_col = if plus_resp.hovered() {
        child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::TEXT_MAIN
    } else {
        theme::TEXT_MUTED
    };
    paint_plus(child.painter(), plus_rect.center(), 10.0, plus_col);

    child.add_space(6.0);

    for (idx, profile) in state.profiles.iter().enumerate() {
        let count = 0;
        let active = !state.settings_open && state.selected_profile == idx;

        let (row_rect, resp) = child.allocate_exact_size(Vec2::new(nav_rect.width(), 40.0), Sense::click());
        let bg = if active {
            theme::BG_ACTIVE
        } else if resp.hovered() {
            theme::BORDER_SUBTLE
        } else {
            Color32::TRANSPARENT
        };
        if resp.hovered() {
            child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.selected_profile = idx;
            state.settings_open = false;
        }

        let cp = child.painter();
        cp.rect_filled(row_rect, CornerRadius::same(8), bg);

        let icon_rect = Rect::from_center_size(
            Pos2::new(row_rect.left() + 24.0, row_rect.center().y),
            Vec2::splat(24.0),
        );
        cp.rect_filled(icon_rect, CornerRadius::same(6), profile.color);
        let initial = profile.name.chars().next().unwrap_or('?').to_ascii_uppercase().to_string();
        cp.text(icon_rect.center(), Align2::CENTER_CENTER, initial, theme::bold_font(12.0), theme::TEXT_MAIN);

        let fg = if active || resp.hovered() {
            theme::TEXT_MAIN
        } else {
            theme::TEXT_MUTED
        };
        cp.text(
            Pos2::new(icon_rect.right() + 12.0, row_rect.center().y),
            Align2::LEFT_CENTER,
            profile.name,
            FontId::proportional(14.0),
            fg,
        );
        cp.text(
            Pos2::new(row_rect.right() - 12.0, row_rect.center().y),
            Align2::RIGHT_CENTER,
            count.to_string(),
            FontId::proportional(12.0),
            fg,
        );

        child.add_space(4.0);
    }

    // Bottom Settings item
    let settings_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 16.0, rect.bottom() - 62.0),
        Vec2::new(rect.width() - 32.0, 40.0),
    );
    let s_resp = ui.interact(settings_rect, ui.scope_id().with("nav_settings"), Sense::click());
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
    paint_gear(p, Pos2::new(settings_rect.left() + 21.0, settings_rect.center().y), s_fg);
    p.text(
        Pos2::new(settings_rect.left() + 42.0, settings_rect.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::bold_font(14.0),
        s_fg,
    );
}

fn draw_main(ui: &mut egui::Ui, rect: Rect, state: &mut VaultState) -> bool {
    ui.painter().rect_filled(rect, CornerRadius::ZERO, theme::BG_CONTENT);

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme::NAVBAR_HEIGHT));
    navbar::draw_drag_region(ui, header_rect, "vault_header_drag");
    let lock_clicked = navbar::draw_window_controls(ui, header_rect, true);

    if state.settings_open {
        draw_settings(ui, rect, header_rect, state);
        return lock_clicked;
    }

    // Action buttons ("+ Add Pass", "+ Add Phrase") to the left of Lock Vault
    let controls_left = header_rect.right() - 230.0;
    let phrase_btn = Rect::from_center_size(
        Pos2::new(controls_left - 58.0, header_rect.center().y),
        Vec2::new(108.0, 32.0),
    );
    let pass_btn = Rect::from_center_size(
        Pos2::new(phrase_btn.left() - 56.0, header_rect.center().y),
        Vec2::new(96.0, 32.0),
    );
    draw_add_button(ui, pass_btn, "add_pass_btn", "Add Pass");
    draw_add_button(ui, phrase_btn, "add_phrase_btn", "Add Phrase");

    // Search bar filling remaining header space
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
        paint_search_icon(sp, Pos2::new(search_rect.left() + 20.0, search_rect.center().y), theme::TEXT_MUTED);

        let search_hint = state
            .profiles
            .get(state.selected_profile)
            .map_or_else(
                || "Search your vault...".to_owned(),
                |p| format!("Search in {}...", p.name),
            );
        let text_rect = Rect::from_min_max(
            Pos2::new(search_rect.left() + 38.0, search_rect.top() + 7.0),
            Pos2::new(search_rect.right() - 12.0, search_rect.bottom() - 7.0),
        );
        let mut s_child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
        s_child.add(
            TextEdit::singleline(&mut state.search)
                .frame(egui::Frame::NONE)
                .desired_width(text_rect.width())
                .font(FontId::proportional(14.0))
                .text_color(theme::TEXT_MAIN)
                .hint_text(
                    egui::RichText::new(search_hint)
                        .font(FontId::proportional(14.0))
                        .color(theme::TEXT_DIM),
                ),
        );
    }

    // Entry rows list
    let list_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, header_rect.bottom() + 8.0),
        Pos2::new(rect.right() - 32.0, rect.bottom() - 24.0),
    );
    ui.painter().text(
        list_rect.center(),
        Align2::CENTER_CENTER,
        "No passwords in this profile yet.",
        FontId::proportional(14.0),
        theme::TEXT_MUTED,
    );

    lock_clicked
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
        ("Database Location", "Path to your encrypted .txt vault file."),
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

    // Row 0: Auto-lock dropdown
    draw_settings_dropdown(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 0.5),
        "auto_lock_select",
        &mut state.auto_lock,
        &["5 minutes", "15 minutes", "1 hour", "Never"],
    );

    // Row 1: Update Password button
    draw_action_button(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 1.5),
        "update_password_btn",
        "Update Password",
    );

    // Row 2: Editable vault path + Save Location button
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
    c_ui.painter().rect_filled(path_rect, CornerRadius::same(8), theme::BG_INPUT);
    c_ui.painter().rect_stroke(
        path_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_STRONG),
        StrokeKind::Inside,
    );
    let mut p_ui = c_ui.new_child(
        egui::UiBuilder::new()
            .max_rect(path_rect.shrink2(Vec2::new(10.0, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    p_ui.add_sized(
        path_rect.shrink2(Vec2::new(10.0, 0.0)).size(),
        TextEdit::singleline(&mut state.vault_path)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::LEFT_CENTER)
            .font(FontId::proportional(13.0))
            .text_color(theme::TEXT_MAIN),
    );

    // Row 3: Theme dropdown
    draw_settings_dropdown(
        &mut c_ui,
        Pos2::new(card_rect.right() - 24.0, card_rect.top() + row_h * 3.5),
        "theme_select",
        &mut state.theme_mode,
        &["Dark", "Light", "System"],
    );
}

fn draw_action_button(ui: &mut egui::Ui, right_center: Pos2, id: &str, label: &str) -> (Rect, bool) {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(13.0), theme::TEXT_MAIN);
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
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, border), StrokeKind::Inside);
    p.galley(
        Pos2::new(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5),
        galley,
        theme::TEXT_MAIN,
    );
    (rect, resp.clicked())
}

fn draw_settings_dropdown(
    ui: &mut egui::Ui,
    right_center: Pos2,
    id: &str,
    selected: &mut &'static str,
    options: &[&'static str],
) {
    let width = 128.0;
    let height = 34.0;
    let rect = Rect::from_min_size(
        Pos2::new(right_center.x - width, right_center.y - height * 0.5),
        Vec2::new(width, height),
    );
    let mut d_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(
            egui::RichText::new(*selected)
                .font(FontId::proportional(13.0))
                .color(theme::TEXT_MAIN),
        )
        .show_ui(&mut d_ui, |ui| {
            for &opt in options {
                ui.selectable_value(selected, opt, opt);
            }
        });
}

fn draw_add_button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str) {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let bg = if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::ACCENT_HOVER
    } else {
        theme::ACCENT_PRIMARY
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg);
    let galley = p.layout_no_wrap(label.to_owned(), theme::bold_font(13.0), theme::ACCENT_BTN_TEXT);
    let start_x = rect.center().x - (galley.size().x + 16.0) * 0.5;
    paint_plus(p, Pos2::new(start_x + 5.0, rect.center().y), 9.0, theme::ACCENT_BTN_TEXT);
    p.galley(
        Pos2::new(start_x + 16.0, rect.center().y - galley.size().y * 0.5),
        galley,
        theme::ACCENT_BTN_TEXT,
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
    p.line_segment([Pos2::new(c.x + 2.2, c.y + 2.2), Pos2::new(c.x + 6.0, c.y + 6.0)], s);
}

fn paint_gear(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    p.circle_stroke(c, 5.2, s);
    p.circle_stroke(c, 2.0, s);
}
