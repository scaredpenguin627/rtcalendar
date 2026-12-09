//! Shared screen chrome: bottom navigation, date picker, small helpers.

pub mod agenda;
pub mod calendar;
pub mod day;
pub mod editor;
pub mod settings;

use crate::app::{App, Route};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, FontId, RichText, Sense, Vec2};

pub fn nav_bar(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let width = ui.available_width();
    let tab_width = width / 3.0;
    let mut clicked: Option<Route> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (route, label) in [
            (Route::Calendar, "日历"),
            (Route::Agenda, "日程"),
            (Route::Settings, "设置"),
        ] {
            let selected = app.route == route;
            let (rect, response) = ui.allocate_exact_size(Vec2::new(tab_width, 46.0), Sense::click());
            if response.clicked() {
                clicked = Some(route.clone());
            }
            let painter = ui.painter();
            if selected {
                painter.rect_filled(
                    rect.shrink2(Vec2::new(tab_width * 0.18, 4.0)),
                    egui::CornerRadius::same(16),
                    p.accent_soft,
                );
            }
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::new(14.5, egui::FontFamily::Proportional),
                if selected { p.accent_deep } else { p.text_tertiary },
            );
        }
    });
    if let Some(route) = clicked {
        app.back_stack.clear();
        app.route = route;
    }
}

pub fn page_title(ui: &mut egui::Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(26.0).strong().color(p.text_primary));
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).size(13.0).color(p.text_secondary));
        }
    });
    ui.add_space(4.0);
}

pub fn back_row(ui: &mut egui::Ui, p: &Palette, title: &str, subtitle: &str) -> bool {
    let mut back = false;
    ui.horizontal(|ui| {
        if theme::circle_button(ui, p, "<", p.lavender, p.text_secondary).clicked() {
            back = true;
        }
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(17.0).strong().color(p.text_primary));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(12.0).color(p.text_secondary));
            }
        });
    });
    back
}

/// Compact month grid used by the date picker popups.
pub fn date_picker(ui: &mut egui::Ui, p: &Palette, date: &mut Date, month: &mut Date) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if theme::circle_button(ui, p, "<", p.lavender, p.text_secondary).clicked() {
            *month = month.first_of_month().add_months(-1);
        }
        ui.label(
            RichText::new(format!("{}年{}月", month.year, month.month))
                .size(14.0)
                .color(p.text_primary),
        );
        if theme::circle_button(ui, p, ">", p.lavender, p.text_secondary).clicked() {
            *month = month.first_of_month().add_months(1);
        }
    });
    let labels = crate::app::weekday_labels(true);
    let width = ui.available_width().min(300.0);
    let cell = width / 7.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for label in labels {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell, 18.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::new(11.0, egui::FontFamily::Proportional),
                p.text_tertiary,
            );
        }
    });
    let first = month.first_of_month();
    let offset = first.weekday() as i64 - 1;
    let start = first.add_days(-offset);
    for row in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for col in 0..7 {
                let day = start.add_days((row * 7 + col) as i64);
                let selected = day == *date;
                let (rect, response) = ui.allocate_exact_size(Vec2::new(cell, 30.0), Sense::click());
                if response.clicked() {
                    *date = day;
                    changed = true;
                }
                let painter = ui.painter();
                if selected {
                    painter.rect_filled(
                        rect.shrink2(Vec2::new(4.0, 2.0)),
                        egui::CornerRadius::same(12),
                        p.accent_soft,
                    );
                }
                let color = if selected {
                    p.accent_deep
                } else if day.month == month.month {
                    p.text_primary
                } else {
                    p.text_tertiary
                };
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    day.day.to_string(),
                    FontId::new(13.0, egui::FontFamily::Proportional),
                    color,
                );
            }
        });
    }
    changed
}
