use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const fn pm(c: u8, a: u8) -> u8 {
    ((c as u16 * a as u16 + 127) / 255) as u8
}

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(pm(r, a), pm(g, a), pm(b, a), a)
}

pub struct Palette {
    pub grad_outer: Color32,
    pub bg_sidebar: Color32,
    pub bg_content: Color32,
    pub bg_surface: Color32,
    pub bg_active: Color32,
    pub bg_input: Color32,
    pub bg_hello: Color32,
    pub lock_btn_bg: Color32,
    pub primary_btn_border: Color32,
    pub border_subtle: Color32,
    pub border_medium: Color32,
    pub border_strong: Color32,
    pub border_focus: Color32,
    pub border_hello: Color32,
    pub accent_primary: Color32,
    pub accent_primary_dim: Color32,
    pub accent_hover: Color32,
    pub accent_btn_text: Color32,
    pub text_main: Color32,
    pub text_main_dim: Color32,
    pub text_muted: Color32,
    pub text_muted_dim: Color32,
    pub text_dim: Color32,
    pub text_footer: Color32,
    pub modal_backdrop: Color32,
}

const DARK: Palette = Palette {
    grad_outer: Color32::from_rgb(0x05, 0x06, 0x09),
    bg_sidebar: Color32::from_rgb(0x11, 0x14, 0x1d),
    bg_content: Color32::from_rgb(0x0d, 0x11, 0x17),
    bg_surface: Color32::from_rgb(0x16, 0x1b, 0x22),
    bg_active: Color32::from_rgb(0x1e, 0x24, 0x33),
    bg_input: rgba(13, 16, 23, 195),
    bg_hello: rgba(16, 20, 28, 175),
    lock_btn_bg: rgba(255, 255, 255, 13),
    primary_btn_border: rgba(255, 255, 255, 45),
    border_subtle: rgba(255, 255, 255, 13),
    border_medium: rgba(255, 255, 255, 20),
    border_strong: rgba(255, 255, 255, 26),
    border_focus: rgba(129, 140, 248, 128),
    border_hello: Color32::from_rgb(0x26, 0x31, 0x47),
    accent_primary: Color32::from_rgb(0x81, 0x8c, 0xf8),
    accent_primary_dim: rgba(0x81, 0x8c, 0xf8, 158),
    accent_hover: Color32::from_rgb(0x94, 0x9e, 0xf9),
    accent_btn_text: Color32::from_rgb(0x0b, 0x0f, 0x1a),
    text_main: Color32::WHITE,
    text_main_dim: rgba(255, 255, 255, 158),
    text_muted: Color32::from_rgb(0x8e, 0x98, 0xa8),
    text_muted_dim: rgba(0x8e, 0x98, 0xa8, 158),
    text_dim: Color32::from_rgb(0x52, 0x5e, 0x73),
    text_footer: Color32::from_rgb(0x5b, 0x65, 0x77),
    modal_backdrop: rgba(5, 6, 9, 175),
};

const LIGHT: Palette = Palette {
    grad_outer: Color32::from_rgb(0xbf, 0xc9, 0xd6),
    bg_sidebar: Color32::from_rgb(0xd1, 0xda, 0xe5),
    bg_content: Color32::from_rgb(0xe8, 0xed, 0xf3),
    bg_surface: Color32::from_rgb(0xdc, 0xe3, 0xec),
    bg_active: Color32::from_rgb(0xbf, 0xc9, 0xd6),
    bg_input: rgba(235, 240, 246, 230),
    bg_hello: rgba(220, 227, 236, 210),
    lock_btn_bg: rgba(0, 0, 0, 15),
    primary_btn_border: rgba(0, 0, 0, 28),
    border_subtle: rgba(0, 0, 0, 15),
    border_medium: rgba(0, 0, 0, 22),
    border_strong: rgba(0, 0, 0, 34),
    border_focus: rgba(99, 102, 241, 128),
    border_hello: Color32::from_rgb(0xbf, 0xc9, 0xd6),
    accent_primary: Color32::from_rgb(0x63, 0x66, 0xf1),
    accent_primary_dim: rgba(0x63, 0x66, 0xf1, 158),
    accent_hover: Color32::from_rgb(0x4f, 0x46, 0xe5),
    accent_btn_text: Color32::WHITE,
    text_main: Color32::from_rgb(0x0f, 0x17, 0x2a),
    text_main_dim: rgba(0x0f, 0x17, 0x2a, 158),
    text_muted: Color32::from_rgb(0x47, 0x55, 0x69),
    text_muted_dim: rgba(0x47, 0x55, 0x69, 158),
    text_dim: Color32::from_rgb(0x64, 0x74, 0x8b),
    text_footer: Color32::from_rgb(0x47, 0x55, 0x69),
    modal_backdrop: rgba(15, 23, 42, 110),
};

static LIGHT_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn apply(ctx: &egui::Context, mode: &str) {
    let light = match mode {
        "Light" => true,
        "Dark" => false,
        _ => ctx.system_theme() == Some(egui::Theme::Light),
    };
    LIGHT_ACTIVE.store(light, Ordering::Relaxed);
    let egui_theme = if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    };
    if ctx.theme() != egui_theme {
        ctx.set_theme(egui_theme);
    }
}

pub fn is_light() -> bool {
    LIGHT_ACTIVE.load(Ordering::Relaxed)
}

pub fn palette() -> &'static Palette {
    if is_light() { &LIGHT } else { &DARK }
}

pub const LOCK_BTN_BG_HOVER: Color32 = rgba(239, 68, 68, 38);
pub const LOCK_BTN_TEXT_HOVER: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const DELETE_BG_HOVER: Color32 = rgba(239, 68, 68, 26);
pub const DELETE_BG_HOLD: Color32 = rgba(239, 68, 68, 38);
pub const DELETE_RING_BG: Color32 = rgba(239, 68, 68, 51);

pub const PROFILE_COLORS: [Color32; 6] = [
    Color32::from_rgb(0x81, 0x8c, 0xf8),
    Color32::from_rgb(0x10, 0xb9, 0x81),
    Color32::from_rgb(0xf5, 0x9e, 0x0b),
    Color32::from_rgb(0xec, 0x48, 0x99),
    Color32::from_rgb(0x06, 0xb6, 0xd4),
    Color32::from_rgb(0xf9, 0x73, 0x16),
];

pub const TEXT_ERROR: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);

pub const CLOSE_HOVER: Color32 = Color32::from_rgb(0xe8, 0x11, 0x23);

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
