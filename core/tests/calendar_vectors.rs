//! Reference-vector tests for the calendar face of `rtcore`.
//!
//! Every expected value here was cross-checked against a published source:
//! * 春节 dates and leap months: 紫金山天文台/香港天文台 万年历;
//! * 2026 solar terms: 紫金山天文台 2026 年节气时刻表
//!   (大雪 12-07 10:53, 冬至 12-22 04:50 Beijing time);
//! * day 干支 / 建除 / 值神 / 纳音 / 彭祖 / 胎神 / 星宿 for 2026-12-09:
//!   lunar_python 1.4.9 (寿星天文历) — see `docs` and the delivery report.

use rtcore::api::{self, DayInfo, LunarInfo, MonthDay, RepeatSpec};
use rtcore::solar;

fn day(y: i32, m: u32, d: u32) -> i64 {
    solar::days_from_civil(y, m, d)
}

#[test]
fn spring_festivals_are_lunar_new_year() {
    for (y, m, d) in [
        (2023, 1, 22),
        (2024, 2, 10),
        (2025, 1, 29),
        (2026, 2, 17),
    ] {
        let info = api::day_info(y, m, d);
        assert!(info.ok, "{y}-{m}-{d}");
        assert_eq!(info.epoch_day, day(y, m, d));
        assert_eq!(
            (
                info.lunar.year,
                info.lunar.month,
                info.lunar.day,
                info.lunar.leap
            ),
            (y, 1, 1, false),
            "{y}-{m}-{d}"
        );
        assert_eq!(info.lunar.month_name, "正月");
        assert_eq!(info.lunar.day_name, "初一");
        assert_eq!(info.lunar.full, "正月初一");
        assert!(info.festivals.iter().any(|f| f == "春节"));
        assert_eq!(info.weekday, solar::weekday(day(y, m, d)));
    }
}

#[test]
fn required_vector_2026_12_09() {
    let info = api::day_info(2026, 12, 9);
    assert!(info.ok);
    assert_eq!(info.date, "2026-12-09");
    assert_eq!(info.epoch_day, 20796);
    // 2026-12-09 is a Wednesday, and the contract encodes Mon=1 … Sun=7.
    assert_eq!(info.weekday, 3);
    assert_eq!(
        (info.lunar.year, info.lunar.month, info.lunar.day, info.lunar.leap),
        (2026, 11, 1, false)
    );
    assert_eq!(info.lunar.year_name, "丙午");
    assert_eq!(info.ganzhi.year, "丙午");
    assert_eq!(info.lunar.zodiac, "马");
    assert_eq!(info.lunar.month_name, "冬月");
    assert_eq!(info.lunar.day_name, "初一");
    assert_eq!(info.lunar.full, "冬月初一");
    assert_eq!(info.ganzhi.month, "庚子");
    assert_eq!(info.ganzhi.day, "丁巳");
    assert_eq!(info.solar_term, None);

    let almanac = info.almanac.expect("almanac present");
    assert_eq!(almanac.jian_chu, "执");
    assert_eq!(almanac.zhi_shen.name, "玄武");
    assert_eq!(almanac.zhi_shen.luck, "凶");
    assert_eq!(almanac.chong_sha, "冲猪(辛亥)煞东");
    assert_eq!(almanac.na_yin, "沙中土");
    assert_eq!(
        almanac.peng_zu,
        vec!["丁不剃头头必生疮", "巳不远行财物伏藏"]
    );
    assert_eq!(almanac.tai_shen, "仓库床 外正东");
    assert_eq!(almanac.xiu.name, "轸水蚓");
    assert_eq!(almanac.xiu.luck, "吉");
    assert!(!almanac.yi.is_empty());
    assert!(!almanac.ji.is_empty());
    assert!(almanac.yi.len() <= 8 && almanac.ji.len() <= 8);
    // Our documented school: 子月巳日 hits 天德 (子月见巳); 冬月丁巳 is 四废,
    // and the black-path 值神 玄武 is listed as a 凶煞.
    assert_eq!(almanac.lucky_gods, vec!["天德"]);
    assert!(almanac.unlucky_gods.contains(&"玄武".to_string()));
    assert!(almanac.unlucky_gods.contains(&"四废".to_string()));
}

#[test]
fn required_solar_terms_2026() {
    // 大雪 2026-12-07 10:53 北京时间.
    let daxue = api::day_info(2026, 12, 7);
    assert_eq!(daxue.solar_term.as_deref(), Some("大雪"));
    assert!(daxue.festivals.iter().any(|f| f == "大雪"));

    // 冬至 is 2026-12-22 04:50 北京时间 (紫金山天文台). 2026-12-21 is the UTC
    // date of the solstice, *not* the Beijing date, so it stays a normal day.
    let dongzhi = api::day_info(2026, 12, 22);
    assert_eq!(dongzhi.solar_term.as_deref(), Some("冬至"));
    assert!(dongzhi.festivals.iter().any(|f| f == "冬至"));
    let utc_date = api::day_info(2026, 12, 21);
    assert_eq!(utc_date.solar_term, None);
}

#[test]
fn solar_terms_are_monotonic_and_complete() {
    // Each Gregorian year 1900..=2100 has exactly one of each of the 24 terms.
    for year in 1900..=2100u32 {
        let mut hits = std::collections::BTreeMap::new();
        for month in 1..=12u32 {
            for item in api::month_days(year as i32, month) {
                if let Some(term) = item.solar_term {
                    *hits.entry(term).or_insert(0) += 1;
                }
            }
        }
        assert_eq!(hits.len(), 24, "{year}: {:?}", hits.keys().collect::<Vec<_>>());
        assert!(hits.values().all(|&n| n == 1), "{year}");
    }
}

#[test]
fn leap_months_2023_and_2025() {
    // 2023-03-22 = 闰二月初一
    let leap_2023 = api::day_info(2023, 3, 22);
    assert_eq!(
        (
            leap_2023.lunar.month,
            leap_2023.lunar.day,
            leap_2023.lunar.leap
        ),
        (2, 1, true)
    );
    assert_eq!(leap_2023.lunar.month_name, "闰二月");
    // the regular 二月初一 is one month earlier: 2023-02-20
    let regular_2023 = api::day_info(2023, 2, 20);
    assert_eq!(
        (
            regular_2023.lunar.month,
            regular_2023.lunar.day,
            regular_2023.lunar.leap
        ),
        (2, 1, false)
    );

    // 2025-07-25 = 闰六月初一
    let leap_2025 = api::day_info(2025, 7, 25);
    assert_eq!(
        (leap_2025.lunar.month, leap_2025.lunar.day, leap_2025.lunar.leap),
        (6, 1, true)
    );
    assert_eq!(leap_2025.lunar.month_name, "闰六月");
    assert_eq!(api::lunar_to_solar(2025, 6, 1, true), Some(day(2025, 7, 25)));
    assert_eq!(api::lunar_to_solar(2025, 6, 1, false), Some(day(2025, 6, 25)));
}

#[test]
fn lunar_to_solar_matches_reference_points() {
    // 1900-01-31 = 1900 正月初一 (base of the Chinese calendar tables)
    assert_eq!(api::lunar_to_solar(1900, 1, 1, false), Some(day(1900, 1, 31)));
    // 2100-12-31 = 2100 腊月初一 (per the reference table)
    assert_eq!(api::lunar_to_solar(2100, 12, 1, false), Some(day(2100, 12, 31)));
    // 2033 has the famous 闰十一月, starting 2033-12-22.
    assert_eq!(api::lunar_to_solar(2033, 11, 1, true), Some(day(2033, 12, 22)));
    // non-existent dates
    assert_eq!(api::lunar_to_solar(2023, 2, 30, true), None);
    assert_eq!(api::lunar_to_solar(2023, 3, 1, true), None);
    assert_eq!(api::lunar_to_solar(2026, 0, 1, false), None);
    assert_eq!(api::lunar_to_solar(1898, 1, 1, false), None);
}

#[test]
fn boundaries_do_not_panic() {
    let first = api::day_info(1900, 1, 31);
    assert!(first.ok);
    assert_eq!((first.lunar.year, first.lunar.month, first.lunar.day), (1900, 1, 1));
    assert_eq!(first.date, "1900-01-31");

    let last = api::day_info(2100, 12, 31);
    assert!(last.ok);
    assert_eq!(last.epoch_day, day(2100, 12, 31));
    assert_eq!(last.weekday, 5); // 2100-12-31 is a Friday

    // Every first/last day of the supported range answers without panicking.
    for (y, m, d) in [(1900, 1, 1), (1900, 2, 28), (2100, 1, 1), (2100, 12, 31)] {
        let info = api::day_info(y, m, d);
        assert_eq!(info.ok, true, "{y}-{m}-{d}");
    }
    for (y, m) in [(1900, 1), (1900, 12), (2100, 1), (2100, 12)] {
        assert_eq!(api::month_days(y, m).len(), solar::days_in_month(y, m) as usize);
    }
}

#[test]
fn month_grid_matches_day_info() {
    for (y, m) in [(2026, 12), (2024, 2), (1900, 1), (2100, 12), (2023, 3)] {
        let days = api::month_days(y, m);
        assert_eq!(days.len(), solar::days_in_month(y, m) as usize);
        for item in &days {
            let info = api::day_info(y, m, item.day);
            assert_eq!(item.epoch_day, info.epoch_day);
            assert_eq!(item.weekday, info.weekday);
            assert_eq!(item.lunar_day_name, info.lunar.day_name);
            assert_eq!(item.lunar_month_name, info.lunar.month_name);
            assert_eq!(item.solar_term, info.solar_term);
            assert_eq!(item.festivals, info.festivals);
        }
    }
}

#[test]
fn festivals_cover_the_contract_lists() {
    // 公历
    for (m, d, name) in [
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
    ] {
        let info = api::day_info(2026, m, d);
        assert!(info.festivals.iter().any(|f| f == name), "2026-{m}-{d} {name}");
    }
    // 农历
    let lunar_festivals = [
        (2026, 2, 17, "春节"),
        (2026, 3, 3, "元宵节"),
        (2026, 3, 20, "龙抬头"),
        (2026, 6, 19, "端午节"),
        (2026, 8, 19, "七夕"),
        (2026, 8, 27, "中元节"),
        (2026, 9, 25, "中秋节"),
        (2026, 10, 18, "重阳节"),
        (2027, 1, 15, "腊八节"),
        (2027, 1, 30, "小年"),
        (2026, 2, 16, "除夕"),
    ];
    for (y, m, d, name) in lunar_festivals {
        let info = api::day_info(y, m, d);
        assert!(info.festivals.iter().any(|f| f == name), "{y}-{m}-{d} {name}");
    }
    // 感恩节: 4th Thursday of November
    assert!(api::day_info(2026, 11, 26)
        .festivals
        .iter()
        .any(|f| f == "感恩节"));
    // Never more than 3 entries.
    let mut epoch = day(1900, 1, 1);
    while epoch <= day(2100, 12, 31) {
        let (y, m, d) = solar::civil_from_days(epoch);
        assert!(api::day_info(y, m, d).festivals.len() <= 3);
        epoch += 1;
    }
}

#[test]
fn almanac_is_stable_and_complete_for_every_day() {
    let mut epoch = day(1900, 1, 1);
    let mut max_yi = 0;
    let mut max_ji = 0;
    while epoch <= day(2100, 12, 31) {
        let (y, m, d) = solar::civil_from_days(epoch);
        let info = api::day_info(y, m, d);
        let almanac = info.almanac.expect("almanac for every supported day");
        assert!(!almanac.yi.is_empty() && !almanac.ji.is_empty());
        assert!(!almanac.jian_chu.is_empty());
        assert!(!almanac.zhi_shen.name.is_empty());
        assert!(["吉", "凶"].contains(&almanac.zhi_shen.luck.as_str()));
        assert!(almanac.chong_sha.starts_with('冲'));
        assert!(almanac.chong_sha.contains("煞"));
        assert!(!almanac.na_yin.is_empty());
        assert_eq!(almanac.peng_zu.len(), 2);
        assert!(!almanac.tai_shen.is_empty());
        assert!(almanac.xiu.name.chars().count() == 3);
        assert!(["吉", "凶"].contains(&almanac.xiu.luck.as_str()));
        assert!(almanac.lucky_gods.len() <= 8);
        assert!(almanac.unlucky_gods.len() <= 8);
        // Deterministic: asking twice yields the same data.
        let again = api::day_info(y, m, d).almanac.unwrap();
        assert_eq!(almanac.yi, again.yi);
        assert_eq!(almanac.ji, again.ji);
        assert_eq!(almanac.jian_chu, again.jian_chu);
        max_yi = max_yi.max(almanac.yi.len());
        max_ji = max_ji.max(almanac.ji.len());
        epoch += 1;
    }
    assert!(max_yi <= 8 && max_ji <= 8);
}

#[test]
fn invalid_dates_return_ok_false_with_empty_fields() {
    for (y, m, d) in [
        (1899, 12, 31),
        (2101, 1, 1),
        (2026, 0, 1),
        (2026, 13, 1),
        (2026, 2, 29),
        (2026, 2, 30),
        (2026, 4, 31),
        (2026, 1, 0),
        (2026, 1, 32),
    ] {
        let info: DayInfo = api::day_info(y, m, d);
        assert!(!info.ok, "{y}-{m}-{d}");
        assert_eq!(info.epoch_day, 0);
        assert_eq!(info.weekday, 0);
        assert!(info.date.is_empty());
        assert!(info.solar_term.is_none());
        assert!(info.festivals.is_empty());
        assert!(info.almanac.is_none());
        assert_eq!(info.lunar.full, "");
        assert_eq!(info.ganzhi.day, "");
    }
    assert!(api::month_days(1899, 12).is_empty());
    assert!(api::month_days(2101, 1).is_empty());
    assert!(api::month_days(2026, 0).is_empty());
    assert!(api::month_days(2026, 13).is_empty());
}

#[test]
fn ganzhi_year_switches_at_lichun_but_lunar_year_at_chunjie() {
    // 2026 立春 = 2026-02-04; 2026 春节 = 2026-02-17.
    let before = api::day_info(2026, 2, 3);
    assert_eq!(before.ganzhi.year, "乙巳");
    assert_eq!(before.lunar.year, 2025); // lunar year still 2025
    assert_eq!(before.lunar.year_name, "乙巳");
    let between = api::day_info(2026, 2, 10);
    assert_eq!(between.ganzhi.year, "丙午"); // 干支 year already 2026
    assert_eq!(between.lunar.year, 2025); // …while the lunar year is still 2025
    assert_eq!(between.lunar.year_name, "乙巳");
    let after = api::day_info(2026, 2, 17);
    assert_eq!(after.ganzhi.year, "丙午");
    assert_eq!(after.lunar.year, 2026);
    assert_eq!(after.lunar.year_name, "丙午");
}

#[test]
fn public_api_signatures_are_the_contract() {
    // Compile-time guards for the exact signatures the egui shell links against.
    let _: fn(i32, u32, u32) -> DayInfo = api::day_info;
    let _: fn(i32, u32) -> Vec<MonthDay> = api::month_days;
    let _: fn(&RepeatSpec, i64, usize) -> Vec<i64> = api::expand;
    let _: fn(i32, u32, u32, bool) -> Option<i64> = api::lunar_to_solar;
    let _ = LunarInfo {
        year: 0,
        month: 0,
        day: 0,
        leap: false,
        year_name: String::new(),
        zodiac: String::new(),
        month_name: String::new(),
        day_name: String::new(),
        full: String::new(),
    };
}
