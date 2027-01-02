use eframe::egui::{self, CursorIcon, Rect, ResizeDirection, ViewportCommand};

pub fn handle_window_resize(ui: &mut egui::Ui, rect: Rect) {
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
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}
