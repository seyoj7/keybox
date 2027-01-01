use eframe::egui::{self, Align2, FontId, Rect};

use crate::theme;

pub fn draw(ui: &egui::Ui, rect: Rect) {
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "Your data never leaves this device.",
        FontId::proportional(13.0),
        theme::palette().text_footer,
    );
}
