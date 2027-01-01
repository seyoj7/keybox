use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke};

use crate::theme;

pub(super) fn paint_trash_icon(p: &egui::Painter, c: Pos2, scale: f32, color: Color32) {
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

pub(super) fn paint_pencil_icon(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub(super) fn draw_add_button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str) -> bool {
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
    paint_plus(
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

pub(super) fn paint_clipped_text(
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

pub(super) fn paint_plus(p: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    let s = Stroke::new(1.7, color);
    p.line_segment([Pos2::new(c.x - h, c.y), Pos2::new(c.x + h, c.y)], s);
    p.line_segment([Pos2::new(c.x, c.y - h), Pos2::new(c.x, c.y + h)], s);
}

pub(super) fn paint_search_icon(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub(super) fn paint_gear(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub(super) fn paint_eye_icon(p: &egui::Painter, c: Pos2, open: bool, color: Color32) {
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
