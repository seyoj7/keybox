use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

const fn pm(c: u8, a: u8) -> u8 {
    ((c as u16 * a as u16 + 127) / 255) as u8
}

/// Const premultiplied-alpha helper (matches `Color32::from_rgba_unmultiplied` for sRGB bytes).
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(pm(r, a), pm(g, a), pm(b, a), a)
}

// ── Background & Gradient ───────────────────────────────────

pub const GRAD_INNER: Color32 = Color32::from_rgb(0x0d, 0x12, 0x1c);
pub const GRAD_OUTER: Color32 = Color32::from_rgb(0x05, 0x06, 0x09);

pub const RAY_COOL_WIDE: Color32 = rgba(150, 200, 255, 14);
pub const RAY_COOL_MID: Color32 = rgba(180, 215, 255, 18);
pub const RAY_BRIGHT_CORE: Color32 = rgba(220, 232, 255, 16);
pub const RAY_COOL_SOFT: Color32 = rgba(150, 200, 255, 10);
pub const RAY_WARM_TINT: Color32 = rgba(234, 179, 8, 7);

pub const GLOW_OUTER: Color32 = rgba(150, 200, 255, 8);
pub const GLOW_MID: Color32 = rgba(150, 200, 255, 12);
pub const GLOW_INNER: Color32 = rgba(150, 200, 255, 14);

// ── Surfaces ────────────────────────────────────────────────

pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x11, 0x14, 0x1d);
pub const BG_CONTENT: Color32 = Color32::from_rgb(0x0d, 0x11, 0x17);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x16, 0x1b, 0x22);
pub const BG_SURFACE_HOVER: Color32 = Color32::from_rgb(0x1c, 0x21, 0x2b);
pub const BG_ACTIVE: Color32 = Color32::from_rgb(0x1e, 0x24, 0x33);

pub const BG_INPUT: Color32 = Color32::from_rgba_premultiplied(13, 16, 23, 195);
pub const BG_HELLO: Color32 = Color32::from_rgba_premultiplied(16, 20, 28, 175);

pub const LOCK_BTN_BG: Color32 = rgba(255, 255, 255, 13);
pub const LOCK_BTN_BG_HOVER: Color32 = rgba(239, 68, 68, 38);
pub const LOCK_BTN_TEXT_HOVER: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const PRIMARY_BTN_BORDER: Color32 = rgba(255, 255, 255, 45);

// ── Borders ─────────────────────────────────────────────────

pub const BORDER_SUBTLE: Color32 = rgba(255, 255, 255, 13);
pub const BORDER_MEDIUM: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
pub const BORDER_STRONG: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
pub const BORDER_FOCUS: Color32 = Color32::from_rgba_premultiplied(65, 70, 124, 128);
pub const BORDER_HELLO: Color32 = Color32::from_rgb(0x26, 0x31, 0x47);

// ── Accent ──────────────────────────────────────────────────

pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(0x81, 0x8c, 0xf8);
pub const ACCENT_PRIMARY_DIM: Color32 = rgba(0x81, 0x8c, 0xf8, 158);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x94, 0x9e, 0xf9);
pub const ACCENT_BTN_TEXT: Color32 = Color32::from_rgb(0x0b, 0x0f, 0x1a);

// ── Profile Colors ──────────────────────────────────────────

pub const PROFILE_INDIGO: Color32 = Color32::from_rgb(0x63, 0x66, 0xf1);
pub const PROFILE_EMERALD: Color32 = Color32::from_rgb(0x10, 0xb9, 0x81);
pub const PROFILE_AMBER: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);

// ── Text ────────────────────────────────────────────────────

pub const TEXT_MAIN: Color32 = Color32::WHITE;
pub const TEXT_MAIN_DIM: Color32 = rgba(255, 255, 255, 158);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x8e, 0x98, 0xa8);
pub const TEXT_MUTED_DIM: Color32 = rgba(0x8e, 0x98, 0xa8, 158);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x52, 0x5e, 0x73);
pub const TEXT_FOOTER: Color32 = Color32::from_rgb(0x5b, 0x65, 0x77);
pub const TEXT_ERROR: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);

// ── Window Controls ─────────────────────────────────────────

pub const CLOSE_HOVER: Color32 = Color32::from_rgb(0xe8, 0x11, 0x23);

// ── Layout & Spacing ────────────────────────────────────────

pub const NAVBAR_HEIGHT: f32 = 60.0;
pub const FOOTER_HEIGHT: f32 = 56.0;
pub const SIDEBAR_WIDTH: f32 = 260.0;
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
pub const FORM_MAX_WIDTH: f32 = 400.0;
pub const CONTROL_HEIGHT: f32 = 52.0;
pub const HELLO_CARD_HEIGHT: f32 = 70.0;

pub const RADIUS_INPUT: u8 = 14;
pub const RADIUS_BUTTON: u8 = 14;
pub const RADIUS_CARD: u8 = 16;
pub const RADIUS_LOCK_BTN: u8 = 8;
pub const RADIUS_WINDOW_BTN: u8 = 6;

// ── Fonts ───────────────────────────────────────────────────

pub const BOLD_FONT: &str = "bold";

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Ok(regular) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".to_owned(), Arc::new(FontData::from_owned(regular)));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "segoe".to_owned());
        }
    }

    let bold_family = if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf") {
        fonts.font_data.insert(
            "segoe_bold".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
        vec!["segoe_bold".to_owned()]
    } else {
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default()
    };
    fonts
        .families
        .insert(FontFamily::Name(BOLD_FONT.into()), bold_family);

    ctx.set_fonts(fonts);
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD_FONT.into()))
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}
