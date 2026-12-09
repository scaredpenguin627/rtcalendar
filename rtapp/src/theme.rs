//! The macaron look: palette, typography and the few widgets that give the app
//! its personality (rounded cards, pills, switches).

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    System,
    Light,
    Dark,
    Black,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_sunken: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub accent: Color32,
    pub accent_deep: Color32,
    pub accent_soft: Color32,
    pub accent_container: Color32,
    pub mint: Color32,
    pub mint_container: Color32,
    pub mint_text: Color32,
    pub lavender: Color32,
    pub lavender_text: Color32,
    pub weekend: Color32,
    pub work: Color32,
    pub border: Color32,
    pub is_dark: bool,
}

pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xFB, 0xF6, 0xEF),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_alt: Color32::from_rgb(0xF7, 0xF0, 0xE8),
    surface_sunken: Color32::from_rgb(0xF4, 0xEC, 0xE3),
    text_primary: Color32::from_rgb(0x2E, 0x2A, 0x28),
    text_secondary: Color32::from_rgb(0x8B, 0x81, 0x79),
    text_tertiary: Color32::from_rgb(0xBC, 0xB3, 0xAA),
    accent: Color32::from_rgb(0xE8, 0x5C, 0x86),
    accent_deep: Color32::from_rgb(0xC9, 0x3F, 0x69),
    accent_soft: Color32::from_rgb(0xFB, 0xD9, 0xE3),
    accent_container: Color32::from_rgb(0xFD, 0xEB, 0xF1),
    mint: Color32::from_rgb(0x9F, 0xD9, 0xC7),
    mint_container: Color32::from_rgb(0xDD, 0xF3, 0xEC),
    mint_text: Color32::from_rgb(0x2F, 0x7D, 0x6A),
    lavender: Color32::from_rgb(0xE9, 0xE4, 0xF7),
    lavender_text: Color32::from_rgb(0x7E, 0x6B, 0xC4),
    weekend: Color32::from_rgb(0xE4, 0x69, 0x8A),
    work: Color32::from_rgb(0xB4, 0x53, 0x09),
    border: Color32::from_rgb(0xF1, 0xE8, 0xDD),
    is_dark: false,
};

pub const DARK: Palette = Palette {
    background: Color32::from_rgb(0x21, 0x1D, 0x1C),
    surface: Color32::from_rgb(0x2B, 0x26, 0x25),
    surface_alt: Color32::from_rgb(0x32, 0x2C, 0x2B),
    surface_sunken: Color32::from_rgb(0x27, 0x22, 0x21),
    text_primary: Color32::from_rgb(0xF5, 0xEE, 0xE8),
    text_secondary: Color32::from_rgb(0xB5, 0xAA, 0xA2),
    text_tertiary: Color32::from_rgb(0x7E, 0x73, 0x6C),
    accent: Color32::from_rgb(0xF2, 0x77, 0x9A),
    accent_deep: Color32::from_rgb(0xE8, 0x5C, 0x86),
    accent_soft: Color32::from_rgb(0x4A, 0x2C, 0x36),
    accent_container: Color32::from_rgb(0x3A, 0x25, 0x2C),
    mint: Color32::from_rgb(0x6F, 0xBC, 0xA6),
    mint_container: Color32::from_rgb(0x23, 0x3A, 0x33),
    mint_text: Color32::from_rgb(0x9B, 0xDC, 0xC8),
    lavender: Color32::from_rgb(0x33, 0x2D, 0x42),
    lavender_text: Color32::from_rgb(0xB7, 0xA8, 0xEC),
    weekend: Color32::from_rgb(0xF0, 0x85, 0xA3),
    work: Color32::from_rgb(0xE0, 0xA4, 0x58),
    border: Color32::from_rgb(0x3A, 0x33, 0x32),
    is_dark: true,
};

pub const BLACK: Palette = Palette {
    background: Color32::BLACK,
    surface: Color32::from_rgb(0x0D, 0x0C, 0x0C),
    surface_alt: Color32::from_rgb(0x15, 0x13, 0x13),
    surface_sunken: Color32::from_rgb(0x0A, 0x09, 0x09),
    border: Color32::from_rgb(0x20, 0x1D, 0x1C),
    ..DARK
};

pub fn palette(mode: Mode) -> Palette {
    match mode {
        Mode::Light => LIGHT,
        Mode::Dark => DARK,
        Mode::Black => BLACK,
        Mode::System => {
            // egui does not expose the Android system setting here; the app
            // treats "system" as light unless the platform says otherwise.
            if crate::platform::system_dark() {
                DARK
            } else {
                LIGHT
            }
        }
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    const NOTO: &[u8] = include_bytes!("../assets/NotoSansSC-Regular.otf");
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("noto_sans_sc".to_owned(), Arc::new(egui::FontData::from_static(NOTO)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "noto_sans_sc".to_owned());
    }
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals = if p.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    style.visuals.override_text_color = Some(p.text_primary);
    style.visuals.panel_fill = p.background;
    style.visuals.window_fill = p.surface;
    style.visuals.extreme_bg_color = p.surface_alt;
    style.visuals.faint_bg_color = p.surface_alt;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface_alt;
    style.visuals.widgets.hovered.bg_fill = p.surface_alt;
    style.visuals.widgets.active.bg_fill = p.accent_soft;
    style.visuals.selection.bg_fill = p.accent_soft;
    style.visuals.selection.stroke = Stroke::new(1.0, p.accent_deep);
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size = Vec2::new(44.0, 40.0);

    style.text_styles = [
        (TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(15.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
    ]
    .into();

    ctx.set_global_style(style);
}

// ---------------------------------------------------------------- widgets

/// A white rounded card with inner padding — the basic building block.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.surface)
        .corner_radius(CornerRadius::same(22))
        .inner_margin(Margin::symmetric(18, 16))
        .outer_margin(Margin::symmetric(0, 6))
        .show(ui, add)
        .inner
}

pub fn card_tinted<R>(ui: &mut Ui, p: &Palette, fill: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(22))
        .inner_margin(Margin::symmetric(18, 16))
        .outer_margin(Margin::symmetric(0, 6))
        .show(ui, add)
        .inner
}

pub fn section_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).size(12.5).color(p.text_tertiary));
    ui.add_space(2.0);
}

/// Pill button: selected uses the soft accent fill.
pub fn pill(ui: &mut Ui, p: &Palette, text: &str, selected: bool) -> Response {
    let (fill, fg) = if selected {
        (p.accent_soft, p.accent_deep)
    } else {
        (p.surface, p.text_secondary)
    };
    let text_galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(14.0, FontFamily::Proportional),
        fg,
    );
    let size = Vec2::new(text_galley.size().x + 30.0, 38.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(19), fill);
    if !selected {
        painter.rect_stroke(rect, CornerRadius::same(19), Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    }
    let pos = rect.center() - text_galley.size() / 2.0;
    painter.galley(pos, text_galley, fg);
    response
}

/// Compact tinted chip (holiday badges, 宜/忌 items).
pub fn chip(ui: &mut Ui, p: &Palette, text: &str, fg: Color32, bg: Color32, font_size: f32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(font_size, FontFamily::Proportional),
        fg,
    );
    let size = Vec2::new(galley.size().x + 14.0, galley.size().y + 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), bg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

pub fn circle_button(ui: &mut Ui, p: &Palette, glyph: &str, bg: Color32, fg: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 20.0, bg);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::new(18.0, FontFamily::Proportional),
        fg,
    );
    response
}

pub fn switch(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(48.0, 30.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let track = if *on { p.accent } else { p.surface_sunken };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(15), track);
    let knob_x = if *on { rect.right() - 15.0 } else { rect.left() + 15.0 };
    painter.circle_filled(egui::pos2(knob_x, rect.center().y), 11.0, Color32::WHITE);
    response
}

pub fn switch_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: Option<&str>, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(16.0).color(p.text_primary));
            if let Some(s) = subtitle {
                ui.label(RichText::new(s).size(12.0).color(p.text_tertiary));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if switch(ui, p, on).clicked() {
                changed = true;
            }
        });
    });
    changed
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.border);
}

/// Full-width flat row that acts like a list item.
pub fn row_button<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> Response {
    let response = ui
        .scope(|ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
        .response;
    response.interact(Sense::click())
}
