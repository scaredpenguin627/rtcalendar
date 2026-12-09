//! Recurrence-rule expansion (`expandOccurrences`).
//!
//! The rule lives in Kotlin/the UI as `RepeatRule` and is mirrored by
//! [`crate::api::RepeatSpec`]. Semantics implemented here:
//!
//! * `NONE` — the start day, once.
//! * `DAILY` — every `interval` days.
//! * `WEEKLY` — every `interval` weeks, on `weekdays` (empty = the start day's
//!   weekday). A week starts on Monday, matching `weekday` 1..7 in the contract.
//! * `MONTHLY` — every `interval` months, on the start day's day-of-month,
//!   clamped to the month's last day (31 → 30/29/28).
//! * `YEARLY` — every `interval` years on the start month/day, clamped
//!   (Feb 29 → Feb 28 in common years).
//! * `LUNAR_YEARLY` — every `interval` lunar years on `lunarMonth`/`lunarDay`.
//!   A 30th day in a 29-day lunar month becomes that month's last day. When
//!   `leap` is requested, years without that leap month are skipped (there is no
//!   sensible fallback: 闰六月 and 六月 are different months).
//!
//! `count` and `untilEpochDay` are mutually exclusive; neither means "forever".
//! `count` counts occurrences of the series (which starts at `startEpochDay`),
//! not of this particular page of results, so a `fromEpochDay` far in the future
//! still returns the tail of the same series.
//!
//! The expansion is always bounded: a candidate cap of [`MAX_ITERATIONS`] and a
//! civil-year ceiling of 9999 make an infinite loop impossible, and `limit <= 0`
//! returns no occurrences at all.

use serde::Deserialize;

use crate::api::RepeatSpec;
use crate::lunar;
use crate::solar;

/// Hard cap on generated candidates; a 500 000-day daily series is > 1300 years.
pub const MAX_ITERATIONS: usize = 500_000;
/// Civil years above this are refused (keeps epoch days in a sane range).
pub const MAX_CIVIL_YEAR: i32 = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatType {
    None,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    LunarYearly,
}

impl RepeatType {
    fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "NONE" => Some(Self::None),
            "DAILY" => Some(Self::Daily),
            "WEEKLY" => Some(Self::Weekly),
            "MONTHLY" => Some(Self::Monthly),
            "YEARLY" => Some(Self::Yearly),
            "LUNAR_YEARLY" => Some(Self::LunarYearly),
            _ => None,
        }
    }
}

/// Wire format of the JSON spec; every numeric field is optional so a partial
/// rule (`{"type":"DAILY","startEpochDay":0}`) is accepted, while the typed
/// [`RepeatSpec`] requires the full record.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSpec {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    interval: Option<i32>,
    #[serde(default)]
    start_epoch_day: Option<i64>,
    #[serde(default)]
    count: Option<i32>,
    #[serde(default)]
    until_epoch_day: Option<i64>,
    #[serde(default)]
    weekdays: Vec<i32>,
    #[serde(default)]
    lunar_month: Option<i32>,
    #[serde(default)]
    lunar_day: Option<i32>,
    #[serde(default)]
    leap: bool,
}

/// Parse a JSON spec and expand it. Errors are user-presentable Chinese messages.
pub fn expand_json(spec_json: &str, from_epoch_day: i64, limit: i32) -> Result<Vec<i64>, String> {
    if limit <= 0 {
        return Ok(Vec::new());
    }
    let raw: RawSpec =
        serde_json::from_str(spec_json).map_err(|e| format!("重复规则 JSON 解析失败: {e}"))?;
    if RepeatType::parse(&raw.kind).is_none() {
        return Err(format!("未知的重复类型: {}", raw.kind));
    }
    let interval = raw.interval.unwrap_or(1);
    if interval < 1 {
        return Err("interval 必须 >= 1".to_string());
    }
    let start = raw
        .start_epoch_day
        .ok_or_else(|| "缺少 startEpochDay".to_string())?;
    if raw.count.is_some() && raw.until_epoch_day.is_some() {
        return Err("count 与 untilEpochDay 只能二选一".to_string());
    }
    let mut weekdays = Vec::with_capacity(raw.weekdays.len());
    for &wd in &raw.weekdays {
        if !(1..=7).contains(&wd) {
            return Err("weekdays 必须是 1..7（1 = 周一）".to_string());
        }
        weekdays.push(wd as u32);
    }
    if let Some(m) = raw.lunar_month {
        if !(1..=12).contains(&m) {
            return Err("lunarMonth 必须是 1..12".to_string());
        }
    }
    if let Some(d) = raw.lunar_day {
        if !(1..=30).contains(&d) {
            return Err("lunarDay 必须是 1..30".to_string());
        }
    }
    let spec = RepeatSpec {
        kind: raw.kind.trim().to_string(),
        interval,
        start_epoch_day: start,
        count: raw.count,
        until_epoch_day: raw.until_epoch_day,
        weekdays,
        lunar_month: raw.lunar_month.map(|m| m as u32),
        lunar_day: raw.lunar_day.map(|d| d as u32),
        leap: raw.leap,
    };
    expand_typed(&spec, from_epoch_day, limit)
}

struct Sink {
    start: i64,
    from: i64,
    until: Option<i64>,
    count: Option<i32>,
    limit: usize,
    total: i32,
    iterations: usize,
    out: Vec<i64>,
}

impl Sink {
    /// Offer one candidate. Returns `Ok(true)` when the caller may stop.
    fn offer(&mut self, epoch: i64) -> Result<bool, String> {
        self.iterations += 1;
        if self.iterations > MAX_ITERATIONS {
            return Err("重复规则展开次数超过上限，请缩小时间范围".to_string());
        }
        if epoch < self.start {
            return Ok(false);
        }
        if let Some(until) = self.until {
            if epoch > until {
                return Ok(true);
            }
        }
        self.total += 1;
        if let Some(count) = self.count {
            if self.total > count {
                return Ok(true);
            }
        }
        if epoch >= self.from {
            self.out.push(epoch);
        }
        Ok(self.out.len() >= self.limit)
    }
}

/// Expand an already-built [`RepeatSpec`] (the typed path used by the egui UI).
///
/// Never panics. A rule that cannot produce anything (unknown type, impossible
/// leap-month series, …) yields an empty vector; `interval < 1` is treated as
/// `1` so a half-initialised editor state cannot hang the UI.
pub fn expand_typed(spec: &RepeatSpec, from_epoch_day: i64, limit: i32) -> Result<Vec<i64>, String> {
    if limit <= 0 {
        return Ok(Vec::new());
    }
    let kind = match RepeatType::parse(&spec.kind) {
        Some(kind) => kind,
        None => return Ok(Vec::new()),
    };
    let interval = if spec.interval < 1 { 1 } else { spec.interval };
    let start = spec.start_epoch_day;
    if spec.count.is_some() && spec.until_epoch_day.is_some() {
        return Ok(Vec::new());
    }
    let (start_year, _, _) = solar::civil_from_days(start);
    if start_year < -MAX_CIVIL_YEAR || start_year > MAX_CIVIL_YEAR {
        return Err("startEpochDay 超出支持范围".to_string());
    }
    let count = spec.count;
    if matches!(count, Some(c) if c <= 0) {
        return Ok(Vec::new());
    }
    let until = spec.until_epoch_day;
    if let Some(u) = until {
        if u < start {
            return Ok(Vec::new());
        }
    }

    let mut sink = Sink {
        start,
        from: from_epoch_day,
        until,
        count,
        limit: limit as usize,
        total: 0,
        iterations: 0,
        out: Vec::new(),
    };

    match kind {
        RepeatType::None => {
            sink.offer(start)?;
        }
        RepeatType::Daily => {
            let step = interval as i64;
            let mut epoch = start;
            loop {
                if sink.offer(epoch)? {
                    break;
                }
                epoch += step;
                if solar::civil_from_days(epoch).0 > MAX_CIVIL_YEAR {
                    break;
                }
            }
        }
        RepeatType::Weekly => {
            let mut weekdays: Vec<usize> = Vec::new();
            if spec.weekdays.is_empty() {
                weekdays.push(solar::weekday(start) as usize);
            } else {
                for &wd in &spec.weekdays {
                    if !(1..=7).contains(&wd) {
                        return Err("weekdays 必须是 1..7（1 = 周一）".to_string());
                    }
                    if !weekdays.contains(&(wd as usize)) {
                        weekdays.push(wd as usize);
                    }
                }
                weekdays.sort_unstable();
            }
            let start_wd = solar::weekday(start) as i64;
            let first_monday = start - (start_wd - 1);
            let mut week = 0i64;
            'outer: loop {
                let base = match first_monday.checked_add(week * interval as i64 * 7) {
                    Some(v) => v,
                    None => break,
                };
                if solar::civil_from_days(base).0 > MAX_CIVIL_YEAR {
                    break;
                }
                for &wd in &weekdays {
                    let epoch = base + wd as i64 - 1;
                    if sink.offer(epoch)? {
                        break 'outer;
                    }
                }
                week += 1;
            }
        }
        RepeatType::Monthly => {
            let (year, month, day) = solar::civil_from_days(start);
            let start_month = year as i64 * 12 + (month as i64 - 1);
            let mut k = 0i64;
            loop {
                let total = match start_month.checked_add(k * interval as i64) {
                    Some(v) => v,
                    None => break,
                };
                let y = total.div_euclid(12);
                let m = total.rem_euclid(12) + 1;
                if !(-MAX_CIVIL_YEAR as i64..=MAX_CIVIL_YEAR as i64).contains(&y) {
                    break;
                }
                let y = y as i32;
                let m = m as u32;
                let d = day.min(solar::days_in_month(y, m));
                let epoch = solar::days_from_civil(y, m, d);
                if sink.offer(epoch)? {
                    break;
                }
                k += 1;
            }
        }
        RepeatType::Yearly => {
            let (year, month, day) = solar::civil_from_days(start);
            let mut y = year as i64;
            loop {
                if y > MAX_CIVIL_YEAR as i64 {
                    break;
                }
                let y32 = y as i32;
                let d = day.min(solar::days_in_month(y32, month));
                let epoch = solar::days_from_civil(y32, month, d);
                if sink.offer(epoch)? {
                    break;
                }
                y += interval as i64;
            }
        }
        RepeatType::LunarYearly => {
            let anchor = match lunar::lunar_from_epoch_day(start) {
                Some(anchor) => anchor,
                None => return Err("LUNAR_YEARLY 的起点必须在农历表范围内（1899–2100 年）".to_string()),
            };
            let (month, day, leap) = match (spec.lunar_month, spec.lunar_day) {
                (Some(m), Some(d)) => (m, d, spec.leap),
                (Some(m), None) => (m, anchor.day, spec.leap),
                (None, Some(d)) => (anchor.month, d, spec.leap),
                (None, None) => (anchor.month, anchor.day, anchor.leap),
            };
            if !(1..=12).contains(&month) {
                return Err("lunarMonth 必须是 1..12".to_string());
            }
            if !(1..=30).contains(&day) {
                return Err("lunarDay 必须是 1..30".to_string());
            }
            let mut lunar_year = anchor.year as i64;
            loop {
                if lunar_year > 2100 {
                    break;
                }
                let lunar_year32 = lunar_year as i32;
                if let Some(month_len) = lunar::lunar_month_days(lunar_year32, month, leap) {
                    let d = day.min(month_len);
                    if let Some(epoch) = lunar::lunar_to_epoch_day(lunar_year32, month, d, leap) {
                        if sink.offer(epoch)? {
                            break;
                        }
                    }
                }
                lunar_year += interval as i64;
            }
        }
    }

    Ok(sink.out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> i64 {
        solar::days_from_civil(y, m, d)
    }

    fn spec(kind: &str, interval: i32, start: i64) -> RepeatSpec {
        RepeatSpec {
            kind: kind.to_string(),
            interval,
            start_epoch_day: start,
            ..RepeatSpec::default()
        }
    }

    #[test]
    fn none_and_limit_zero() {
        let start = day(2026, 12, 9);
        let s = spec("NONE", 1, start);
        assert_eq!(expand_typed(&s, start, 10).unwrap(), vec![start]);
        assert!(expand_typed(&s, start, 0).unwrap().is_empty());
        assert!(expand_typed(&s, start, -3).unwrap().is_empty());
        // NONE before fromEpochDay yields nothing.
        assert!(expand_typed(&s, start + 1, 10).unwrap().is_empty());
    }

    #[test]
    fn daily_and_every_other_day() {
        let start = day(2026, 12, 9);
        let s = spec("DAILY", 1, start);
        assert_eq!(
            expand_typed(&s, start, 3).unwrap(),
            vec![start, start + 1, start + 2]
        );
        let s = spec("DAILY", 2, start);
        assert_eq!(
            expand_typed(&s, start, 4).unwrap(),
            vec![start, start + 2, start + 4, start + 6]
        );
    }

    #[test]
    fn weekly_multi_select() {
        let start = day(2026, 12, 9); // Wednesday
        let mut s = spec("WEEKLY", 1, start);
        s.weekdays = vec![1, 3, 5];
        let got = expand_typed(&s, start, 5).unwrap();
        // 2026-12-09 Wed, 12-11 Fri, 12-14 Mon, 12-16 Wed, 12-18 Fri
        assert_eq!(
            got,
            vec![
                start,
                day(2026, 12, 11),
                day(2026, 12, 14),
                day(2026, 12, 16),
                day(2026, 12, 18)
            ]
        );
    }

    #[test]
    fn weekly_empty_weekdays_uses_start_weekday() {
        let start = day(2026, 12, 9);
        let s = spec("WEEKLY", 1, start);
        let got = expand_typed(&s, start, 3).unwrap();
        assert_eq!(got, vec![start, start + 7, start + 14]);
    }

    #[test]
    fn monthly_31st_clamps_to_month_end() {
        let start = day(2026, 1, 31);
        let s = spec("MONTHLY", 1, start);
        let got = expand_typed(&s, start, 4).unwrap();
        assert_eq!(
            got,
            vec![
                day(2026, 1, 31),
                day(2026, 2, 28),
                day(2026, 3, 31),
                day(2026, 4, 30)
            ]
        );
    }

    #[test]
    fn yearly_feb_29_clamps() {
        let start = day(2024, 2, 29);
        let s = spec("YEARLY", 1, start);
        let got = expand_typed(&s, start, 4).unwrap();
        assert_eq!(
            got,
            vec![
                day(2024, 2, 29),
                day(2025, 2, 28),
                day(2026, 2, 28),
                day(2027, 2, 28)
            ]
        );
    }

    #[test]
    fn lunar_yearly_replays_lunar_date() {
        // Start 2024-02-10 (正月初一); replay each lunar new year.
        let start = day(2024, 2, 10);
        let mut s = spec("LUNAR_YEARLY", 1, start);
        s.lunar_month = Some(1);
        s.lunar_day = Some(1);
        let got = expand_typed(&s, start, 4).unwrap();
        assert_eq!(
            got,
            vec![
                day(2024, 2, 10),
                day(2025, 1, 29),
                day(2026, 2, 17),
                day(2027, 2, 6)
            ]
        );
    }

    #[test]
    fn lunar_yearly_derives_from_start_when_fields_are_missing() {
        // 2024-02-10 is 正月初一, so an empty lunarMonth/lunarDay must reproduce it.
        let start = day(2024, 2, 10);
        let s = spec("LUNAR_YEARLY", 1, start);
        let got = expand_typed(&s, start, 2).unwrap();
        assert_eq!(got, vec![day(2024, 2, 10), day(2025, 1, 29)]);
    }

    #[test]
    fn lunar_yearly_day_30_falls_back_to_month_end() {
        // 2025 腊月 has 29 days → day 30 falls back to the last day.
        let mut s = spec("LUNAR_YEARLY", 1, day(2025, 1, 1));
        s.lunar_month = Some(12);
        s.lunar_day = Some(30);
        let got = expand_typed(&s, day(2025, 1, 1), 2).unwrap();
        let first = lunar::lunar_from_epoch_day(got[0]).unwrap();
        assert_eq!((first.month, first.day), (12, 29));
    }

    #[test]
    fn lunar_yearly_skips_years_without_the_leap_month() {
        // 闰二月 exists in 2023 and next in 2042.
        let mut s = spec("LUNAR_YEARLY", 1, day(2023, 1, 1));
        s.lunar_month = Some(2);
        s.lunar_day = Some(1);
        s.leap = true;
        let got = expand_typed(&s, day(2023, 1, 1), 3).unwrap();
        let dates: Vec<_> = got
            .iter()
            .map(|&e| lunar::lunar_from_epoch_day(e).unwrap())
            .collect();
        assert_eq!(dates[0].year, 2023);
        assert!(dates[0].leap);
        assert_eq!(dates[1].year, 2042);
        assert_eq!(dates[1].month, 2);
        assert!(dates[1].leap);
    }

    #[test]
    fn until_and_count() {
        let start = day(2026, 12, 9);
        let mut s = spec("DAILY", 1, start);
        s.until_epoch_day = Some(start + 2);
        assert_eq!(
            expand_typed(&s, start, 10).unwrap(),
            vec![start, start + 1, start + 2]
        );
        let s = RepeatSpec {
            count: Some(3),
            ..spec("DAILY", 1, start)
        };
        assert_eq!(expand_typed(&s, start + 1, 10).unwrap(), vec![start + 1, start + 2]);
        // until before start → empty, no hang.
        let s = RepeatSpec {
            until_epoch_day: Some(start - 1),
            ..spec("DAILY", 1, start)
        };
        assert!(expand_typed(&s, start, 10).unwrap().is_empty());
        // count 0 → empty.
        let s = RepeatSpec {
            count: Some(0),
            ..spec("DAILY", 1, start)
        };
        assert!(expand_typed(&s, start, 10).unwrap().is_empty());
    }

    #[test]
    fn json_spec_validation() {
        let start = day(2026, 12, 9);
        for bad in [
            r#"{"type":"YEARLY","interval":0,"startEpochDay":20796}"#,
            r#"{"type":"FORTNIGHTLY","startEpochDay":20796}"#,
            r#"{"type":"DAILY"}"#,
            r#"{"type":"DAILY","startEpochDay":20796,"count":1,"untilEpochDay":20796}"#,
            r#"{"type":"WEEKLY","startEpochDay":20796,"weekdays":[0,8]}"#,
            r#"{"type":"LUNAR_YEARLY","startEpochDay":20796,"lunarMonth":13,"lunarDay":1}"#,
            "not json",
        ] {
            assert!(expand_json(bad, start, 10).is_err(), "{bad}");
        }
        // Partial spec is accepted.
        let got = expand_json(r#"{"type":"DAILY","startEpochDay":20796}"#, start, 2).unwrap();
        assert_eq!(got, vec![start, start + 1]);
        // limit <= 0 → empty, even for invalid JSON.
        assert!(expand_json("not json", start, 0).unwrap().is_empty());
    }

    #[test]
    fn does_not_hang_on_pathological_specs() {
        let start = day(1900, 1, 31);
        // Daily with a limit but from very far away → bounded by the candidate cap.
        let s = spec("DAILY", 1, start);
        assert!(expand_typed(&s, day(2100, 12, 31), 1).is_ok());
        // Interval larger than the calendar range.
        let s = spec("YEARLY", 100000, start);
        assert_eq!(expand_typed(&s, start, 5).unwrap(), vec![start]);
        let s = spec("MONTHLY", 100000, start);
        assert_eq!(expand_typed(&s, start, 5).unwrap(), vec![start]);
        // Zero interval is clamped instead of looping forever.
        let s = spec("DAILY", 0, start);
        assert_eq!(expand_typed(&s, start, 3).unwrap().len(), 3);
        // Unknown type is empty, not a panic.
        assert!(expand_typed(&spec("FORTNIGHTLY", 1, start), start, 3)
            .unwrap()
            .is_empty());
    }
}
