//! 黄历 (traditional Chinese almanac) for a single day.
//!
//! ## Chosen school
//!
//! 传统黄历的宜忌在不同流派/通书之间有差异（甚至同一天两个网站会给出相反的
//! 宜忌）。本模块采用一套**明确、可复现的简化规则**，同一天的结果永远相同：
//!
//! 1. **建除十二神**：月建（以 12 个「节」为界）所在日支为「建」，顺行
//!    「建除满平定执破危成收开闭」。
//! 2. **黄道黑道十二值神**：按《协纪辨方书》的月支起青龙表排布
//!    （子月青龙在申、丑月青龙在戌、寅月青龙在子 …），青龙/明堂/金匮/天德/
//!    玉堂/司命为黄道（吉），天刑/朱雀/白虎/天牢/玄武/勾陈为黑道（凶）。
//! 3. **宜忌** = 建除十二神宜忌表（下表）为主，再用少量吉神凶煞修正：
//!    * 天德 / 月德 / 天赦 → 加「祭祀、祈福」；
//!    * 三合 → 加「会亲友、嫁娶」；六合 → 加「会亲友」；母仓 → 加「纳畜」；
//!    * 值神黄道 → 忌加「词讼」；值神黑道 → 忌加「出行」；
//!    * 月害 → 忌加「出行、嫁娶」；月刑 → 忌加「词讼」；
//!    * 月破（日支冲月支）为「诸事不宜」，宜只留「求医、破屋、坏垣」。
//! 4. **冲煞**：日支六冲 + 天干相克（甲戊、乙己、丙庚、丁辛、戊壬、己癸、
//!    庚甲、辛乙、壬丙、癸丁），煞方按「申子辰煞南、寅午戌煞北、亥卯未煞西、
//!    巳酉丑煞东」。
//! 5. **纳音 / 彭祖百忌 / 胎神 / 二十八宿** 使用与主流万年历一致的静态表。
//!
//! 与部分网站的差异主要来自：宜忌流派不同、胎神用「日胎神」而非「月胎神」、
//! 二十八宿起宿差异。这些字段只作展示，不参与任何时间计算。

use crate::data;
use crate::lunar::{self, GAN, ZHI};
use crate::solar;

/// 十二值神（黄道黑道），index 0 = 青龙, aligned with `(日支 + offset) % 12`.
const TIAN_SHEN: [&str; 12] = [
    "青龙", "明堂", "天刑", "朱雀", "金匮", "天德", "白虎", "玉堂", "天牢", "玄武", "司命", "勾陈",
];
/// 值神吉凶: true = 黄道吉神.
const TIAN_SHEN_GOOD: [bool; 12] = [
    true, true, false, false, true, true, false, true, false, false, true, false,
];
/// 月支 → 值神偏移（《协纪辨方书》青龙起例）. 子月青龙在申，故 offset = 4.
const TIAN_SHEN_OFFSET: [usize; 12] = [4, 2, 0, 10, 8, 6, 4, 2, 0, 10, 8, 6];

/// 建除十二神.
const JIAN_CHU: [&str; 12] = [
    "建", "除", "满", "平", "定", "执", "破", "危", "成", "收", "开", "闭",
];

/// 建除十二神宜忌表（简化流派，见模块注释）.
const JIAN_CHU_YI: [&[&str]; 12] = [
    &["出行", "上任", "会友", "上书", "见工"],
    &["祭祀", "除服", "沐浴", "求医", "扫舍"],
    &["祭祀", "祈福", "结亲", "开市", "交易"],
    &["修造", "涂泥", "平治道涂"],
    &["祭祀", "嫁娶", "安床", "交易", "立券"],
    &["祭祀", "捕捉", "纳畜", "造屋"],
    &["求医", "破屋", "坏垣"],
    &["祭祀", "安床", "修造"],
    &["嫁娶", "开市", "交易", "入学", "安葬"],
    &["纳财", "收账", "进人口", "捕捉"],
    &["开市", "交易", "嫁娶", "入学", "出行"],
    &["安葬", "修坟", "筑堤"],
];
const JIAN_CHU_JI: [&[&str]; 12] = [
    &["动土", "开仓", "出货财", "安葬"],
    &["出行", "嫁娶", "开市", "动土"],
    &["服药", "栽种", "安葬", "赴任"],
    &["祈福", "求嗣", "开渠"],
    &["诉讼", "出行", "移徙"],
    &["开市", "出行", "移徙", "嫁娶"],
    &["嫁娶", "开市", "动土", "安葬", "出行"],
    &["登高", "行船", "出行"],
    &["诉讼", "破土"],
    &["开市", "安葬", "出行"],
    &["安葬", "动土", "破土"],
    &["开市", "出行", "嫁娶", "祈福"],
];

/// 六冲方向煞: 申子辰煞南、寅午戌煞北、亥卯未煞西、巳酉丑煞东.
const SHA: [&str; 12] = [
    "南", "东", "北", "西", "南", "东", "北", "西", "南", "东", "北", "西",
];

/// 三合局 (申子辰 / 亥卯未 / 寅午戌 / 巳酉丑).
const SAN_HE: [[usize; 3]; 4] = [[8, 0, 4], [11, 3, 7], [2, 6, 10], [5, 9, 1]];
/// 六合对.
const LIU_HE: [(usize, usize); 6] = [(0, 1), (2, 11), (3, 10), (4, 9), (5, 8), (6, 7)];
/// 六害对.
const LIU_HAI: [(usize, usize); 6] = [(0, 7), (1, 6), (2, 5), (3, 4), (8, 11), (9, 10)];
/// 相刑: 子刑卯、卯刑子、寅刑巳、巳刑申、申刑寅、丑刑戌、戌刑未、未刑丑、辰午酉亥自刑.
const XING: [usize; 12] = [3, 10, 5, 0, 4, 8, 6, 1, 2, 7, 9, 11];

/// Everything the `almanac` JSON object carries.
#[derive(Debug, Clone)]
pub struct Almanac {
    pub jian_chu: &'static str,
    pub yi: Vec<&'static str>,
    pub ji: Vec<&'static str>,
    pub zhi_shen: &'static str,
    pub zhi_shen_luck: &'static str,
    pub chong_sha: String,
    pub na_yin: &'static str,
    pub peng_zu: [&'static str; 2],
    pub tai_shen: &'static str,
    pub xiu_name: &'static str,
    pub xiu_luck: &'static str,
    pub lucky_gods: Vec<&'static str>,
    pub unlucky_gods: Vec<&'static str>,
}

fn season(month_branch: usize) -> usize {
    match month_branch {
        2..=4 => 0,   // 寅卯辰 = 春
        5..=7 => 1,   // 巳午未 = 夏
        8..=10 => 2,  // 申酉戌 = 秋
        _ => 3,       // 亥子丑 = 冬
    }
}

fn add_unique(list: &mut Vec<&'static str>, items: &[&'static str]) {
    for &item in items {
        if !list.contains(&item) {
            list.push(item);
        }
    }
}

fn remove_item(list: &mut Vec<&'static str>, item: &str) {
    list.retain(|&x| x != item);
}

/// 天德: 月支 → (is_stem, index).
fn is_tian_de(month_branch: usize, day_stem: usize, day_branch: usize) -> bool {
    const TIAN_DE: [(bool, usize); 12] = [
        (false, 5),  // 子月见巳
        (true, 6),   // 丑月见庚
        (true, 3),   // 寅月见丁
        (false, 8),  // 卯月见申
        (true, 8),   // 辰月见壬
        (true, 7),   // 巳月见辛
        (false, 11), // 午月见亥
        (true, 0),   // 未月见甲
        (true, 9),   // 申月见癸
        (false, 2),  // 酉月见寅
        (true, 2),   // 戌月见丙
        (true, 1),   // 亥月见乙
    ];
    let (stem, idx) = TIAN_DE[month_branch];
    if stem {
        day_stem == idx
    } else {
        day_branch == idx
    }
}

/// 月德: 寅午戌月丙日、申子辰月壬日、亥卯未月甲日、巳酉丑月庚日.
fn is_yue_de(month_branch: usize, day_stem: usize) -> bool {
    match month_branch {
        2 | 6 | 10 => day_stem == 2,
        8 | 0 | 4 => day_stem == 8,
        11 | 3 | 7 => day_stem == 0,
        _ => day_stem == 6,
    }
}

/// 天赦: 春戊寅、夏甲午、秋戊申、冬甲子.
fn is_tian_she(month_branch: usize, day_stem: usize, day_branch: usize) -> bool {
    let (stem, branch) = match season(month_branch) {
        0 => (4, 2),
        1 => (0, 6),
        2 => (4, 8),
        _ => (0, 0),
    };
    day_stem == stem && day_branch == branch
}

/// 母仓: 春亥子、夏寅卯、秋巳午、冬申酉.
fn is_mu_cang(month_branch: usize, day_branch: usize) -> bool {
    let pair = match season(month_branch) {
        0 => (11, 0),
        1 => (2, 3),
        2 => (5, 6),
        _ => (8, 9),
    };
    day_branch == pair.0 || day_branch == pair.1
}

fn is_san_he(month_branch: usize, day_branch: usize) -> bool {
    month_branch != day_branch
        && SAN_HE
            .iter()
            .any(|g| g.contains(&month_branch) && g.contains(&day_branch))
}

fn is_liu_he(month_branch: usize, day_branch: usize) -> bool {
    LIU_HE
        .iter()
        .any(|&(a, b)| (a == month_branch && b == day_branch) || (b == month_branch && a == day_branch))
}

fn is_liu_hai(month_branch: usize, day_branch: usize) -> bool {
    LIU_HAI
        .iter()
        .any(|&(a, b)| (a == month_branch && b == day_branch) || (b == month_branch && a == day_branch))
}

/// 四废: 春庚申辛酉、夏壬子癸亥、秋甲寅乙卯、冬丙午丁巳.
fn is_si_fei(month_branch: usize, day_stem: usize, day_branch: usize) -> bool {
    let (a, b) = match season(month_branch) {
        0 => ((6, 8), (7, 9)),
        1 => ((8, 0), (9, 11)),
        2 => ((0, 2), (1, 3)),
        _ => ((2, 6), (3, 5)),
    };
    (day_stem, day_branch) == a || (day_stem, day_branch) == b
}

/// All almanac data for one epoch day. `None` only outside the 1900–2100 range.
pub fn of(epoch_day: i64) -> Option<Almanac> {
    let (year, month, day) = solar::civil_from_days(epoch_day);
    if !solar::in_supported_range(year, month, day) {
        return None;
    }
    let (month_branch, _ganzhi_year) = lunar::jie_month(year, month, day)?;

    let day_index = lunar::day_ganzhi_index(epoch_day);
    let day_stem = day_index % 10;
    let day_branch = day_index % 12;

    let jian_chu_index = (day_branch + 12 - month_branch) % 12;
    let jian_chu = JIAN_CHU[jian_chu_index];

    let zhi_shen_index = (day_branch + TIAN_SHEN_OFFSET[month_branch]) % 12;
    let zhi_shen = TIAN_SHEN[zhi_shen_index];
    let zhi_shen_good = TIAN_SHEN_GOOD[zhi_shen_index];

    let month_po = day_branch == (month_branch + 6) % 12;
    let month_hai = is_liu_hai(month_branch, day_branch);
    let month_xing = XING[month_branch] == day_branch;

    let mut lucky_gods: Vec<&'static str> = Vec::new();
    if is_tian_de(month_branch, day_stem, day_branch) {
        lucky_gods.push("天德");
    }
    if is_yue_de(month_branch, day_stem) {
        lucky_gods.push("月德");
    }
    if is_tian_she(month_branch, day_stem, day_branch) {
        lucky_gods.push("天赦");
    }
    if is_san_he(month_branch, day_branch) {
        lucky_gods.push("三合");
    }
    if is_liu_he(month_branch, day_branch) {
        lucky_gods.push("六合");
    }
    if is_mu_cang(month_branch, day_branch) {
        lucky_gods.push("母仓");
    }
    if zhi_shen_good {
        lucky_gods.push(zhi_shen);
    }

    let mut unlucky_gods: Vec<&'static str> = Vec::new();
    if month_po {
        unlucky_gods.push("月破");
    }
    if month_hai {
        unlucky_gods.push("月害");
    }
    if month_xing {
        unlucky_gods.push("月刑");
    }
    if is_si_fei(month_branch, day_stem, day_branch) {
        unlucky_gods.push("四废");
    }
    if !zhi_shen_good {
        unlucky_gods.push(zhi_shen);
    }

    // --- 宜 / 忌 -----------------------------------------------------------
    let mut yi: Vec<&'static str> = JIAN_CHU_YI[jian_chu_index].to_vec();
    let mut ji: Vec<&'static str> = JIAN_CHU_JI[jian_chu_index].to_vec();
    if month_po {
        // 月破日诸事不宜，只有拆旧、求医这类「以破制破」的事可做。
        yi = vec!["求医", "破屋", "坏垣"];
        ji = vec!["诸事不宜"];
    } else {
        if lucky_gods.contains(&"天德") || lucky_gods.contains(&"月德") || lucky_gods.contains(&"天赦")
        {
            add_unique(&mut yi, &["祭祀", "祈福"]);
        }
        if lucky_gods.contains(&"三合") {
            add_unique(&mut yi, &["会亲友", "嫁娶"]);
        } else if lucky_gods.contains(&"六合") {
            add_unique(&mut yi, &["会亲友"]);
        }
        if lucky_gods.contains(&"母仓") {
            add_unique(&mut yi, &["纳畜"]);
        }
        if zhi_shen_good {
            add_unique(&mut yi, &["祈福"]);
        } else {
            add_unique(&mut ji, &["出行"]);
        }
        if month_hai {
            add_unique(&mut ji, &["出行", "嫁娶"]);
        }
        if month_xing {
            add_unique(&mut ji, &["词讼"]);
        }
        // An action that appears in both lists is contradictory; 忌 wins.
        for item in ji.clone() {
            remove_item(&mut yi, item);
        }
    }
    yi.truncate(8);
    ji.truncate(8);

    // --- 冲煞 / 纳音 / 彭祖 / 胎神 / 星宿 --------------------------------
    let chong_stem = (day_stem + 4) % 10;
    let chong_branch = (day_branch + 6) % 12;
    let chong_sha = format!(
        "冲{}({}{})煞{}",
        lunar::ZODIAC[chong_branch],
        GAN[chong_stem],
        ZHI[chong_branch],
        SHA[day_branch]
    );

    let xiu_index = (epoch_day + 7).rem_euclid(28) as usize;
    let xiu_name = data::XIU_NAMES[xiu_index];
    let xiu_luck = if data::XIU_GOOD[xiu_index] {
        "吉"
    } else {
        "凶"
    };

    Some(Almanac {
        jian_chu,
        yi,
        ji,
        zhi_shen,
        zhi_shen_luck: if zhi_shen_good { "吉" } else { "凶" },
        chong_sha,
        na_yin: data::NA_YIN[day_index],
        peng_zu: [data::PENG_ZU_GAN[day_stem], data::PENG_ZU_ZHI[day_branch]],
        tai_shen: data::TAI_SHEN[day_index],
        xiu_name,
        xiu_luck,
        lucky_gods,
        unlucky_gods,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> i64 {
        solar::days_from_civil(y, m, d)
    }

    #[test]
    fn matches_reference_2026_12_09() {
        // Cross-checked against lunar_python 1.4.9 / 中华万年历 for 2026-12-09:
        // 丁巳日, 子月, 建除「执」, 值神「玄武」, 纳音沙中土, 冲猪(辛亥)煞东.
        let a = of(day(2026, 12, 9)).unwrap();
        assert_eq!(a.jian_chu, "执");
        assert_eq!(a.zhi_shen, "玄武");
        assert_eq!(a.zhi_shen_luck, "凶");
        assert_eq!(a.chong_sha, "冲猪(辛亥)煞东");
        assert_eq!(a.na_yin, "沙中土");
        assert_eq!(
            a.peng_zu,
            ["丁不剃头头必生疮", "巳不远行财物伏藏"]
        );
        assert_eq!(a.tai_shen, "仓库床 外正东");
        assert_eq!(a.xiu_name, "轸水蚓");
        assert_eq!(a.xiu_luck, "吉");
        assert!(a.unlucky_gods.contains(&"玄武"));
    }

    #[test]
    fn deterministic_and_non_empty() {
        let mut epoch = day(1900, 1, 31);
        let end = day(2100, 12, 31);
        let mut days = 0;
        while epoch <= end {
            let a = of(epoch).unwrap();
            assert!(!a.yi.is_empty(), "{epoch}");
            assert!(!a.ji.is_empty(), "{epoch}");
            assert!(!a.jian_chu.is_empty());
            assert!(!a.na_yin.is_empty());
            assert_eq!(a.yi.len(), a.yi.iter().collect::<std::collections::HashSet<_>>().len());
            assert_eq!(a.ji.len(), a.ji.iter().collect::<std::collections::HashSet<_>>().len());
            assert_eq!(of(epoch).unwrap().jian_chu, a.jian_chu);
            epoch += 1;
            days += 1;
        }
        assert!(days > 70_000);
    }

    #[test]
    fn jian_chu_cycles_with_day_branch() {
        // Reference values from lunar_python 1.4.9 (建除十二神): 月建所在日支为「建」.
        for (y, m, d, expected) in [
            (2023, 1, 22, "平"),
            (2024, 2, 10, "满"),
            (2025, 1, 29, "收"),
            (2026, 2, 17, "成"),
            (2026, 12, 7, "平"),
            (2026, 12, 9, "执"),
            (2026, 12, 21, "执"),
        ] {
            assert_eq!(of(day(y, m, d)).unwrap().jian_chu, expected, "{y}-{m}-{d}");
        }
        // Inside 子月 (from 大雪 on 2026-12-07) the cycle runs 建除满… on 子丑寅…
        let mut seen = Vec::new();
        for d in 7..=31 {
            let epoch = day(2026, 12, d);
            let zhi = lunar::day_ganzhi_index(epoch) % 12;
            let expected = JIAN_CHU[zhi];
            assert_eq!(of(epoch).unwrap().jian_chu, expected);
            seen.push(expected);
        }
        assert!(seen.contains(&"建") && seen.contains(&"闭"));
    }

    #[test]
    fn month_break_suppresses_good_deeds() {
        // 2026-12-21 is 己巳 in 子月 → 日支巳 is not the break; find a real 月破:
        // 子月 (from 2026-12-07) the 午 day is the break.
        let mut found = false;
        for d in 7..=31 {
            let a = of(day(2026, 12, d)).unwrap();
            if a.unlucky_gods.contains(&"月破") {
                assert_eq!(a.yi, vec!["求医", "破屋", "坏垣"]);
                assert_eq!(a.ji, vec!["诸事不宜"]);
                found = true;
            }
        }
        assert!(found, "子月 must contain a 午 day");
    }

    #[test]
    fn twenty_eight_mansions_cycle() {
        let mut names = Vec::new();
        for offset in 0..28 {
            let name = of(day(2026, 1, 1) + offset).unwrap().xiu_name;
            names.push(name);
        }
        assert_eq!(names.iter().collect::<std::collections::HashSet<_>>().len(), 28);
    }
}
