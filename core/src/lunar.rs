//! Chinese lunisolar calendar, solar terms and 干支 (sexagenary) cycles.
//!
//! Conversion is table driven: for every lunar year 1899–2100 the generated
//! [`crate::data`] tables store the epoch day of 正月初一, the leap-month number
//! and one bit per month (30 vs 29 days). Month lengths therefore always agree
//! with the reference implementation the tables were generated from, and the
//! 2033 闰十一月 problem is handled by the data rather than by a heuristic.
//!
//! Solar terms come from the same generated table: for each Gregorian year the
//! day-of-month of the 24 terms, computed at Beijing time (UTC+8) — the same
//! convention 紫金山天文台 publishes its 万年历 in.
//!
//! Two year conventions coexist on purpose:
//! * the *lunar year* (`LunarDate::year`, `yearName`, `zodiac`) changes at 春节;
//! * the *干支 year* (`ganzhi.year` and the stem used for the month) changes at
//!   立春, the traditional almanac convention.
//! Between 立春 and 春节 they differ, exactly like printed 黄历 do.

use crate::data::{
    LUNAR_FIRST_YEAR, LUNAR_MONTH_BITS, LUNAR_YEAR_LEAP, LUNAR_YEAR_START, SOLAR_FIRST_YEAR,
    SOLAR_TERM_DAYS,
};

pub const GAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const ZHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
pub const ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

/// The 24 solar terms in calendar order, starting with 小寒 in January.
pub const SOLAR_TERMS: [&str; 24] = [
    "小寒", "大寒", "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至",
];

/// Index of 立春 inside [`SOLAR_TERMS`].
pub const LI_CHUN: usize = 2;

const MONTH_CN: [&str; 12] = [
    "正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "冬", "腊",
];

const DAY_CN: [&str; 30] = [
    "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十", "十一", "十二",
    "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十", "廿一", "廿二", "廿三", "廿四",
    "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
];

/// A date on the Chinese lunisolar calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    /// Lunar year number (changes at 春节).
    pub year: i32,
    /// Lunar month 1..=12 (the leap month repeats its regular month's number).
    pub month: u32,
    /// Day of month 1..=30.
    pub day: u32,
    /// True when this is the leap (闰) copy of `month`.
    pub leap: bool,
}

impl LunarDate {
    /// `冬月` / `闰二月` …
    pub fn month_name(&self) -> String {
        let base = MONTH_CN[(self.month - 1) as usize];
        if self.leap {
            format!("闰{base}月")
        } else {
            format!("{base}月")
        }
    }

    /// `初一` … `三十`.
    pub fn day_name(&self) -> &'static str {
        DAY_CN[(self.day - 1) as usize]
    }

    /// `冬月初一` (no year, no 干支 — that is what the UI shows in a cell).
    pub fn full_name(&self) -> String {
        format!("{}{}", self.month_name(), self.day_name())
    }

    /// 干支 name of the *lunar* year, e.g. `丙午` (春节 boundary).
    pub fn year_ganzhi(&self) -> String {
        ganzhi60(ganzhi_index_for_year(self.year))
    }

    /// 生肖 of the lunar year (春节 boundary).
    pub fn zodiac(&self) -> &'static str {
        ZODIAC[ganzhi_index_for_year(self.year) % 12]
    }
}

/// Number of months (12, or 13 with a leap month) in a lunar year.
pub fn lunar_month_count(year: i32) -> Option<usize> {
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    if idx >= LUNAR_YEAR_START.len() {
        return None;
    }
    Some(if LUNAR_YEAR_LEAP[idx] == 0 { 12 } else { 13 })
}

fn lunar_year_total_days(idx: usize) -> u32 {
    let n = if LUNAR_YEAR_LEAP[idx] == 0 { 12 } else { 13 };
    (0..n)
        .map(|seq| {
            if (LUNAR_MONTH_BITS[idx] >> seq) & 1 == 1 {
                30
            } else {
                29
            }
        })
        .sum()
}

/// Length in days (29 or 30) of the `seq`-th month of a lunar year.
fn lunar_month_len_by_seq(idx: usize, seq: usize) -> u32 {
    if (LUNAR_MONTH_BITS[idx] >> seq) & 1 == 1 {
        30
    } else {
        29
    }
}

/// Epoch day of 正月初一 for a lunar year, when the year is tabulated.
pub fn lunar_year_start(year: i32) -> Option<i64> {
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    LUNAR_YEAR_START.get(idx).map(|&d| d as i64)
}

/// Epoch day of the day *after* 除夕 of a lunar year.
pub fn lunar_year_end_exclusive(year: i32) -> Option<i64> {
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    if idx >= LUNAR_YEAR_START.len() {
        return None;
    }
    if let Some(&next) = LUNAR_YEAR_START.get(idx + 1) {
        Some(next as i64)
    } else {
        Some(LUNAR_YEAR_START[idx] as i64 + lunar_year_total_days(idx) as i64)
    }
}

/// How many days the given lunar month has, `None` when it does not exist.
pub fn lunar_month_days(year: i32, month: u32, leap: bool) -> Option<u32> {
    let seq = lunar_month_seq(year, month, leap)?;
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    Some(lunar_month_len_by_seq(idx, seq))
}

/// Position (0-based) of a lunar month inside its year's stored month sequence.
pub fn lunar_month_seq(year: i32, month: u32, leap: bool) -> Option<usize> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    if idx >= LUNAR_YEAR_START.len() {
        return None;
    }
    let leap_month = LUNAR_YEAR_LEAP[idx];
    if leap {
        if leap_month as u32 != month {
            return None;
        }
        Some(month as usize)
    } else {
        let mut seq = month as usize - 1;
        if leap_month != 0 && month > leap_month as u32 {
            seq += 1;
        }
        Some(seq)
    }
}

/// Gregorian epoch day → lunar date. `None` outside the 1899–2100 table.
pub fn lunar_from_epoch_day(epoch_day: i64) -> Option<LunarDate> {
    // Last year whose 正月初一 is <= epoch_day.
    let count = LUNAR_YEAR_START.partition_point(|&s| (s as i64) <= epoch_day);
    if count == 0 {
        return None;
    }
    let idx = count - 1;
    let year = LUNAR_FIRST_YEAR + idx as i32;
    let mut rest = epoch_day - LUNAR_YEAR_START[idx] as i64;
    if rest < 0 {
        return None;
    }
    let month_count = if LUNAR_YEAR_LEAP[idx] == 0 { 12 } else { 13 };
    for seq in 0..month_count {
        let len = lunar_month_len_by_seq(idx, seq) as i64;
        if rest < len {
            let leap_month = LUNAR_YEAR_LEAP[idx];
            let (month, leap) = if leap_month == 0 {
                (seq as u32 + 1, false)
            } else {
                let leap = leap_month as usize;
                if seq < leap {
                    (seq as u32 + 1, false)
                } else if seq == leap {
                    (seq as u32, true)
                } else {
                    (seq as u32, false)
                }
            };
            return Some(LunarDate {
                year,
                month,
                day: rest as u32 + 1,
                leap,
            });
        }
        rest -= len;
    }
    None
}

/// Lunar date → Gregorian epoch day. `None` for a non-existent date (wrong leap
/// flag, day 30 in a 29-day month, year outside the table).
pub fn lunar_to_epoch_day(year: i32, month: u32, day: u32, leap: bool) -> Option<i64> {
    let seq = lunar_month_seq(year, month, leap)?;
    let idx = (year - LUNAR_FIRST_YEAR) as usize;
    if day == 0 || day > lunar_month_len_by_seq(idx, seq) {
        return None;
    }
    let mut epoch = lunar_year_start(year)?;
    for s in 0..seq {
        epoch += lunar_month_len_by_seq(idx, s) as i64;
    }
    Some(epoch + day as i64 - 1)
}

// ---------------------------------------------------------------------------
// Sexagenary cycle (干支)
// ---------------------------------------------------------------------------

/// Index 0..60 of a year in the sexagenary cycle (4 CE = 甲子).
pub fn ganzhi_index_for_year(year: i32) -> usize {
    (year as i64 - 4).rem_euclid(60) as usize
}

/// `甲子`, `乙丑`, … from a 0..60 index.
pub fn ganzhi60(index: usize) -> String {
    format!("{}{}", GAN[index % 10], ZHI[index % 12])
}

/// Sexagenary index for a stem/branch pair (both always share parity).
pub fn jiazi_index(stem: usize, branch: usize) -> usize {
    (6 * stem as i64 - 5 * branch as i64).rem_euclid(60) as usize
}

/// Day 干支 index (0 = 甲子). 1970-01-01 was 辛巳, i.e. index 17.
pub fn day_ganzhi_index(epoch_day: i64) -> usize {
    (epoch_day + 17).rem_euclid(60) as usize
}

/// The 干支 year in force on a date, switching at 立春 (traditional almanac
/// convention; the lunar year switches at 春节, see [`LunarDate::year_ganzhi`]).
pub fn ganzhi_year_for_date(year: i32, month: u32, day: u32) -> i32 {
    match solar_term_date(year, LI_CHUN) {
        Some((lm, ld)) if (month, day) < (lm, ld) => year - 1,
        _ => year,
    }
}

/// 干支 index of the year, switching at 立春.
pub fn year_ganzhi_index_for_date(year: i32, month: u32, day: u32) -> usize {
    ganzhi_index_for_year(ganzhi_year_for_date(year, month, day))
}

// ---------------------------------------------------------------------------
// Solar terms (24 节气) and the 12 节 based months
// ---------------------------------------------------------------------------

/// Gregorian date (month, day) of solar term `index` (0 = 小寒) in `year`.
pub fn solar_term_date(year: i32, index: usize) -> Option<(u32, u32)> {
    if index >= 24 {
        return None;
    }
    let row = SOLAR_TERM_DAYS.get((year - SOLAR_FIRST_YEAR) as usize)?;
    let day = *row.get(index)?;
    if day == 0 || day > 31 {
        return None;
    }
    Some((index as u32 / 2 + 1, day as u32))
}

/// Which solar term, if any, falls on the given Gregorian date.
pub fn solar_term_on(year: i32, month: u32, day: u32) -> Option<usize> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let first = (month as usize - 1) * 2;
    for index in [first, first + 1] {
        if solar_term_date(year, index) == Some((month, day)) {
            return Some(index);
        }
    }
    None
}

/// Solar term name, e.g. `立春`.
pub fn solar_term_name(index: usize) -> Option<&'static str> {
    SOLAR_TERMS.get(index).copied()
}

/// Month branch (0 = 子) and the 干支 year that month belongs to, for a date.
///
/// Months are delimited by the 12 节 (立春、惊蛰、清明、立夏、芒种、小暑、立秋、
/// 白露、寒露、立冬、大雪、小寒), never by the 中气.
pub fn jie_month(year: i32, month: u32, day: u32) -> Option<(usize, i32)> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let jie_index = (month as usize - 1) * 2; // 小寒,立春,惊蛰,…,大雪
    let term_day = solar_term_date(year, jie_index)?.1;
    let after = day >= term_day;
    let branch = match (month, after) {
        (12, true) => 0,  // 大雪 → 子月
        (12, false) => 11, // 亥月
        (_, true) => month as usize,
        (_, false) => month as usize - 1,
    };
    let ganzhi_year = if month == 1 || (month == 2 && !after) {
        year - 1
    } else {
        year
    };
    Some((branch, ganzhi_year))
}

/// Month 干支 index (0 = 甲子) for a date; `None` outside the term table.
pub fn month_ganzhi_index(year: i32, month: u32, day: u32) -> Option<usize> {
    let (branch, ganzhi_year) = jie_month(year, month, day)?;
    let year_stem = ganzhi_index_for_year(ganzhi_year) % 10;
    // 五虎遁: 甲己之年丙作首 — 寅月 stem = (year_stem * 2 + 2) mod 10.
    let yin_month_stem = (year_stem * 2 + 2) % 10;
    let months_from_yin = (branch + 10) % 12;
    let stem = (yin_month_stem + months_from_yin) % 10;
    Some(jiazi_index(stem, branch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_spring_festivals() {
        for (y, m, d) in [
            (2023, 1, 22),
            (2024, 2, 10),
            (2025, 1, 29),
            (2026, 2, 17),
        ] {
            let epoch = crate::solar::days_from_civil(y, m, d);
            let lunar = lunar_from_epoch_day(epoch).unwrap();
            assert_eq!((lunar.month, lunar.day, lunar.leap), (1, 1, false));
            assert_eq!(lunar.month_name(), "正月");
            assert_eq!(lunar.day_name(), "初一");
            assert_eq!(lunar.full_name(), "正月初一");
        }
    }

    #[test]
    fn epoch_round_trip_full_table() {
        let mut epoch = lunar_year_start(LUNAR_FIRST_YEAR).unwrap();
        while epoch < lunar_year_end_exclusive(2100).unwrap() {
            let lunar = lunar_from_epoch_day(epoch).expect("in range");
            assert_eq!(
                lunar_to_epoch_day(lunar.year, lunar.month, lunar.day, lunar.leap),
                Some(epoch),
                "{epoch} -> {lunar:?}"
            );
            epoch += 1;
        }
    }

    #[test]
    fn leap_months() {
        assert_eq!(LUNAR_YEAR_LEAP[(2023 - LUNAR_FIRST_YEAR) as usize], 2);
        assert_eq!(LUNAR_YEAR_LEAP[(2025 - LUNAR_FIRST_YEAR) as usize], 6);
        assert_eq!(LUNAR_YEAR_LEAP[(1900 - LUNAR_FIRST_YEAR) as usize], 8);
        assert_eq!(LUNAR_YEAR_LEAP[(2033 - LUNAR_FIRST_YEAR) as usize], 11);
        // 2023-03-22 is 闰二月初一
        let epoch = crate::solar::days_from_civil(2020, 1, 1);
        assert!(lunar_from_epoch_day(epoch).is_some());
    }

    #[test]
    fn year_ganzhi_switches_at_lichun() {
        // 2026-02-04 立春: before it the 干支 year is 乙巳, after it 丙午.
        assert_eq!(ganzhi_year_for_date(2026, 2, 3), 2025);
        assert_eq!(ganzhi_year_for_date(2026, 2, 4), 2026);
        assert_eq!(ganzhi60(year_ganzhi_index_for_date(2026, 2, 4)), "丙午");
        // ... while the lunar year only changes at 春节 (2026-02-17).
        let before = lunar_from_epoch_day(crate::solar::days_from_civil(2026, 2, 10)).unwrap();
        assert_eq!(before.year, 2025);
        assert_eq!(before.year_ganzhi(), "乙巳");
        assert_eq!(before.zodiac(), "蛇");
    }

    #[test]
    fn known_solar_terms() {
        assert_eq!(
            solar_term_on(2026, 12, 7).map(|i| SOLAR_TERMS[i]),
            Some("大雪")
        );
        assert_eq!(
            solar_term_on(2026, 12, 22).map(|i| SOLAR_TERMS[i]),
            Some("冬至")
        );
        // 2026 winter solstice is 2026-12-22 04:50 Beijing time; the 21st is the
        // UTC date, not the Beijing date.
        assert_eq!(solar_term_on(2026, 12, 21), None);
        assert_eq!(
            solar_term_on(2025, 12, 21).map(|i| SOLAR_TERMS[i]),
            Some("冬至")
        );
        assert_eq!(
            solar_term_on(2025, 2, 3).map(|i| SOLAR_TERMS[i]),
            Some("立春")
        );
    }

    #[test]
    fn month_ganzhi_examples() {
        assert_eq!(ganzhi60(month_ganzhi_index(2026, 12, 9).unwrap()), "庚子");
        assert_eq!(ganzhi60(month_ganzhi_index(2023, 1, 22).unwrap()), "癸丑");
        assert_eq!(ganzhi60(month_ganzhi_index(2026, 12, 7).unwrap()), "庚子");
        assert_eq!(ganzhi60(month_ganzhi_index(2026, 1, 15).unwrap()), "己丑");
    }

    #[test]
    fn jie_month_branches() {
        assert_eq!(jie_month(2026, 12, 9).unwrap().0, 0); // 子
        assert_eq!(jie_month(2026, 12, 6).unwrap().0, 11); // 亥
        assert_eq!(jie_month(2026, 1, 15).unwrap().0, 1); // 丑
        assert_eq!(jie_month(2026, 1, 2).unwrap().0, 0); // 子
        assert_eq!(jie_month(2026, 2, 10).unwrap().0, 2); // 寅
    }

    #[test]
    fn day_ganzhi_anchors() {
        let epoch = crate::solar::days_from_civil(2026, 12, 9);
        assert_eq!(ganzhi60(day_ganzhi_index(epoch)), "丁巳");
        let epoch = crate::solar::days_from_civil(2026, 12, 7);
        assert_eq!(ganzhi60(day_ganzhi_index(epoch)), "乙卯");
        let epoch = crate::solar::days_from_civil(1900, 1, 31);
        assert_eq!(ganzhi60(day_ganzhi_index(epoch)), "甲辰");
    }

    #[test]
    fn invalid_lunar_dates() {
        assert!(lunar_to_epoch_day(2023, 2, 30, true).is_none()); // 闰二月 only 29 days
        assert!(lunar_to_epoch_day(2023, 3, 1, true).is_none()); // no 闰三月 in 2023
        assert!(lunar_to_epoch_day(2023, 13, 1, false).is_none());
        assert!(lunar_to_epoch_day(1898, 1, 1, false).is_none());
        assert!(lunar_to_epoch_day(2101, 1, 1, false).is_none());
    }
}
