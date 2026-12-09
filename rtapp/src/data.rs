//! Persistence models. The JSON shapes are shared with the Kotlin widget
//! shim, so field names are camelCase and match `app/.../Models.kt` exactly.

use crate::civil::Date;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RepeatRule {
    #[serde(rename = "type", default = "none_type")]
    pub kind: String,
    #[serde(default = "one")]
    pub interval: i32,
    #[serde(rename = "untilEpochDay", default)]
    pub until_epoch_day: Option<i64>,
    #[serde(default)]
    pub count: Option<i32>,
    #[serde(default)]
    pub weekdays: Vec<u32>,
    #[serde(rename = "lunarMonth", default)]
    pub lunar_month: Option<u32>,
    #[serde(rename = "lunarDay", default)]
    pub lunar_day: Option<u32>,
    #[serde(default)]
    pub leap: bool,
}

fn none_type() -> String {
    "NONE".to_owned()
}
fn one() -> i32 {
    1
}

impl Default for RepeatRule {
    fn default() -> Self {
        RepeatRule {
            kind: "NONE".to_owned(),
            interval: 1,
            until_epoch_day: None,
            count: None,
            weekdays: Vec::new(),
            lunar_month: None,
            lunar_day: None,
            leap: false,
        }
    }
}

impl RepeatRule {
    pub fn is_repeating(&self) -> bool {
        self.kind != "NONE"
    }

    pub fn unit(&self) -> &'static str {
        match self.kind.as_str() {
            "DAILY" => "天",
            "WEEKLY" => "周",
            "MONTHLY" => "个月",
            "YEARLY" | "LUNAR_YEARLY" => "年",
            _ => "",
        }
    }

    pub fn summary(&self) -> String {
        if !self.is_repeating() {
            return "不重复".to_owned();
        }
        let base = match self.kind.as_str() {
            "DAILY" => {
                if self.interval > 1 {
                    format!("每{}天", self.interval)
                } else {
                    "每天".to_owned()
                }
            }
            "WEEKLY" => {
                let days = if self.weekdays.is_empty() {
                    String::new()
                } else {
                    self.weekdays
                        .iter()
                        .map(|d| weekday_short(*d))
                        .collect::<Vec<_>>()
                        .join("、")
                };
                if self.interval > 1 {
                    format!("每{}周 {}", self.interval, days)
                } else if days.is_empty() {
                    "每周".to_owned()
                } else {
                    format!("每周 {}", days)
                }
            }
            "MONTHLY" => {
                if self.interval > 1 {
                    format!("每{}个月", self.interval)
                } else {
                    "每月".to_owned()
                }
            }
            "YEARLY" => {
                if self.interval > 1 {
                    format!("每{}年", self.interval)
                } else {
                    "每年".to_owned()
                }
            }
            "LUNAR_YEARLY" => "每年（农历）".to_owned(),
            _ => "不重复".to_owned(),
        };
        let tail = if let Some(count) = self.count {
            format!("，共{count}次")
        } else if let Some(until) = self.until_epoch_day {
            format!("，到{}", Date::from_epoch_day(until).iso())
        } else {
            String::new()
        };
        format!("{base}{tail}")
    }

    pub fn to_spec(&self, start_epoch_day: i64) -> rtcore::api::RepeatSpec {
        rtcore::api::RepeatSpec {
            kind: self.kind.clone(),
            interval: self.interval.max(1),
            start_epoch_day,
            count: self.count,
            until_epoch_day: self.until_epoch_day,
            weekdays: self.weekdays.clone(),
            lunar_month: self.lunar_month,
            lunar_day: self.lunar_day,
            leap: self.leap,
        }
    }
}

pub fn weekday_short(day: u32) -> &'static str {
    match day {
        1 => "周一",
        2 => "周二",
        3 => "周三",
        4 => "周四",
        5 => "周五",
        6 => "周六",
        _ => "周日",
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Event {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub note: String,
    #[serde(rename = "startEpochDay", default)]
    pub start_epoch_day: i64,
    #[serde(rename = "allDay", default)]
    pub all_day: bool,
    #[serde(rename = "startMinute", default = "default_minute")]
    pub start_minute: i32,
    #[serde(rename = "reminderMinutes", default)]
    pub reminder_minutes: Option<i32>,
    #[serde(default)]
    pub repeat: RepeatRule,
    #[serde(rename = "createdAt", default)]
    pub created_at: i64,
}

fn default_minute() -> i32 {
    9 * 60
}

impl Event {
    pub fn date(&self) -> Date {
        Date::from_epoch_day(self.start_epoch_day)
    }

    pub fn time_label(&self) -> String {
        if self.all_day {
            "全天".to_owned()
        } else {
            format!("{:02}:{:02}", self.start_minute / 60, self.start_minute % 60)
        }
    }

    pub fn reminder_label(&self) -> String {
        match self.reminder_minutes {
            None => "不提醒".to_owned(),
            Some(0) => "准时".to_owned(),
            Some(5) => "提前5分".to_owned(),
            Some(15) => "提前15分".to_owned(),
            Some(30) => "提前30分".to_owned(),
            Some(60) => "提前1小时".to_owned(),
            Some(1440) => "提前1天".to_owned(),
            Some(m) => format!("提前{m}分"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    #[serde(rename = "weekStartMonday", default = "yes")]
    pub week_start_monday: bool,
    #[serde(rename = "showLunar", default = "yes")]
    pub show_lunar: bool,
    #[serde(rename = "showHoliday", default = "yes")]
    pub show_holiday: bool,
    #[serde(rename = "showDots", default = "yes")]
    pub show_dots: bool,
    #[serde(rename = "widgetStyle", default = "macaron_style")]
    pub widget_style: String,
    #[serde(rename = "widgetAlpha", default = "hundred")]
    pub widget_alpha: i32,
    #[serde(rename = "themeMode", default = "system_mode")]
    pub theme_mode: String,
    /// Keep the holiday calendar fresh from ChinaCalendar. 0 = off,
    /// otherwise the interval in months (1, 3, 6, 12).
    #[serde(rename = "holidayUpdateMonths", default = "update_monthly")]
    pub holiday_update_months: i32,
    #[serde(rename = "autoUpdateHolidays", default = "yes")]
    pub auto_update_holidays: bool,
}

fn yes() -> bool {
    true
}
fn hundred() -> i32 {
    100
}
fn macaron_style() -> String {
    "MACARON".to_owned()
}
fn system_mode() -> String {
    "SYSTEM".to_owned()
}

fn update_monthly() -> i32 {
    1
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            week_start_monday: true,
            show_lunar: true,
            show_holiday: true,
            show_dots: true,
            widget_style: "MACARON".to_owned(),
            widget_alpha: 100,
            theme_mode: "SYSTEM".to_owned(),
            holiday_update_months: 1,
            auto_update_holidays: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HolidayEntry {
    pub date: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "yes")]
    pub off: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HolidayFile {
    #[serde(default)]
    pub schema: i32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub entries: Vec<HolidayEntry>,
}

/// Bundled dataset, compiled into the library so the app needs no asset IO.
pub fn bundled_holidays() -> HolidayFile {
    const RAW: &str = include_str!("../../data/holidays.json");
    serde_json::from_str(RAW).unwrap_or(HolidayFile {
        schema: 2,
        source: "内置数据缺失".to_owned(),
        entries: Vec::new(),
    })
}

pub struct Store {
    pub dir: PathBuf,
}

impl Store {
    pub fn new() -> Self {
        let mut dir = crate::platform::files_dir();
        dir.push("state");
        let _ = std::fs::create_dir_all(&dir);
        Store { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn read<T: for<'de> Deserialize<'de>>(&self, name: &str) -> Option<T> {
        let text = std::fs::read_to_string(self.path(name)).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn write_value<T: Serialize>(&self, name: &str, value: &T) {
        self.write(name, value);
    }

    fn write<T: Serialize>(&self, name: &str, value: &T) {
        if let Ok(text) = serde_json::to_string_pretty(value) {
            let _ = std::fs::write(self.path(name), text);
        }
    }

    pub fn load_events(&self) -> Vec<Event> {
        self.read::<Vec<Event>>("events.json").unwrap_or_default()
    }

    pub fn save_events(&self, events: &[Event]) {
        self.write("events.json", &events);
    }

    pub fn load_settings(&self) -> Settings {
        self.read::<Settings>("settings.json").unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) {
        self.write("settings.json", settings);
    }

    pub fn load_imported_holidays(&self) -> Option<HolidayFile> {
        self.read::<HolidayFile>("holidays.json")
    }

    /// Downloaded by the Kotlin side (ChinaCalendar); replaces bundled years.
    pub fn load_remote_holidays(&self) -> Option<HolidayFile> {
        self.read::<HolidayFile>("remote-holidays.json")
    }

    pub fn remote_meta(&self) -> Option<RemoteMeta> {
        self.read::<RemoteMeta>("remote-meta.json")
    }

    pub fn save_imported_holidays(&self, file: &HolidayFile) {
        self.write("holidays.json", file);
    }

    pub fn clear_imported_holidays(&self) {
        let _ = std::fs::remove_file(self.path("holidays.json"));
    }

    pub fn next_event_id(&self, events: &[Event]) -> i64 {
        events.iter().map(|e| e.id).max().unwrap_or(0) + 1
    }
}

pub fn holiday_map(file: &HolidayFile) -> HashMap<i64, HolidayEntry> {
    let mut map = HashMap::new();
    for entry in &file.entries {
        if let Some(date) = parse_iso_date(&entry.date) {
            map.insert(date.to_epoch_day(), entry.clone());
        }
    }
    map
}

pub fn parse_iso_date(value: &str) -> Option<Date> {
    let mut parts = value.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    if (1..=12).contains(&m) && (1..=31).contains(&d) {
        Some(Date::new(y, m, d))
    } else {
        None
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RemoteMeta {
    #[serde(rename = "lastUpdate", default)]
    pub last_update: i64,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub url: String,
}

/// Bundled data with the downloaded years layered on top (remote wins).
pub fn merge_holidays(bundled: &HolidayFile, remote: Option<&HolidayFile>) -> HolidayFile {
    let Some(remote) = remote else {
        return bundled.clone();
    };
    if remote.entries.is_empty() {
        return bundled.clone();
    }
    let remote_years: std::collections::HashSet<&str> = remote
        .entries
        .iter()
        .filter_map(|entry| entry.date.get(0..4))
        .collect();
    let mut entries: Vec<HolidayEntry> = bundled
        .entries
        .iter()
        .filter(|entry| {
            entry
                .date
                .get(0..4)
                .map(|year| !remote_years.contains(year))
                .unwrap_or(true)
        })
        .cloned()
        .collect();
    entries.extend(remote.entries.iter().cloned());
    entries.sort_by(|a, b| a.date.cmp(&b.date));
    entries.dedup_by(|a, b| a.date == b.date);
    HolidayFile {
        schema: 2,
        source: if remote.source.is_empty() {
            "ChinaCalendar".to_owned()
        } else {
            remote.source.clone()
        },
        entries,
    }
}
