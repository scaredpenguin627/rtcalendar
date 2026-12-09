//! Event editor, including the repeat-rule state machine.

use crate::app::App;
use crate::civil::Date;
use crate::data::{Event, RepeatRule};
use crate::theme::{self, Palette};
use eframe::egui::{self, RichText, Sense};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EndMode {
    Never,
    Until,
    Count,
}

#[derive(Clone)]
pub struct Editor {
    pub id: i64,
    pub title: String,
    pub note: String,
    pub date: Date,
    pub all_day: bool,
    pub start_minute: i32,
    pub reminder: Option<i32>,
    pub kind: String,
    pub interval: i32,
    pub weekdays: Vec<u32>,
    pub end_mode: EndMode,
    pub until: Option<Date>,
    pub count: Option<i32>,
    pub lunar_month: Option<u32>,
    pub lunar_day: Option<u32>,
    pub show_date_picker: bool,
    pub picker_month: Date,
    pub show_until_picker: bool,
    pub until_picker_month: Date,
    pub confirm_delete: bool,
}

const REPEAT_KINDS: [(&str, &str); 6] = [
    ("NONE", "不重复"),
    ("DAILY", "每天"),
    ("WEEKLY", "每周"),
    ("MONTHLY", "每月"),
    ("YEARLY", "每年"),
    ("LUNAR_YEARLY", "农历生日"),
];

const REMINDERS: [(Option<i32>, &str); 7] = [
    (None, "不提醒"),
    (Some(0), "准时"),
    (Some(5), "提前5分"),
    (Some(15), "提前15分"),
    (Some(30), "提前30分"),
    (Some(60), "提前1小时"),
    (Some(1440), "提前1天"),
];

impl Editor {
    pub fn new(event: Option<&Event>, date: Date) -> Self {
        match event {
            Some(event) => Editor {
                id: event.id,
                title: event.title.clone(),
                note: event.note.clone(),
                date: event.date(),
                all_day: event.all_day,
                start_minute: event.start_minute,
                reminder: event.reminder_minutes,
                kind: event.repeat.kind.clone(),
                interval: event.repeat.interval,
                weekdays: event.repeat.weekdays.clone(),
                end_mode: if event.repeat.count.is_some() {
                    EndMode::Count
                } else if event.repeat.until_epoch_day.is_some() {
                    EndMode::Until
                } else {
                    EndMode::Never
                },
                until: event
                    .repeat
                    .until_epoch_day
                    .map(Date::from_epoch_day),
                count: event.repeat.count,
                lunar_month: event.repeat.lunar_month,
                lunar_day: event.repeat.lunar_day,
                show_date_picker: false,
                picker_month: date.first_of_month(),
                show_until_picker: false,
                until_picker_month: date.first_of_month(),
                confirm_delete: false,
            },
            None => Editor {
                id: 0,
                title: String::new(),
                note: String::new(),
                date,
                all_day: false,
                start_minute: 9 * 60,
                reminder: None,
                kind: "NONE".to_owned(),
                interval: 1,
                weekdays: Vec::new(),
                end_mode: EndMode::Never,
                until: None,
                count: None,
                lunar_month: None,
                lunar_day: None,
                show_date_picker: false,
                picker_month: date.first_of_month(),
                show_until_picker: false,
                until_picker_month: date.first_of_month(),
                confirm_delete: false,
            },
        }
    }

    /// First occurrence on/after `from`, used for the one-line preview.
    pub fn next_occurrence(&self, from: crate::civil::Date) -> Option<crate::civil::Date> {
        let rule = self.repeat_rule();
        if !rule.is_repeating() {
            return None;
        }
        let spec = rule.to_spec(self.date.to_epoch_day());
        let occurrences = rtcore::api::expand(&spec, from.to_epoch_day(), 2);
        occurrences.first().copied().map(crate::civil::Date::from_epoch_day)
    }

    fn repeat_rule(&self) -> RepeatRule {
        if self.kind == "NONE" {
            return RepeatRule::default();
        }
        let mut weekdays = self.weekdays.clone();
        if self.kind == "WEEKLY" && weekdays.is_empty() {
            weekdays = vec![self.date.weekday()];
        }
        RepeatRule {
            kind: self.kind.clone(),
            interval: self.interval.clamp(1, 99),
            until_epoch_day: if self.end_mode == EndMode::Until {
                self.until.map(|d| d.to_epoch_day()).filter(|d| *d >= self.date.to_epoch_day())
            } else {
                None
            },
            count: if self.end_mode == EndMode::Count {
                self.count
            } else {
                None
            },
            weekdays,
            lunar_month: if self.kind == "LUNAR_YEARLY" { self.lunar_month } else { None },
            lunar_day: if self.kind == "LUNAR_YEARLY" { self.lunar_day } else { None },
            leap: false,
        }
    }

    fn to_event(&self) -> Event {
        Event {
            id: self.id,
            title: self.title.trim().to_owned(),
            note: self.note.clone(),
            start_epoch_day: self.date.to_epoch_day(),
            all_day: self.all_day,
            start_minute: self.start_minute.clamp(0, 1439),
            reminder_minutes: self.reminder,
            repeat: self.repeat_rule(),
            created_at: 0,
        }
    }
}

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let Some(mut editor) = app.editor.clone() else {
        app.back();
        return;
    };

    let mut cancel = false;
    let mut save = false;
    let mut delete = false;

    // ---------------------------------------------------------- top bar
    ui.add_space(4.0);
    let row = ui
        .allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover())
        .0;
    let button_size = egui::vec2(72.0, 40.0);
    let left_rect = egui::Rect::from_min_size(row.min, button_size);
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(row.right() - button_size.x, row.top()),
        button_size,
    );
    if ui
        .put(
            left_rect,
            egui::Button::new(RichText::new("取消").size(15.0).color(p.text_secondary)).frame(false),
        )
        .clicked()
    {
        cancel = true;
    }
    let can_save = !editor.title.trim().is_empty();
    let save_color = if can_save {
        p.accent_deep
    } else {
        p.accent.linear_multiply(0.45)
    };
    // Editing an existing event gets a delete affordance in the top bar, where
    // it cannot be missed by scrolling.
    if editor.id != 0 {
        let delete_rect = egui::Rect::from_min_size(
            egui::pos2(row.right() - button_size.x - 64.0, row.top()),
            egui::vec2(64.0, 40.0),
        );
        if ui
            .put(
                delete_rect,
                egui::Button::new(RichText::new("删除").size(15.0).color(p.weekend)).frame(false),
            )
            .clicked()
        {
            editor.confirm_delete = true;
        }
    }
    if ui
        .put(
            right_rect,
            egui::Button::new(RichText::new("保存").size(15.0).color(save_color)).frame(false),
        )
        .clicked()
        && can_save
    {
        save = true;
    }
    ui.painter().text(
        row.center(),
        egui::Align2::CENTER_CENTER,
        if editor.id == 0 { "新建日程" } else { "编辑日程" },
        theme::bold(17.0),
        p.text_primary,
    );
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // ------------------------------------------------------- title
        theme::card(ui, p, |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut editor.title)
                    .hint_text("要做什么？")
                    .frame(egui::Frame::NONE)
                    .font(egui::FontId::new(19.0, egui::FontFamily::Proportional))
                    .desired_width(f32::INFINITY)
                    .margin(egui::Margin::symmetric(0, 4)),
            );
        });

        // -------------------------------------------------------- date
        theme::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}年{}月{}日 {}",
                            editor.date.year,
                            editor.date.month,
                            editor.date.day,
                            editor.date.weekday_label()
                        ))
                        .size(16.0)
                        .color(p.text_primary),
                    );
                    let info = rtcore::api::day_info(editor.date.year, editor.date.month, editor.date.day);
                    if info.ok {
                        ui.label(RichText::new(format!("农历{}", info.lunar.full)).size(12.0).color(p.text_tertiary));
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("修改").size(13.0).color(p.accent)).frame(false))
                        .clicked()
                    {
                        editor.show_date_picker = !editor.show_date_picker;
                        editor.picker_month = editor.date.first_of_month();
                    }
                });
            });
        });

        // ------------------------------------------------------- all day
        theme::card(ui, p, |ui| {
            theme::switch_row(ui, p, "全天", Some("不占用具体时间"), &mut editor.all_day);
        });

        // ---------------------------------------------------------- time
        if !editor.all_day {
            theme::card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("时间").size(16.0).color(p.text_primary));
                        ui.label(RichText::new("24 小时制").size(12.0).color(p.text_tertiary));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::circle_button(ui, p, "+", p.accent_container, p.accent_deep).clicked() {
                            editor.start_minute = (editor.start_minute + 30).rem_euclid(1440);
                        }
                        ui.label(
                            theme::strong(
                                format!("{:02}:{:02}", editor.start_minute / 60, editor.start_minute % 60),
                                24.0,
                                p.accent_deep,
                            ),
                        );
                        if theme::circle_button(ui, p, "-", p.accent_container, p.accent_deep).clicked() {
                            editor.start_minute = (editor.start_minute - 30).rem_euclid(1440);
                        }
                    });
                });
            });
        }

        // ------------------------------------------------------ reminder
        theme::section_label(ui, p, "提醒");
        ui.horizontal_wrapped(|ui| {
            for (minutes, label) in REMINDERS {
                if theme::pill(ui, p, label, editor.reminder == minutes).clicked() {
                    editor.reminder = minutes;
                }
            }
        });

        // -------------------------------------------------------- repeat
        theme::section_label(ui, p, "重复");
        ui.horizontal_wrapped(|ui| {
            for (kind, label) in REPEAT_KINDS {
                if theme::pill(ui, p, label, editor.kind == kind).clicked() {
                    editor.kind = kind.to_owned();
                    if kind == "WEEKLY" && editor.weekdays.is_empty() {
                        editor.weekdays = vec![editor.date.weekday()];
                    }
                    if kind == "LUNAR_YEARLY" && editor.lunar_month.is_none() {
                        let info = rtcore::api::day_info(editor.date.year, editor.date.month, editor.date.day);
                        if info.ok {
                            editor.lunar_month = Some(info.lunar.month);
                            editor.lunar_day = Some(info.lunar.day);
                        }
                    }
                }
            }
        });

        if editor.kind != "NONE" {
            theme::card(ui, p, |ui| {
                if editor.kind != "WEEKLY" {
                    let unit = match editor.kind.as_str() {
                        "DAILY" => "天",
                        "MONTHLY" => "个月",
                        _ => "年",
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("每 {} {unit}", editor.interval)).size(15.0).color(p.text_primary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::circle_button(ui, p, "+", p.accent_container, p.accent_deep).clicked() {
                                editor.interval = (editor.interval + 1).min(99);
                            }
                            if theme::circle_button(ui, p, "-", p.accent_container, p.accent_deep).clicked() {
                                editor.interval = (editor.interval - 1).max(1);
                            }
                        });
                    });
                }

                if editor.kind == "WEEKLY" {
                    ui.horizontal(|ui| {
                        for day in 1..=7u32 {
                            let selected = editor.weekdays.contains(&day);
                            let label = crate::data::weekday_short(day);
                            let short = label.trim_start_matches('周').to_owned();
                            if theme::pill(ui, p, &short, selected).clicked() {
                                if selected {
                                    editor.weekdays.retain(|d| *d != day);
                                } else {
                                    editor.weekdays.push(day);
                                }
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("每 {} 周", editor.interval)).size(13.0).color(p.text_secondary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::circle_button(ui, p, "+", p.accent_container, p.accent_deep).clicked() {
                                editor.interval = (editor.interval + 1).min(99);
                            }
                            if theme::circle_button(ui, p, "-", p.accent_container, p.accent_deep).clicked() {
                                editor.interval = (editor.interval - 1).max(1);
                            }
                        });
                    });
                }

                if editor.kind == "LUNAR_YEARLY" {
                    ui.label(
                        RichText::new(format!(
                            "每年农历{}月{}日",
                            editor.lunar_month.unwrap_or(1),
                            editor.lunar_day.unwrap_or(1)
                        ))
                        .size(12.0)
                        .color(p.mint_text),
                    );
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if theme::pill(ui, p, "永不", editor.end_mode == EndMode::Never).clicked() {
                        editor.end_mode = EndMode::Never;
                    }
                    if theme::pill(ui, p, "到某日", editor.end_mode == EndMode::Until).clicked() {
                        editor.end_mode = EndMode::Until;
                        if editor.until.is_none() {
                            editor.until = Some(editor.date.add_months(1));
                        }
                        editor.show_until_picker = true;
                    }
                    if theme::pill(ui, p, "共N次", editor.end_mode == EndMode::Count).clicked() {
                        editor.end_mode = EndMode::Count;
                        if editor.count.is_none() {
                            editor.count = Some(10);
                        }
                    }
                });

                if editor.end_mode == EndMode::Until {
                    ui.horizontal(|ui| {
                        let label = editor
                            .until
                            .map(|d| format!("到 {} 结束", d.iso()))
                            .unwrap_or_else(|| "选择结束日期".to_owned());
                        if ui
                            .add(egui::Button::new(RichText::new(label).size(13.0).color(p.accent)).frame(false))
                            .clicked()
                        {
                            editor.show_until_picker = true;
                        }
                    });
                }
                if editor.end_mode == EndMode::Count {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("重复次数").size(13.0).color(p.text_secondary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::circle_button(ui, p, "+", p.accent_container, p.accent_deep).clicked() {
                                editor.count = Some((editor.count.unwrap_or(1) + 1).min(999));
                            }
                            ui.label(
                                RichText::new(format!("{} 次", editor.count.unwrap_or(1)))
                                    .size(13.0)
                                    .color(p.text_primary),
                            );
                            if theme::circle_button(ui, p, "-", p.accent_container, p.accent_deep).clicked() {
                                editor.count = Some((editor.count.unwrap_or(1) - 1).max(1));
                            }
                        });
                    });
                }

                ui.add_space(4.0);
                let mut preview = format!("「{}」", editor.repeat_rule().summary());
                if let Some(next) = editor.next_occurrence(crate::civil::Date::today()) {
                    preview.push_str(&format!(
                        "  下次 {}/{}",
                        next.month,
                        next.day
                    ));
                }
                ui.label(RichText::new(preview).size(12.0).color(p.text_tertiary));
            });
        }

        // ---------------------------------------------------------- note
        theme::section_label(ui, p, "备注");
        theme::card(ui, p, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut editor.note)
                    .hint_text("备注（可选）")
                    .frame(egui::Frame::NONE)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        });

        ui.add_space(24.0);
    });

    // ---------------------------------------------------- date pickers
    if editor.show_date_picker {
        let mut open = true;
        let mut picked = editor.date;
        egui::Window::new("选择日期")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                if crate::ui::date_picker(ui, p, &mut picked, &mut editor.picker_month) {
                    editor.date = picked;
                    editor.show_date_picker = false;
                    if editor.kind == "LUNAR_YEARLY" {
                        let info = rtcore::api::day_info(picked.year, picked.month, picked.day);
                        if info.ok {
                            editor.lunar_month = Some(info.lunar.month);
                            editor.lunar_day = Some(info.lunar.day);
                        }
                    }
                }
            });
        if !open {
            editor.show_date_picker = false;
        }
    }

    if editor.show_until_picker {
        let mut open = true;
        let mut picked = editor.until.unwrap_or(editor.date);
        egui::Window::new("结束日期")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                if crate::ui::date_picker(ui, p, &mut picked, &mut editor.until_picker_month) {
                    editor.until = Some(picked);
                    editor.show_until_picker = false;
                }
            });
        if !open {
            editor.show_until_picker = false;
        }
    }

    if editor.confirm_delete {
        // Material-style dialog, like 1.x: title left, actions as text buttons.
        let modal = egui::Modal::new(egui::Id::new("delete_event_modal")).show(ui.ctx(), |ui| {
            ui.set_width(260.0);
            ui.label(theme::strong("删除这条日程？", 18.0, p.text_primary));
            ui.add_space(8.0);
            ui.label(
                RichText::new("删除后无法恢复。")
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(theme::strong("删除", 15.0, p.weekend))
                            .frame(false),
                    )
                    .clicked()
                {
                    delete = true;
                }
                ui.add_space(10.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("取消").size(15.0).color(p.text_secondary),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    editor.confirm_delete = false;
                }
            });
        });
        if modal.should_close() {
            editor.confirm_delete = false;
        }
    }
    // ------------------------------------------------------------- apply
    if cancel {
        app.editor = None;
        app.back();
        return;
    }
    if save {
        let event = editor.to_event();
        app.editor = None;
        app.upsert_event(event);
        app.back();
        return;
    }
    if delete {
        app.editor = None;
        app.delete_event(editor.id);
        app.back();
        return;
    }
    app.editor = Some(editor);
}
