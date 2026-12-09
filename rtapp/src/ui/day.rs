//! Day detail: the 黄历 page.

use crate::app::{App, Route};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, RichText, Sense};

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette, date: Date) {
    let info = rtcore::api::day_info(date.year, date.month, date.day);
    let events = app.events_on(date);
    let holiday = app.holidays.get(&date.to_epoch_day()).cloned();
    let mut back = false;
    let mut add_event = false;
    let mut edit_event: Option<i64> = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        let subtitle = if info.ok {
            format!(
                "{} · 农历{}{}",
                date.weekday_label(),
                info.lunar.full,
                ""
            )
        } else {
            date.weekday_label().to_owned()
        };
        if crate::ui::back_row(ui, p, &crate::civil::format_ymd(date), &subtitle) {
            back = true;
        }

        theme::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                let is_today = date == app.today;
                let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(64.0), Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::same(20),
                    if is_today { p.accent } else { p.accent_soft },
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    date.day.to_string(),
                    theme::bold(30.0),
                    if is_today { egui::Color32::WHITE } else { p.accent_deep },
                );
                ui.vertical(|ui| {
                    if info.ok {
                        ui.label(theme::strong(
                            if info.lunar.full.is_empty() {
                                "农历".to_owned()
                            } else {
                                format!("农历{}", info.lunar.full)
                            },
                            17.0,
                            p.text_primary,
                        ));
                        ui.label(
                            RichText::new(format!(
                                "{}{}年 · {}月 · {}日",
                                info.ganzhi.year, info.lunar.zodiac, info.ganzhi.month, info.ganzhi.day
                            ))
                            .size(12.0)
                            .color(p.text_secondary),
                        );
                        if let Some(term) = &info.solar_term {
                            ui.label(
                                RichText::new(format!("节气 · {term}"))
                                    .size(12.0)
                                    .color(p.lavender_text),
                            );
                        }
                    } else {
                        ui.label(RichText::new("黄历数据不可用").color(p.text_secondary));
                    }
                });
            });

            let mut chips: Vec<(String, bool)> = Vec::new();
            if let Some(holiday) = &holiday {
                chips.push((format!("{} · {}", holiday.name, if holiday.off { "休" } else { "班" }), holiday.off));
            }
            if info.ok {
                for festival in info.festivals.iter().take(3) {
                    chips.push((festival.clone(), true));
                }
            }
            if !chips.is_empty() {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, off) in chips {
                        let (bg, fg) = if off {
                            (p.mint_container, p.mint_text)
                        } else {
                            (p.accent_container, p.work)
                        };
                        theme::chip(ui, p, &label, fg, bg, 12.0, true);
                    }
                });
            }
        });

        if let Some(almanac) = &info.almanac {
            theme::card(ui, p, |ui| {
                yi_ji_row(ui, p, "宜", &almanac.yi, p.mint_container, p.mint_text);
                ui.add_space(10.0);
                theme::divider(ui, p);
                ui.add_space(10.0);
                yi_ji_row(ui, p, "忌", &almanac.ji, p.accent_container, p.accent_deep);
            });

            theme::card(ui, p, |ui| {
                ui.label(theme::strong("黄历", 16.0, p.text_primary));
                ui.add_space(6.0);
                info_row(ui, p, "值神", &format!("{} · {}道", almanac.zhi_shen.name, almanac.zhi_shen.luck));
                info_row(ui, p, "建除", &format!("{}日", almanac.jian_chu));
                info_row(ui, p, "冲煞", &almanac.chong_sha);
                info_row(ui, p, "纳音", &almanac.na_yin);
                info_row(ui, p, "星宿", &format!("{} · {}", almanac.xiu.name, almanac.xiu.luck));
                info_row(ui, p, "胎神", &almanac.tai_shen);
                if !almanac.peng_zu.is_empty() {
                    info_row(ui, p, "彭祖", &almanac.peng_zu.join("；"));
                }
                if !almanac.lucky_gods.is_empty() {
                    gods(ui, p, "吉神宜趋", &almanac.lucky_gods, p.mint_container, p.mint_text);
                }
                if !almanac.unlucky_gods.is_empty() {
                    gods(ui, p, "凶煞宜忌", &almanac.unlucky_gods, p.accent_container, p.accent_deep);
                }
            });
        }

        theme::card(ui, p, |ui| {
            ui.label(theme::strong("这一天的安排", 16.0, p.text_primary));
            ui.add_space(6.0);
            if events.is_empty() {
                ui.label(RichText::new("还没有安排").size(14.0).color(p.text_tertiary));
            } else {
                for event in &events {
                    let row = ui
                        .scope(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(event.time_label())
                                        .size(13.0)
                                        .color(p.accent),
                                );
                                ui.label(RichText::new(&event.title).size(15.0).color(p.text_primary));
                            });
                        })
                        .response;
                    let hit = ui.interact(
                        row.rect,
                        egui::Id::new(("day_event", event.id)),
                        Sense::click(),
                    );
                    if hit.clicked() {
                        edit_event = Some(event.id);
                    }
                }
            }
            ui.add_space(8.0);
            if theme::action_pill(ui, p, "＋ 添加日程").clicked() {
                add_event = true;
            }
        });
        ui.add_space(16.0);
    });

    if back {
        app.back();
    }
    if add_event {
        app.editor = Some(crate::ui::editor::Editor::new(None, date));
        app.navigate(Route::Editor);
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            app.editor = Some(crate::ui::editor::Editor::new(Some(event), date));
            app.navigate(Route::Editor);
        }
    }
}

fn yi_ji_row(ui: &mut egui::Ui, p: &Palette, label: &str, items: &[String], bg: egui::Color32, fg: egui::Color32) {
    ui.horizontal_top(|ui| {
        theme::chip(ui, p, label, fg, bg, 15.0, true);
        ui.add_space(4.0);
        let text = if items.is_empty() {
            "诸事不宜".to_owned()
        } else {
            items.join("  ")
        };
        ui.label(RichText::new(text).size(14.5).color(p.text_primary));
    });
}

fn info_row(ui: &mut egui::Ui, p: &Palette, label: &str, value: &str) {
    if value.trim().is_empty() {
        return;
    }
    ui.horizontal_top(|ui| {
        ui.add_sized(
            egui::vec2(52.0, 18.0),
            egui::Label::new(RichText::new(label).size(12.5).color(p.text_secondary)),
        );
        ui.label(RichText::new(value).size(13.5).color(p.text_primary));
    });
}

fn gods(ui: &mut egui::Ui, p: &Palette, label: &str, items: &[String], bg: egui::Color32, fg: egui::Color32) {
    ui.add_space(6.0);
    ui.label(RichText::new(label).size(13.0).color(p.text_secondary));
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        for item in items {
            theme::chip(ui, p, item, fg, bg, 12.0, false);
        }
    });
}
