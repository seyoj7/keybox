use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};

pub fn paint_lock_icon(p: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.6, color);
    let body = Rect::from_center_size(Pos2::new(c.x, c.y + 3.0), Vec2::new(13.0, 9.5));
    p.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Middle);

    let shackle_c = Pos2::new(c.x, body.top() - 1.5);
    let r = 3.8;
    let pts: Vec<Pos2> = (0..=10)
        .map(|i| {
            let a = std::f32::consts::PI + (i as f32 / 10.0) * std::f32::consts::PI;
            Pos2::new(shackle_c.x + a.cos() * r, shackle_c.y + a.sin() * r)
        })
        .collect();
    p.add(egui::Shape::line(pts, stroke));
    for sign in [-1.0, 1.0] {
        let x = shackle_c.x + sign * r;
        p.line_segment(
            [Pos2::new(x, shackle_c.y), Pos2::new(x, body.top())],
            stroke,
        );
    }
}

pub fn paint_eye_icon(p: &egui::Painter, c: Pos2, size: f32, open: bool, color: Color32) {
    let s = size / 24.0;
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

pub fn paint_fingerprint_icon(p: &egui::Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7 * s, color);
    for (rx, ry, start_deg, end_deg) in [
        (13.0_f32, 15.0_f32, 200.0_f32, 345.0_f32),
        (9.5, 11.5, 185.0, 355.0),
        (6.0, 8.0, 175.0, 350.0),
        (9.5, 11.5, 25.0, 120.0),
        (6.0, 8.0, 30.0, 145.0),
        (2.8, 5.2, 200.0, 360.0),
    ] {
        let steps = 16;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let a = (start_deg + (end_deg - start_deg) * t).to_radians();
                Pos2::new(center.x + a.cos() * rx * s, center.y + a.sin() * ry * s)
            })
            .collect();
        p.add(egui::Shape::line(pts, stroke));
    }
}

pub fn paint_trash_icon(p: &egui::Painter, c: Pos2, scale: f32, color: Color32) {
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

pub fn paint_pencil_icon(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub fn paint_plus(p: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    let s = Stroke::new(1.7, color);
    p.line_segment([Pos2::new(c.x - h, c.y), Pos2::new(c.x + h, c.y)], s);
    p.line_segment([Pos2::new(c.x, c.y - h), Pos2::new(c.x, c.y + h)], s);
}

pub fn paint_search_icon(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub fn paint_gear(p: &egui::Painter, c: Pos2, color: Color32) {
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

pub fn paint_clipped_text(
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
