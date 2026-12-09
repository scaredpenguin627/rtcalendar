//! Public API and JSON contract.
//!
//! Two faces, one implementation:
//!
//! * typed Rust API for the egui shell (`rtapp`): [`day_info`], [`month_days`],
//!   [`expand`], [`lunar_to_solar`] — plain `serde` structs, no JSON parsing;
//! * JSON strings for the JNI boundary (`NativeCalendar`), field names exactly as
//!   specified in `docs/ARCHITECTURE.md` §4. The `#[serde(rename = …)]`
//!   attributes on the structs below are the single source of truth for those
//!   names, so both faces can never drift apart.
//!
//! Nothing in this module panics on bad input: `day_info` answers `ok == false`
//! with empty fields, `month_days` answers an empty vector, `expand` an empty
//! list and `lunar_to_solar` `None`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::almanac;
use crate::lunar as lunar_cal;
use crate::repeat;
use crate::solar;

// ---------------------------------------------------------------------------
// Wire model (docs/ARCHITECTURE.md §4)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LunarInfo {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub leap: bool,
    #[serde(rename = "yearName")]
    pub year_name: String,
    pub zodiac: String,
    #[serde(rename = "monthName")]
    pub month_name: String,
    #[serde(rename = "dayName")]
    pub day_name: String,
    pub full: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Ganzhi {
    pub year: String,
    pub month: String,
    pub day: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ZhiShen {
    pub name: String,
    pub luck: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Xiu {
    pub name: String,
    pub luck: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Almanac {
    pub yi: Vec<String>,
    pub ji: Vec<String>,
    #[serde(rename = "jianChu")]
    pub jian_chu: String,
    #[serde(rename = "zhiShen")]
    pub zhi_shen: ZhiShen,
    #[serde(rename = "chongSha")]
    pub chong_sha: String,
    #[serde(rename = "naYin")]
    pub na_yin: String,
    #[serde(rename = "pengZu")]
    pub peng_zu: Vec<String>,
    #[serde(rename = "taiShen")]
    pub tai_shen: String,
    pub xiu: Xiu,
    #[serde(rename = "luckyGods")]
    pub lucky_gods: Vec<String>,
    #[serde(rename = "unluckyGods")]
    pub unlucky_gods: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DayInfo {
    pub ok: bool,
    #[serde(rename = "epochDay")]
    pub epoch_day: i64,
    pub date: String,
    pub weekday: u32,
    pub lunar: LunarInfo,
    pub ganzhi: Ganzhi,
    #[serde(rename = "solarTerm")]
    pub solar_term: Option<String>,
    pub festivals: Vec<String>,
    pub almanac: Option<Almanac>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MonthDay {
    pub day: u32,
    #[serde(rename = "epochDay")]
    pub epoch_day: i64,
    pub weekday: u32,
    #[serde(rename = "lunarDayName")]
    pub lunar_day_name: String,
    #[serde(rename = "lunarMonthName")]
    pub lunar_month_name: String,
    #[serde(rename = "solarTerm")]
    pub solar_term: Option<String>,
    pub festivals: Vec<String>,
}

/// Repeat rule shared with Kotlin (`RepeatRule`) and the egui editor.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RepeatSpec {
    #[serde(rename = "type")]
    pub kind: String,
    pub interval: i32,
    #[serde(rename = "startEpochDay")]
    pub start_epoch_day: i64,
    pub count: Option<i32>,
    #[serde(rename = "untilEpochDay")]
    pub until_epoch_day: Option<i64>,
    pub weekdays: Vec<u32>,
    #[serde(rename = "lunarMonth")]
    pub lunar_month: Option<u32>,
    #[serde(rename = "lunarDay")]
    pub lunar_day: Option<u32>,
    pub leap: bool,
}

impl DayInfo {
    /// All-empty answer used when the requested date cannot be represented.
    pub fn empty() -> Self {
        DayInfo {
            ok: false,
            epoch_day: 0,
            date: String::new(),
            weekday: 0,
            lunar: LunarInfo {
                year: 0,
                month: 0,
                day: 0,
                leap: false,
                year_name: String::new(),
                zodiac: String::new(),
                month_name: String::new(),
                day_name: String::new(),
                full: String::new(),
            },
            ganzhi: Ganzhi {
                year: String::new(),
                month: String::new(),
                day: String::new(),
            },
            solar_term: None,
            festivals: Vec::new(),
            almanac: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Festivals
// ---------------------------------------------------------------------------

/// Gregorian festivals.
const SOLAR_FESTIVALS: [(u32, u32, &str); 12] = [
    (1, 1, "元旦"),
    (2, 14, "情人节"),
    (3, 8, "妇女节"),
    (3, 12, "植树节"),
    (4, 1, "愚人节"),
    (5, 1, "劳动节"),
    (5, 4, "青年节"),
    (6, 1, "儿童节"),
    (9, 10, "教师节"),
    (10, 1, "国庆节"),
    (10, 31, "万圣节"),
    (12, 25, "圣诞节"),
];

/// Lunar festivals (month, day, name); leap months never carry them.
const LUNAR_FESTIVALS: [(u32, u32, &str); 10] = [
    (1, 1, "春节"),
    (1, 15, "元宵节"),
    (2, 2, "龙抬头"),
    (5, 5, "端午节"),
    (7, 7, "七夕"),
    (7, 15, "中元节"),
    (8, 15, "中秋节"),
    (9, 9, "重阳节"),
    (12, 8, "腊八节"),
    (12, 23, "小年"),
];

/// At most 3 entries: lunar festivals first, then Gregorian, then the solar term.
fn festivals(
    lunar: &lunar_cal::LunarDate,
    year: i32,
    month: u32,
    day: u32,
    term: Option<usize>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if !lunar.leap {
        for &(fm, fd, name) in LUNAR_FESTIVALS.iter() {
            if lunar.month == fm && lunar.day == fd {
                out.push(name.to_string());
            }
        }
        if lunar.month == 12 {
            if let Some(len) = lunar_cal::lunar_month_days(lunar.year, 12, false) {
                if lunar.day == len {
                    out.push("除夕".to_string());
                }
            }
        }
    }
    for &(fm, fd, name) in SOLAR_FESTIVALS.iter() {
        if month == fm && day == fd {
            out.push(name.to_string());
        }
    }
    // 感恩节: the 4th Thursday of November, i.e. the Thursday among 22..=28.
    if month == 11
        && (22..=28).contains(&day)
        && solar::weekday(solar::days_from_civil(year, 11, day)) == 4
    {
        out.push("感恩节".to_string());
    }
    if let Some(name) = term.and_then(lunar_cal::solar_term_name) {
        out.push(name.to_string());
    }
    out.truncate(3);
    out
}

// ---------------------------------------------------------------------------
// Typed API (used by the egui shell)
// ---------------------------------------------------------------------------

fn validate_date(year: i32, month: u32, day: u32) -> Result<(), String> {
    if !(solar::MIN_YEAR..=solar::MAX_YEAR).contains(&year) {
        return Err(format!(
            "年份超出支持范围 {}-{}: {year}",
            solar::MIN_YEAR,
            solar::MAX_YEAR
        ));
    }
    if !(1..=12).contains(&month) {
        return Err(format!("月份必须在 1..12: {month}"));
    }
    if !(1..=31).contains(&day) {
        return Err(format!("日期必须在 1..31: {day}"));
    }
    if !solar::is_valid_date(year, month, day) {
        return Err(format!("日期不存在: {year}-{month:02}-{day:02}"));
    }
    Ok(())
}

fn build_day_info(year: i32, month: u32, day: u32) -> Result<DayInfo, String> {
    validate_date(year, month, day)?;
    let epoch_day = solar::days_from_civil(year, month, day);
    let lunar = lunar_cal::lunar_from_epoch_day(epoch_day)
        .ok_or_else(|| "农历转换失败：日期超出农历表范围".to_string())?;
    let almanac = almanac::of(epoch_day).ok_or_else(|| "黄历生成失败".to_string())?;
    let term = lunar_cal::solar_term_on(year, month, day);
    let solar_term = term
        .and_then(lunar_cal::solar_term_name)
        .map(str::to_string);
    let ganzhi_year = lunar_cal::ganzhi60(lunar_cal::year_ganzhi_index_for_date(year, month, day));
    let ganzhi_month = lunar_cal::month_ganzhi_index(year, month, day)
        .map(lunar_cal::ganzhi60)
        .unwrap_or_default();
    let ganzhi_day = lunar_cal::ganzhi60(lunar_cal::day_ganzhi_index(epoch_day));

    Ok(DayInfo {
        ok: true,
        epoch_day,
        date: solar::format_date(year, month, day),
        weekday: solar::weekday(epoch_day),
        lunar: LunarInfo {
            year: lunar.year,
            month: lunar.month,
            day: lunar.day,
            leap: lunar.leap,
            year_name: lunar.year_ganzhi(),
            zodiac: lunar.zodiac().to_string(),
            month_name: lunar.month_name(),
            day_name: lunar.day_name().to_string(),
            full: lunar.full_name(),
        },
        ganzhi: Ganzhi {
            year: ganzhi_year,
            month: ganzhi_month,
            day: ganzhi_day,
        },
        solar_term,
        festivals: festivals(&lunar, year, month, day, term),
        almanac: Some(Almanac {
            yi: almanac.yi.iter().map(|s| s.to_string()).collect(),
            ji: almanac.ji.iter().map(|s| s.to_string()).collect(),
            jian_chu: almanac.jian_chu.to_string(),
            zhi_shen: ZhiShen {
                name: almanac.zhi_shen.to_string(),
                luck: almanac.zhi_shen_luck.to_string(),
            },
            chong_sha: almanac.chong_sha,
            na_yin: almanac.na_yin.to_string(),
            peng_zu: almanac.peng_zu.iter().map(|s| s.to_string()).collect(),
            tai_shen: almanac.tai_shen.to_string(),
            xiu: Xiu {
                name: almanac.xiu_name.to_string(),
                luck: almanac.xiu_luck.to_string(),
            },
            lucky_gods: almanac.lucky_gods.iter().map(|s| s.to_string()).collect(),
            unlucky_gods: almanac.unlucky_gods.iter().map(|s| s.to_string()).collect(),
        }),
    })
}

/// Full information for one Gregorian date.
///
/// Stable for a given date and panic-free: an out-of-range date or a
/// non-existent one (2026-02-30) returns [`DayInfo::empty`] with `ok == false`.
pub fn day_info(year: i32, month: u32, day: u32) -> DayInfo {
    build_day_info(year, month, day).unwrap_or_else(|_| DayInfo::empty())
}

/// The days of one Gregorian month, ready to render a month grid.
/// Invalid input yields an empty vector.
pub fn month_days(year: i32, month: u32) -> Vec<MonthDay> {
    if build_month_days(year, month).is_err() {
        return Vec::new();
    }
    build_month_days(year, month).unwrap_or_default()
}

fn build_month_days(year: i32, month: u32) -> Result<Vec<MonthDay>, String> {
    if !(solar::MIN_YEAR..=solar::MAX_YEAR).contains(&year) {
        return Err(format!(
            "年份超出支持范围 {}-{}: {year}",
            solar::MIN_YEAR,
            solar::MAX_YEAR
        ));
    }
    if !(1..=12).contains(&month) {
        return Err(format!("月份必须在 1..12: {month}"));
    }
    let mut days = Vec::with_capacity(31);
    for day in 1..=solar::days_in_month(year, month) {
        let epoch_day = solar::days_from_civil(year, month, day);
        let lunar = lunar_cal::lunar_from_epoch_day(epoch_day)
            .ok_or_else(|| "农历转换失败：日期超出农历表范围".to_string())?;
        let term = lunar_cal::solar_term_on(year, month, day);
        days.push(MonthDay {
            day,
            epoch_day,
            weekday: solar::weekday(epoch_day),
            lunar_day_name: lunar.day_name().to_string(),
            lunar_month_name: lunar.month_name(),
            solar_term: term
                .and_then(lunar_cal::solar_term_name)
                .map(str::to_string),
            festivals: festivals(&lunar, year, month, day, term),
        });
    }
    Ok(days)
}

/// Expand a recurrence rule: strictly ascending epoch days `>= from_epoch_day`,
/// at most `limit` items. Invalid rules produce an empty list, never a panic.
pub fn expand(spec: &RepeatSpec, from_epoch_day: i64, limit: usize) -> Vec<i64> {
    if limit == 0 {
        return Vec::new();
    }
    let limit = limit.min(i32::MAX as usize) as i32;
    repeat::expand_typed(spec, from_epoch_day, limit).unwrap_or_default()
}

/// Convert a Chinese lunar date to its Gregorian epoch day.
/// `None` when the date does not exist (e.g. the 30th of a 29-day month) or the
/// year is outside 1899–2100.
pub fn lunar_to_solar(lunar_year: i32, lunar_month: u32, lunar_day: u32, leap: bool) -> Option<i64> {
    lunar_cal::lunar_to_epoch_day(lunar_year, lunar_month, lunar_day, leap)
}

// ---------------------------------------------------------------------------
// JSON face (JNI / NativeCalendar)
// ---------------------------------------------------------------------------

fn error(message: impl Into<String>) -> String {
    json!({ "ok": false, "error": message.into() }).to_string()
}

/// `NativeCalendar.version()` payload.
pub fn version_json() -> String {
    json!({
        "engine": "rtcore",
        "version": env!("CARGO_PKG_VERSION"),
        "rustc": option_env!("RUSTC_VERSION").unwrap_or(""),
        "calendarData": "1900-2100",
    })
    .to_string()
}

/// `NativeCalendar.dayInfo(year, month, day)`.
pub fn day_info_json(year: i32, month: i32, day: i32) -> String {
    if month < 0 || day < 0 {
        return error("月份/日期不能为负");
    }
    match build_day_info(year, month as u32, day as u32) {
        Ok(info) => serde_json::to_string(&info).unwrap_or_else(|e| error(e.to_string())),
        Err(message) => error(message),
    }
}

/// `NativeCalendar.monthInfo(year, month)`.
pub fn month_info_json(year: i32, month: i32) -> String {
    if month < 0 {
        return error("月份不能为负");
    }
    match build_month_days(year, month as u32) {
        Ok(days) => json!({ "ok": true, "year": year, "month": month, "days": days }).to_string(),
        Err(message) => error(message),
    }
}

/// `NativeCalendar.expandOccurrences(specJson, fromEpochDay, limit)`.
pub fn expand_occurrences_json(spec_json: &str, from_epoch_day: i64, limit: i32) -> String {
    match repeat::expand_json(spec_json, from_epoch_day, limit) {
        Ok(occurrences) => json!({ "ok": true, "occurrences": occurrences }).to_string(),
        Err(message) => error(message),
    }
}

/// Serialize any typed payload (helper for callers that want the JSON face).
pub fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|e| error(e.to_string()))
}

/// Handy for tests and callers that hold a JSON value.
pub fn from_json(value: &str) -> Option<Value> {
    serde_json::from_str(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_of(info: &DayInfo) -> Value {
        serde_json::to_value(info).expect("serialisable")
    }

    #[test]
    fn day_info_contract_shape() {
        let info = day_info(2026, 12, 9);
        assert!(info.ok);
        let value = value_of(&info);
        assert_eq!(value["epochDay"], 20796);
        assert_eq!(value["date"], "2026-12-09");
        assert_eq!(value["weekday"], 3);
        assert_eq!(value["lunar"]["year"], 2026);
        assert_eq!(value["lunar"]["month"], 11);
        assert_eq!(value["lunar"]["day"], 1);
        assert_eq!(value["lunar"]["leap"], false);
        assert_eq!(value["lunar"]["yearName"], "丙午");
        assert_eq!(value["lunar"]["zodiac"], "马");
        assert_eq!(value["lunar"]["monthName"], "冬月");
        assert_eq!(value["lunar"]["dayName"], "初一");
        assert_eq!(value["lunar"]["full"], "冬月初一");
        assert_eq!(value["ganzhi"]["year"], "丙午");
        assert_eq!(value["ganzhi"]["month"], "庚子");
        assert_eq!(value["ganzhi"]["day"], "丁巳");
        assert!(value["solarTerm"].is_null());
        assert!(value["festivals"].is_array());
        let almanac = &value["almanac"];
        for key in [
            "yi",
            "ji",
            "jianChu",
            "zhiShen",
            "chongSha",
            "naYin",
            "pengZu",
            "taiShen",
            "xiu",
            "luckyGods",
            "unluckyGods",
        ] {
            assert!(!almanac[key].is_null(), "missing almanac.{key}");
        }
        assert!(almanac["yi"].as_array().unwrap().len() <= 8);
        assert!(almanac["ji"].as_array().unwrap().len() <= 8);
        assert_eq!(almanac["zhiShen"]["name"], "玄武");
        assert_eq!(almanac["zhiShen"]["luck"], "凶");
        assert_eq!(almanac["xiu"]["name"], "轸水蚓");
    }

    #[test]
    fn day_info_json_round_trip() {
        let text = day_info_json(2026, 12, 9);
        let parsed: DayInfo = serde_json::from_str(&text).expect("deserialises into DayInfo");
        assert!(parsed.ok);
        assert_eq!(parsed.epoch_day, 20796);
        let typed = day_info(2026, 12, 9);
        assert_eq!(serde_json::to_string(&typed).unwrap(), text);
    }

    #[test]
    fn month_days_contract_shape() {
        let days = month_days(2026, 12);
        assert_eq!(days.len(), 31);
        let value = serde_json::to_value(&days[0]).unwrap();
        assert_eq!(value["day"], 1);
        assert_eq!(value["epochDay"], 20788);
        assert_eq!(value["weekday"], 2);
        assert_eq!(value["lunarDayName"], "廿三");
        assert_eq!(value["lunarMonthName"], "十月");
        assert!(value["solarTerm"].is_null());
        assert_eq!(days[21].solar_term.as_deref(), Some("冬至"));
        assert!(days[21].festivals.iter().any(|f| f == "冬至"));
        assert!(month_days(2026, 13).is_empty());
    }

    #[test]
    fn month_info_json_shape() {
        let value: Value = serde_json::from_str(&month_info_json(2026, 12)).unwrap();
        assert_eq!(value["ok"], true);
        assert_eq!(value["year"], 2026);
        assert_eq!(value["month"], 12);
        assert_eq!(value["days"].as_array().unwrap().len(), 31);
        assert_eq!(value["days"][0]["epochDay"], 20788);
        assert_eq!(value["days"][0]["lunarDayName"], "廿三");
        assert!(value["days"][0]["solarTerm"].is_null());
    }

    #[test]
    fn festival_lists() {
        let spring = day_info(2026, 2, 17);
        assert_eq!(spring.festivals[0], "春节");
        assert_eq!(spring.lunar.day, 1);
        assert_eq!(spring.lunar.month, 1);

        let new_year = day_info(2026, 1, 1);
        assert_eq!(new_year.festivals[0], "元旦");

        let christmas = day_info(2026, 12, 25);
        assert!(christmas.festivals.iter().any(|f| f == "圣诞节"));

        // 除夕: 2026-02-16 is the last day of 乙巳年.
        let eve = day_info(2026, 2, 16);
        assert!(eve.festivals.iter().any(|f| f == "除夕"));

        // 感恩节: 2026-11-26 is the 4th Thursday of November.
        let thanksgiving = day_info(2026, 11, 26);
        assert!(thanksgiving.festivals.iter().any(|f| f == "感恩节"));

        // At most 3 entries on any day.
        let mut epoch = solar::days_from_civil(1900, 1, 1);
        while epoch <= solar::days_from_civil(2100, 12, 31) {
            let (y, m, d) = solar::civil_from_days(epoch);
            assert!(day_info(y, m, d).festivals.len() <= 3);
            epoch += 1;
        }
    }

    #[test]
    fn invalid_inputs_are_errors_and_empty_values() {
        let empty = day_info(2026, 2, 30);
        assert!(!empty.ok);
        assert_eq!(empty.epoch_day, 0);
        assert_eq!(empty.weekday, 0);
        assert!(empty.date.is_empty());
        assert!(empty.almanac.is_none());
        assert!(empty.festivals.is_empty());
        for (y, m, d) in [
            (1899, 12, 31),
            (2101, 1, 1),
            (2026, 13, 1),
            (2026, 0, 1),
            (2026, 2, 30),
            (2026, 4, 31),
            (2026, 1, 0),
        ] {
            let info = day_info(y, m, d);
            assert!(!info.ok, "{y}-{m}-{d}");
            let value: Value = serde_json::from_str(&day_info_json(y, m as i32, d as i32)).unwrap();
            assert_eq!(value["ok"], false, "{y}-{m}-{d}");
            assert!(value["error"].is_string());
        }
        for (y, m) in [(1899, 12), (2101, 1), (2026, 13), (2026, 0)] {
            let value: Value = serde_json::from_str(&month_info_json(y, m)).unwrap();
            assert_eq!(value["ok"], false);
            assert!(month_days(y, m as u32).is_empty());
        }
        let value: Value = serde_json::from_str(&expand_occurrences_json("{}", 0, 10)).unwrap();
        assert_eq!(value["ok"], false);
    }

    #[test]
    fn leap_month_month_name() {
        // 2023-03-22 = 闰二月初一
        let value = day_info(2023, 3, 22);
        assert_eq!(value.lunar.month, 2);
        assert!(value.lunar.leap);
        assert_eq!(value.lunar.month_name, "闰二月");
        assert_eq!(value.lunar.full, "闰二月初一");
        // 2025-07-25 = 闰六月初一
        let value = day_info(2025, 7, 25);
        assert_eq!(value.lunar.month, 6);
        assert!(value.lunar.leap);
        assert_eq!(value.lunar.month_name, "闰六月");
    }

    #[test]
    fn boundary_days_do_not_panic() {
        let first = day_info(1900, 1, 31);
        assert!(first.ok);
        assert_eq!(first.lunar.year, 1900);
        assert_eq!(first.lunar.month, 1);
        assert_eq!(first.lunar.day, 1);
        let last = day_info(2100, 12, 31);
        assert!(last.ok);
        assert_eq!(month_days(1900, 1).len(), 31);
        assert_eq!(month_days(2100, 12).len(), 31);
    }

    #[test]
    fn lunar_to_solar_round_trip() {
        let epoch = lunar_to_solar(2026, 11, 1, false).unwrap();
        assert_eq!(epoch, solar::days_from_civil(2026, 12, 9));
        assert_eq!(lunar_to_solar(2023, 2, 1, true), Some(solar::days_from_civil(2023, 3, 22)));
        assert_eq!(lunar_to_solar(2023, 2, 30, true), None); // 29-day leap month
        assert_eq!(lunar_to_solar(2026, 13, 1, false), None);
    }

    #[test]
    fn typed_expand_api() {
        let spec = RepeatSpec {
            kind: "DAILY".to_string(),
            interval: 2,
            start_epoch_day: 20796,
            count: Some(4),
            until_epoch_day: None,
            weekdays: Vec::new(),
            lunar_month: None,
            lunar_day: None,
            leap: false,
        };
        assert_eq!(
            expand(&spec, 20796, 10),
            vec![20796, 20798, 20800, 20802]
        );
        assert!(expand(&spec, 20796, 0).is_empty());
        // A zero interval must not loop forever.
        let broken = RepeatSpec {
            interval: 0,
            ..spec
        };
        assert_eq!(expand(&broken, 20796, 3).len(), 3);
        // Unknown type → empty, no panic.
        let unknown = RepeatSpec {
            kind: "FORTNIGHTLY".to_string(),
            ..broken
        };
        assert!(expand(&unknown, 20796, 3).is_empty());
    }

    #[test]
    fn typed_structs_round_trip_through_json() {
        let info = day_info(2024, 2, 10);
        let text = serde_json::to_string(&info).unwrap();
        let back: DayInfo = serde_json::from_str(&text).unwrap();
        assert_eq!(back.date, info.date);
        assert_eq!(back.lunar.full, info.lunar.full);
        let spec = RepeatSpec {
            kind: "WEEKLY".to_string(),
            interval: 1,
            start_epoch_day: 20796,
            count: None,
            until_epoch_day: None,
            weekdays: vec![1, 3, 5],
            lunar_month: None,
            lunar_day: None,
            leap: false,
        };
        let text = serde_json::to_string(&spec).unwrap();
        let back: RepeatSpec = serde_json::from_str(&text).unwrap();
        assert_eq!(back.weekdays, vec![1, 3, 5]);
        assert_eq!(back.kind, "WEEKLY");
    }
}
