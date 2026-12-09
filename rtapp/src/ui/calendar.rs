//! Month calendar: the home screen.

use crate::app::{App, Route, Cell};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Vec2};

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    header(app, ui, p);
    weekday_row(app, ui, p);
    grid(app, ui, p);
    ui.add_space(6.0);
    selected_card(app, ui, p);
    floating_add(app, ui, p);
}

fn header(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}年", app.month.year))
                        .size(17.0)
                        .color(p.text_secondary),
                );
                ui.label(
                    RichText::new(format!("{}月", app.month.month))
                        .size(40.0)
                        .strong()
                        .color(p.text_primary),
                );
            });
            if let Some(day) = &app.selected_day {
                ui.label(
                    RichText::new(format!(
                        "{}{}年 · 农历{}",
                        day.lunar.year_name, day.lunar.zodiac, day.lunar.month_name
                    ))
                    .size(13.0)
                    .color(p.text_secondary),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::circle_button(ui, p, ">", p.lavender, p.text_secondary).clicked() {
                let next = app.month.first_of_month().add_months(1);
                app.show_month(next);
            }
            if theme::pill(ui, p, "今天", true).clicked() {
                app.go_today();
            }
            if theme::circle_button(ui, p, "<", p.lavender, p.text_secondary).clicked() {
                let previous = app.month.first_of_month().add_months(-1);
                app.show_month(previous);
            }
        });
    });
    ui.add_space(4.0);
}

fn weekday_row(app: &App, ui: &mut egui::Ui, p: &Palette) {
    let labels = crate::app::weekday_labels(app.settings.week_start_monday);
    let width = ui.available_width();
    let cell = width / 7.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (index, label) in labels.iter().enumerate() {
            let weekend = if app.settings.week_start_monday {
                index >= 5
            } else {
                index == 0 || index == 6
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell, 20.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *label,
                FontId::new(12.5, egui::FontFamily::Proportional),
                if weekend { p.weekend } else { p.text_secondary },
            );
        }
    });
}

fn grid(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let width = ui.available_width();
    let cell = width / 7.0;
    let cell_height = 54.0;
    let mut clicked: Option<Date> = None;
    let settings = app.settings.clone();
    let today = app.today;
    let selected = app.selected;

    for row in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for col in 0..7 {
                let index = row * 7 + col;
                let Some(cell_data) = app.cells.get(index).cloned() else {
                    continue;
                };
                cell_widget(
                    ui,
                    p,
                    &cell_data,
                    Vec2::new(cell, cell_height),
                    &settings,
                    today,
                    selected,
                    &mut clicked,
                );
            }
        });
    }

    if let Some(date) = clicked {
        app.select_day(date);
    }
}

#[allow(clippy::too_many_arguments)]
fn cell_widget(
    ui: &mut egui::Ui,
    p: &Palette,
    cell: &Cell,
    size: Vec2,
    settings: &crate::data::Settings,
    today: Date,
    selected: Date,
    clicked: &mut Option<Date>,
) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *clicked = Some(cell.date);
    }
    let is_selected = cell.date == selected;
    let is_today = cell.date == today;
    let painter = ui.painter();

    if is_selected {
        painter.rect_filled(rect.shrink2(Vec2::new(2.0, 2.0)), CornerRadius::same(14), p.accent_soft);
    }

    if !cell.in_month {
        // Dim neighbouring months a little, but keep the cells tappable.
        painter.rect_filled(rect, CornerRadius::same(12), p.background);
    }

    let weekend = cell.date.is_weekend();
    let number_color = if is_selected {
        p.accent_deep
    } else if !cell.in_month {
        p.text_tertiary
    } else if is_today {
        p.accent
    } else if weekend {
        p.weekend
    } else {
        p.text_primary
    };

    painter.text(
        egui::pos2(rect.center().x - 5.0, rect.top() + 16.0),
        egui::Align2::CENTER_CENTER,
        cell.date.day.to_string(),
        FontId::new(19.0, egui::FontFamily::Proportional),
        number_color,
    );

    // 休 / 班 badge
    if settings.show_holiday {
        if let Some(holiday) = &cell.holiday {
            let (bg, fg) = if holiday.off {
                (p.mint_container, p.mint_text)
            } else {
                (p.accent_container, p.work)
            };
            let badge_rect = egui::Rect::from_min_size(
                egui::pos2(rect.center().x + 9.0, rect.top() + 8.0),
                Vec2::new(15.0, 13.0),
            );
            painter.rect_filled(badge_rect, CornerRadius::same(4), bg);
            painter.text(
                badge_rect.center(),
                egui::Align2::CENTER_CENTER,
                if holiday.off { "休" } else { "班" },
                FontId::new(9.0, egui::FontFamily::Proportional),
                fg,
            );
        }
    }

    // Secondary line: festival > solar term > lunar day
    if settings.show_lunar && cell.in_month {
        if let Some(day) = &cell.month_day {
            let (text, color) = if let Some(festival) = day.festivals.first() {
                (festival.clone(), p.accent_deep)
            } else if let Some(term) = &day.solar_term {
                (term.clone(), p.lavender_text)
            } else {
                (day.lunar_day_name.clone(), p.text_tertiary)
            };
            if !text.is_empty() {
                painter.text(
                    egui::pos2(rect.center().x, rect.top() + 36.0),
                    egui::Align2::CENTER_CENTER,
                    text,
                    FontId::new(10.0, egui::FontFamily::Proportional),
                    color,
                );
            }
        }
    }

    if settings.show_dots && cell.has_events {
        painter.circle_filled(
            egui::pos2(rect.center().x, rect.bottom() - 8.0),
            2.2,
            p.accent,
        );
    }
}

fn selected_card(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let date = app.selected;
    let mut open_detail = false;
    let mut edit_event: Option<i64> = None;
    let events = app.events_on(date);
    let info = app.selected_day.clone();

    theme::card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{}月{}日", date.month, date.day))
                    .size(19.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new(date.weekday_label())
                    .size(14.0)
                    .color(p.text_primary),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(RichText::new("查看").size(14.0).color(p.accent)).frame(false))
                    .clicked()
                {
                    open_detail = true;
                }
            });
        });

        let mut line = String::new();
        if let Some(info) = &info {
            line.push_str(&format!("农历{}", info.lunar.full));
            if date == app.today {
                line.push_str(" · 今天");
            }
            if let Some(term) = &info.solar_term {
                line.push_str(&format!(" · {term}"));
            }
            if let Some(almanac) = &info.almanac {
                if !almanac.yi.is_empty() {
                    line.push_str(&format!(" · 宜{}", almanac.yi.iter().take(2).cloned().collect::<Vec<_>>().join("、")));
                }
            }
        }
        ui.label(RichText::new(line).size(12.5).color(p.text_secondary));
        ui.add_space(8.0);

        if events.is_empty() {
            ui.label(RichText::new("这一天还没有安排").size(14.0).color(p.text_tertiary));
        } else {
            for event in events.iter().take(3) {
                let response = ui
                    .scope(|ui| {
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(Vec2::new(4.0, 28.0), Sense::hover());
                            ui.painter().rect_filled(dot, CornerRadius::same(2), p.accent);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&event.title).size(15.0).color(p.text_primary));
                                let mut sub = event.time_label();
                                if event.repeat.is_repeating() {
                                    sub.push_str(" · ");
                                    sub.push_str(&event.repeat.summary());
                                }
                                ui.label(RichText::new(sub).size(11.5).color(p.text_tertiary));
                            });
                        });
                    })
                    .response;
                if response.interact(Sense::click()).clicked() {
                    edit_event = Some(event.id);
                }
            }
        }
    });

    if open_detail {
        app.navigate(Route::Day(date));
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            let editor = crate::ui::editor::Editor::new(Some(event), date);
            app.editor = Some(editor);
            app.navigate(Route::Editor);
        }
    }
}

fn floating_add(app: &mut App, ui: &egui::Ui, p: &Palette) {
    let screen = ui.max_rect();
    let position = egui::pos2(screen.right() - 86.0, screen.bottom() - 96.0);
    let mut add = false;
    egui::Area::new(egui::Id::new("calendar_fab"))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::click());
            ui.painter().circle_filled(rect.center(), 29.0, p.accent);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                FontId::new(30.0, egui::FontFamily::Proportional),
                Color32::WHITE,
            );
            if response.clicked() {
                add = true;
            }
        });
    if add {
        let editor = crate::ui::editor::Editor::new(None, app.selected);
        app.editor = Some(editor);
        app.navigate(Route::Editor);
    }
}
