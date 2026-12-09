//! Agenda: every occurrence in the next 90 days, grouped by day.

use crate::app::{App, Route};
use crate::civil::Date;
use crate::data::Event;
use crate::theme::{self, Palette};
use eframe::egui::{self, RichText, Sense};

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let today = app.today;
    let horizon = today.to_epoch_day() + 90;

    let mut entries: Vec<(Date, Event)> = Vec::new();
    for event in &app.events {
        for epoch in app.occurrences(event, today.to_epoch_day(), 90) {
            if epoch > horizon {
                break;
            }
            entries.push((Date::from_epoch_day(epoch), event.clone()));
        }
    }
    entries.sort_by_key(|(date, event)| (date.to_epoch_day(), event.all_day, event.start_minute));

    let mut open_day: Option<Date> = None;
    let mut edit_event: Option<i64> = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::ui::page_title(ui, p, "日程", &format!("共 {} 项待办", entries.len()));
        ui.add_space(4.0);

        if entries.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("🌤️").size(36.0));
                ui.add_space(6.0);
                ui.label(theme::strong("还没有任何日程", 17.0, p.text_primary));
                ui.label(RichText::new("回到日历，点右下角的 + 记一件事").size(13.0).color(p.text_tertiary));
            });
            return;
        }

        let mut last_date: Option<Date> = None;
        for (date, event) in &entries {
            if last_date != Some(*date) {
                last_date = Some(*date);
                ui.add_space(8.0);
                let mut header_clicked = false;
                ui.horizontal(|ui| {
                    ui.label(theme::strong(
                        format!("{}月{}日", date.month, date.day),
                        17.0,
                        p.text_primary,
                    ));
                    ui.label(RichText::new(date.weekday_label()).size(13.0).color(p.text_secondary));
                    if *date == today {
                        ui.label(RichText::new("今天").size(12.0).color(p.accent));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new(theme::strong("查看", 12.5, p.accent_deep)).frame(false))
                            .clicked()
                        {
                            header_clicked = true;
                        }
                    });
                });
                if header_clicked {
                    open_day = Some(*date);
                }
            }

            let inner = ui
                .scope(|ui| {
                    let (bar, _) = theme::event_tint(p, event.id);
                    theme::card(ui, p, |ui| {
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(egui::Vec2::new(4.0, 32.0), Sense::hover());
                            ui.painter().rect_filled(dot, egui::CornerRadius::same(2), bar);
                            ui.add_sized(
                                egui::vec2(52.0, 20.0),
                                egui::Label::new(
                                    theme::strong(
                                        event.time_label(),
                                        13.5,
                                        if event.all_day { p.mint_text } else { bar },
                                    ),
                                ),
                            );
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&event.title).size(15.5).color(p.text_primary));
                                let mut sub = event.repeat.summary();
                                if event.reminder_minutes.is_some() {
                                    sub.push_str(" · ");
                                    sub.push_str(&event.reminder_label());
                                }
                                ui.label(RichText::new(sub).size(12.0).color(p.text_secondary));
                            });
                        });
                    });
                })
                .response;
            if ui
                .interact(
                    inner.rect,
                    egui::Id::new(("agenda_event", event.id)),
                    Sense::click(),
                )
                .clicked()
            {
                edit_event = Some(event.id);
            }
        }
        ui.add_space(20.0);
    });

    if let Some(date) = open_day {
        app.select_day(date);
        app.navigate(Route::Day(date));
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            let date = event.date();
            app.editor = Some(crate::ui::editor::Editor::new(Some(event), date));
            app.navigate(Route::Editor);
        }
    }
}
