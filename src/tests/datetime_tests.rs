// src/tests/datetime_tests.rs
// … ≤ ≥ ≠ ≟

//! tests for `datetime.rs` functions

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::str;
use std::time::UNIX_EPOCH;

use ::bstr::ByteSlice;
// for `with_nanosecond()`, `year()`, and others
#[allow(unused_imports)]
use ::chrono::{
    Datelike,
    Timelike,
};
use ::ere_datetimes_impl::{
    CGN_ALL,
    CGP_DAY_ALL,
    CGP_EPOCH_ALL,
    CGP_FRACTIONAL_ALL,
    CGP_HOUR_ALL,
    CGP_MINUTE_ALL,
    CGP_MONTH_ALL,
    CGP_SECOND_ALL,
    CGP_TZ_ALL,
    CGP_TZZ,
    CGP_YEAR_ALL,
    DATETIME_PARSE_DATAS,
    DTFS_Epoch,
    DTFS_Tz,
    DTFS_Uptime,
    DTFS_Year,
    DTFSS_ALL,
    DTFSSet,
    DTP_ALL,
    DTP_BdHMS,
    DTP_mdHMYZc,
    DTP_s,
    DTP_s3fT,
    DTP_sf,
    DUMMY_ARGS,
    DateTimePattern_str,
    DateTimeRegex_str,
    O_L,
    RP_LB,
    RP_RB,
    ymdhmsn_args,
};
use ::more_asserts::{
    assert_gt,
    assert_le,
    assert_lt,
};
use ::regex;
use ::si_trace_print::stack::stack_offset_set;
use ::si_trace_print::{
    defn,
    defo,
    defx,
};
use ::test_case::{
    test_case,
    test_matrix,
};

use crate::common::{
    FPath,
    RegexId,
};
use crate::data::datetime::{
    DateTimeL,
    DateTimeLOpt,
    FixedOffset,
    LineIndex,
    MAP_TZZ_TO_TZz,
    Result_Filter_DateTime1,
    Result_Filter_DateTime2,
    SystemTime,
    YEAR_FALLBACKDUMMY_VAL,
    YearHint,
    bytes_to_regex_to_datetime,
    datetime_from_str_workaround_Issue660,
    datetime_parse_from_str,
    dt_after_or_before,
    dt_pass_filters,
    ymdhms,
    ymdhmsm,
    ymdhmsn,
};
use crate::data::slice_contains::{
    slice_contains_12_D2,
    slice_contains_D2,
    slice_contains_D2_custom,
    slice_contains_X_2,
    slice_contains_X_2_memchr,
    slice_contains_X_2_unroll,
};
#[cfg(feature = "bench_jetscii")]
use crate::data::slice_contains::{
    slice_contains_D2_jetscii,
    slice_contains_X_2_jetscii,
};
#[cfg(feature = "bench_stringzilla")]
use crate::data::slice_contains::{
    slice_contains_D2_stringzilla,
    slice_contains_X_2_stringzilla,
};
use crate::debug::printers::buffer_to_string_noraw;
use crate::tests::common::{
    FO_0,
    FO_E10,
    FO_L,
    FO_L_STR,
    FO_M7,
    FO_M8,
    FO_P1,
    FO_W8,
    FO_Z,
};

/// does regex pattern have a year?
pub fn regex_pattern_has_year(pattern: &DateTimeRegex_str) -> bool {
    CGP_YEAR_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a month?
pub fn regex_pattern_has_month(pattern: &DateTimeRegex_str) -> bool {
    CGP_MONTH_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a day?
pub fn regex_pattern_has_day(pattern: &DateTimeRegex_str) -> bool {
    CGP_DAY_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a hour?
pub fn regex_pattern_has_hour(pattern: &DateTimeRegex_str) -> bool {
    CGP_HOUR_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a minute?
pub fn regex_pattern_has_minute(pattern: &DateTimeRegex_str) -> bool {
    CGP_MINUTE_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a second?
pub fn regex_pattern_has_second(pattern: &DateTimeRegex_str) -> bool {
    CGP_SECOND_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a fractional second?
pub fn regex_pattern_has_fractional(pattern: &DateTimeRegex_str) -> bool {
    CGP_FRACTIONAL_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a timezone?
pub fn regex_pattern_has_tz(pattern: &DateTimeRegex_str) -> bool {
    CGP_TZ_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

/// does regex pattern have a epoch?
pub fn regex_pattern_has_epoch(pattern: &DateTimeRegex_str) -> bool {
    CGP_EPOCH_ALL
        .iter()
        .any(|pat| pattern.contains(pat))
}

// chrono strftime formats https://docs.rs/chrono/latest/chrono/format/strftime/

/// does chrono strftime pattern have a year?
pub fn dt_pattern_has_year(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%Y") || pattern.contains("%y")
}

/// does chrono strftime pattern have a month?
pub fn dt_pattern_has_month(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%m") || pattern.contains("%b") || pattern.contains("%B")
    // do not use "%h"
}

/// does chrono strftime pattern have a day?
pub fn dt_pattern_has_day(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%d") || pattern.contains("%e")
}

/// does chrono strftime pattern have an hour?
pub fn dt_pattern_has_hour(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%H")
        || pattern.contains("%_H")
        || pattern.contains("%k")
        || (pattern.contains("%I") && pattern.contains("%P"))
        || (pattern.contains("%I") && pattern.contains("%p"))
        || (pattern.contains("%l") && pattern.contains("%P"))
        || (pattern.contains("%l") && pattern.contains("%p"))
}

/// does chrono strftime pattern have a minute?
pub fn dt_pattern_has_minute(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%M")
}

/// does chrono strftime pattern have a second?
pub fn dt_pattern_has_second(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%S")
}

/// does chrono strftime pattern have a fractional second?
pub fn dt_pattern_has_fractional(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%f")
}

/// does chrono strftime pattern have a timezone?
pub fn dt_pattern_has_tz(pattern: &DateTimePattern_str) -> bool {
    // %Z is not put into `pattern`
    pattern.contains("%z") || pattern.contains("%:z") || pattern.contains("%#z")
}

/// does chrono strftime pattern have the fill timezone?
pub fn dt_pattern_has_tz_fill(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%:z")
}

/// does chrono strftime pattern have a epoch?
pub fn dt_pattern_has_epoch(pattern: &DateTimePattern_str) -> bool {
    pattern.contains("%s")
}

#[test]
fn test_DTP_ALL_patterns() {
    stack_offset_set(Some(2));
    for (i, dt_format) in DTP_ALL.iter().enumerate() {
        if *dt_format == DTP_s || *dt_format == DTP_sf || *dt_format == DTP_s3fT {
            continue;
        }
        if *dt_format != DTP_BdHMS {
            assert!(dt_pattern_has_year(dt_format), "DTP_ALL[{}] missing year {:?}", i, dt_format);
        }
        assert!(dt_pattern_has_month(dt_format), "DTP_ALL[{}] missing month {:?}", i, dt_format);
        assert!(dt_pattern_has_day(dt_format), "DTP_ALL[{}] missing day {:?}", i, dt_format);
        assert!(dt_pattern_has_hour(dt_format), "DTP_ALL[{}] missing hour {:?}", i, dt_format);
        assert!(dt_pattern_has_minute(dt_format), "DTP_ALL[{}] missing minute {:?}", i, dt_format);
        if *dt_format != DTP_mdHMYZc {
            assert!(dt_pattern_has_second(dt_format), "DTP_ALL[{}] missing second {:?}", i, dt_format);
        }
        assert!(dt_pattern_has_tz(dt_format), "DTP_ALL[{}] missing timezone {:?}", i, dt_format);
    }
}

/// O(n^2) check for duplicate `DateTimePattern_str`
#[test]
fn test_DTP_ALL_duplicates() {
    stack_offset_set(Some(2));
    for i in 0..DTP_ALL.len() {
        for j in 0..DTP_ALL.len() {
            if i == j {
                continue;
            }
            assert_ne!(
                DTP_ALL[i], DTP_ALL[j],
                "duplicate DTP_ALL[{}] == DTP_ALL[{}]; {:?} == {:?}",
                i, j, DTP_ALL[i], DTP_ALL[j],
            );
        }
    }
}

/// O(n^2) check for duplicate `DTFSSet`
#[test]
fn test_DTFSS_ALL_duplicates() {
    for (i, item_i) in DTFSS_ALL.iter().enumerate() {
        for (j, item_j) in DTFSS_ALL.iter().enumerate() {
            if i == j {
                continue;
            }
            let dtfss_i = item_i.0;
            let dtfss_j = item_j.0;
            let dtfss_i_s = item_i.1;
            let dtfss_j_s = item_j.1;
            assert_ne!(
                dtfss_i, dtfss_j,
                "duplicate DTFSS_ALL[{}] == DTFSS_ALL[{}] ({} == {})",
                i, j, dtfss_i_s, dtfss_j_s,
            );
        }
    }
}

/// O(n^2) check for duplicate `DATETIME_PARSE_DATAS`
#[test]
fn test_DATETIME_PARSE_DATAS_duplicates() {
    for (i, patt_i) in DATETIME_PARSE_DATAS.iter().enumerate() {
        for (j, patt_j) in DATETIME_PARSE_DATAS.iter().enumerate() {
            if i == j {
                continue;
            }
            assert_ne!(
                patt_i.regex_pattern, patt_j.regex_pattern,
                "duplicate DATETIME_PARSE_DATAS[{}] == DATETIME_PARSE_DATAS[{}] ({:?} == {:?})",
                i, j, patt_i.regex_pattern, patt_j.regex_pattern,
            );
        }
    }
}

/// O(n^2) check for duplicate regex id in `DATETIME_PARSE_DATAS`
#[test]
fn test_DATETIME_PARSE_DATAS_regex_id_duplicates() {
    for (i, item_i) in DATETIME_PARSE_DATAS.iter().enumerate() {
        for (j, item_j) in DATETIME_PARSE_DATAS.iter().enumerate() {
            if i == j {
                continue;
            }
            let regex_id_i = item_i.regex_id;
            let regex_id_j = item_j.regex_id;
            assert_ne!(
                regex_id_i, regex_id_j,
                "duplicate regex_id DATETIME_PARSE_DATAS[{}] == DATETIME_PARSE_DATAS[{}] ({} == {})",
                i, j, regex_id_i, regex_id_j,
            );
        }
    }
}

/// test that all regexid are in sequential order
#[test]
fn test_DATETIME_PARSE_DATAS_regex_id_sequential() {
    for i in 0..(DATETIME_PARSE_DATAS.len() - 1) {
        let regex_id_i = DATETIME_PARSE_DATAS[i].regex_id;
        let regex_id_j = DATETIME_PARSE_DATAS[i + 1].regex_id;
        assert_lt!(
            regex_id_i,
            regex_id_j,
            "regex_id at DATETIME_PARSE_DATAS[{}] DATETIME_PARSE_DATAS[{}] is not sequential ({} !< {})",
            i,
            i + 1,
            regex_id_i,
            regex_id_j,
        );
    }
}

#[test_case(b"Feb 29 02:00:00", YearHint::Exact(2023), None; "reject leap day in exact non-leap year")]
#[test_case(b"Feb 29 02:00:00", YearHint::Exact(2024), Some(ymdhms(&FO_L, 2024, 2, 29, 2, 0, 0)); "retain exact leap year")]
#[test_case(b"Feb 29 02:00:00", YearHint::InferFrom(2023), Some(ymdhms(&FO_L, 2020, 2, 29, 2, 0, 0)); "infer previous leap year")]
#[test_case(b"Feb 29 02:00:00", YearHint::InferFrom(1000), Some(ymdhms(&FO_L, 996, 2, 29, 2, 0, 0)); "infer three-digit leap year")]
#[test_case(
    b"Feb 29 02:00:00",
    YearHint::InferRolloverFrom { year: 2025, after: ymdhms(&FO_L, 2024, 2, 29, 2, 0, 0) },
    None;
    "reject leap day exactly at rollover cutoff"
)]
#[test_case(
    b"Feb 29 02:00:00",
    YearHint::InferRolloverFrom { year: 2026, after: ymdhms(&FO_L, 2024, 1, 1, 0, 0, 0) },
    None;
    "rollover cannot infer a leap year two years earlier"
)]
#[test_case(b"Jun 31 02:00:00", YearHint::InferFrom(2023), None; "reject invalid date after leap year retry")]
fn test_missing_year_leap_day_hint(
    data: &[u8],
    hint: YearHint,
    expected: DateTimeLOpt,
) {
    const REGEX_ID: RegexId = 33;
    if !crate::data::datetime::regex_id_compiled(REGEX_ID) {
        eprintln!("Regex #{REGEX_ID} not compiled; skip test");
        return;
    }
    let index = DATETIME_PARSE_DATAS
        .iter()
        .position(|dtpd| dtpd.regex_id == REGEX_ID)
        .expect("compiled regex must have parse instructions");
    let actual = bytes_to_regex_to_datetime(
        data,
        &index,
        Some(hint),
        &None,
        &FO_L,
        &FO_L_STR,
        &FPath::from("test_missing_year_leap_day_hint"),
    );
    assert_eq!(actual.map(|capture| capture.dt), expected);
}

/// match the regexp built-in test cases for all entries in
/// `DATETIME_PARSE_DATAS`.
#[allow(clippy::zero_prefixed_literal)]
#[test_matrix(0..179)] // XXX: keep in sync with DATETIME_PARSE_DATAS_LEN_MAX + 1
fn test_DATETIME_PARSE_DATAS_test_cases(regex_id: RegexId) {
    stack_offset_set(Some(2));

    let (index, dtpd) = match DATETIME_PARSE_DATAS
        .iter()
        .enumerate()
        .find(|(_, dtpd)| dtpd.regex_id == regex_id)
    {
        Some(dtpd) => dtpd,
        None => {
            eprintln!("No DateTimeParseInstr found for regex_id {}", regex_id);
            return;
        }
    };

    eprintln!("Testing regex #{} DTPD declared at line {} …", dtpd.regex_id, dtpd._line_num);

    //
    // cross-check as much as possible
    //
    eprintln!("Check all variable settings …");
    // check regex_range (arbitrary minimum)
    let regpat: &DateTimeRegex_str = dtpd.regex_pattern;
    let dtfs: &DTFSSet = &dtpd.dtfs;
    assert_lt!(
        dtpd.range_regex.start,
        dtpd.range_regex.end,
        "bad range_regex start {} end {}; declared at line {}",
        dtpd.range_regex.start,
        dtpd.range_regex.end,
        dtpd._line_num
    );
    assert_le!(
        12,
        regpat.len(),
        ".regex_pattern.len() {} too short; bad built-in DateTimeParseData {:?}; declared at line {}",
        regpat.len(),
        dtpd,
        dtpd._line_num
    );
    // check dt_pattern (arbitrary minimum)
    let dtpat: &DateTimePattern_str = dtfs.pattern;
    let mut dt_pat_min: usize = 8;
    match dtfs.epoch {
        DTFS_Epoch::ms => dt_pat_min = 2,
        DTFS_Epoch::s => dt_pat_min = 2,
        DTFS_Epoch::_none => {}
    }
    match dtfs.uptime {
        DTFS_Uptime::u => dt_pat_min = 4,
        DTFS_Uptime::_none => {}
    }
    assert_le!(
        dt_pat_min,
        dtpat.len(),
        ".dt_pattern.len too short, less than {}; bad built-in dt_pattern {:?}; declared at line {}",
        dt_pat_min,
        dtpat,
        dtpd._line_num
    );
    // while the pattern could intentionally start with "^" and start past 0,
    // it is most likely a user error
    if dtpat.starts_with('^') {
        assert_eq!(
            dtpd.range_regex.start, 0,
            "Pattern user beginning of line yet range starts at {:?}, expected start at 0",
            dtpd.range_regex.start
        );
    }

    // check year
    eprintln!("Check year {:?}…", dtfs.year);
    if dtfs.has_year() {
        assert!(
            regex_pattern_has_year(regpat),
            "regex_pattern does not have year {:?} for {:?}; declared at line {}",
            regpat,
            dtfs.year,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_year(dtpat),
            "dt_pattern does not have year {:?} for {:?}; declared at line {}",
            dtpat,
            dtfs.year,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_year(regpat),
            "regex_pattern has year {:?} for {:?}; declared at line {}",
            regpat,
            dtfs.year,
            dtpd._line_num
        );
        assert!(
            !dt_pattern_has_year(dtpat) || dtfs.year == DTFS_Year::_fill,
            "dt_pattern has year {:?} for {:?}; declared at line {}",
            dtpat,
            dtfs.year,
            dtpd._line_num
        );
    }
    // check month
    eprintln!("Check month {:?}…", dtfs.month);
    if dtfs.has_month() {
        assert!(
            regex_pattern_has_month(regpat),
            "regex_pattern has no month {:?}; declared at line {}",
            regpat,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_month(dtpat),
            "dt_pattern does not have a month {:?}; declared at line {}",
            dtpat,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_month(regpat),
            "regex_pattern has month {:?} but month is {:?}; declared at line {}",
            regpat,
            dtfs.month,
            dtpd._line_num
        );
        assert!(
            !dt_pattern_has_month(dtpat),
            "dt_pattern has month {:?} but month is {:?}; declared at line {}",
            dtpat,
            dtfs.month,
            dtpd._line_num
        );
    }
    // check day
    eprintln!("Check day {:?}…", dtfs.day);
    if dtfs.has_day() {
        assert!(
            regex_pattern_has_day(regpat),
            "regex_pattern has not day {:?}; declared at line {}",
            regpat,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_day(dtpat),
            "dt_pattern does not have a day {:?}; declared at line {}",
            dtpat,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_day(regpat),
            "regex_pattern has day {:?} but day is {:?}; declared at line {}",
            regpat,
            dtfs.day,
            dtpd._line_num
        );
        assert!(
            !dt_pattern_has_day(dtpat),
            "dt_pattern has day {:?} but day is {:?}; declared at line {}",
            dtpat,
            dtfs.day,
            dtpd._line_num
        );
    }
    // check hour
    eprintln!("Check hour {:?}…", dtfs.hour);
    if dtfs.has_hour() {
        assert!(
            regex_pattern_has_hour(regpat),
            "regex_pattern has not hour {:?}; declared at line {}",
            regpat,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_hour(dtpat),
            "dt_pattern does not have a hour {:?}; declared at line {}",
            dtpat,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_hour(regpat),
            "regex_pattern has hour {:?} but hour is {:?}; declared at line {}",
            regpat,
            dtfs.hour,
            dtpd._line_num
        );
        assert!(
            !dt_pattern_has_hour(dtpat),
            "dt_pattern has hour {:?} but hour is {:?}; declared at line {}",
            dtpat,
            dtfs.hour,
            dtpd._line_num
        );
    }
    // check minute
    eprintln!("Check minute {:?}…", dtfs.minute);
    if dtfs.has_minute() {
        assert!(
            regex_pattern_has_minute(regpat),
            "regex_pattern has not minute {:?}; declared at line {}",
            regpat,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_minute(dtpat),
            "dt_pattern does not have a minute {:?}; declared at line {}",
            dtpat,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_minute(regpat),
            "regex_pattern has minute {:?} but minute is {:?}; declared at line {}",
            regpat,
            dtfs.minute,
            dtpd._line_num
        );
        assert!(
            !dt_pattern_has_minute(dtpat),
            "dt_pattern has minute {:?} but minute is {:?}; declared at line {}",
            dtpat,
            dtfs.minute,
            dtpd._line_num
        );
    }
    // check second
    eprintln!("Check second {:?}…", dtfs.second);
    let rp_ss = regex_pattern_has_second(regpat);
    let dp_ss = dt_pattern_has_second(dtpat);
    assert_eq!(
        rp_ss, dp_ss,
        "regex pattern has second {}, datetime pattern has second {}; they must agree; second {:?}, declared at line {}\n  regex pattern: {:?}\n  datetime pattern: {:?}\n",
        rp_ss, dp_ss, dtfs.second, dtpd._line_num, regpat, dtpat,
    );
    // check fractional
    eprintln!("Check fractional {:?}…", dtfs.fractional);
    let rp_ss = regex_pattern_has_fractional(regpat);
    let dp_ss = dt_pattern_has_fractional(dtpat);
    assert_eq!(
        rp_ss, dp_ss,
        "regex pattern has fractional {}, datetime pattern has fractional {}; they must agree; fractional {:?}, declared at line {}\n  regex pattern: {:?}\n  datetime pattern: {:?}\n",
        rp_ss, dp_ss, dtfs.fractional, dtpd._line_num, regpat, dtpat,
    );
    // check timezone
    eprintln!("Check timezone {:?}…", dtfs.tz);
    if dtfs.has_tz() {
        assert!(
            regex_pattern_has_tz(regpat),
            "regex_pattern has not timezone {:?} but tz is {:?}; declared at line {}",
            regpat,
            dtfs.tz,
            dtpd._line_num
        );
        assert!(
            dt_pattern_has_tz(dtpat),
            "dt_pattern has not timezone {:?} but tz is {:?}; declared at line {}",
            dtpat,
            dtfs.tz,
            dtpd._line_num
        );
    } else {
        assert!(
            !regex_pattern_has_tz(regpat),
            "regex_pattern has timezone {:?} but tz is {:?}; declared at line {}",
            regpat,
            dtfs.tz,
            dtpd._line_num
        );
        if dtfs.tz == DTFS_Tz::_fill {
            assert!(
                dt_pattern_has_tz_fill(dtpat),
                "dt_pattern does not have fill timezone {:?} for tz {:?}; declared at line {}",
                dtpat,
                dtfs.tz,
                dtpd._line_num
            );
        } else {
            assert!(
                !dt_pattern_has_tz_fill(dtpat),
                "dt_pattern has fill timezone {:?} for tz {:?}; declared at line {}",
                dtpat,
                dtfs.tz,
                dtpd._line_num
            );
        }
    }
    // check epoch and uptime
    eprintln!("Check epoch {:?}…", dtfs.epoch);
    let rp_ss = regex_pattern_has_epoch(regpat);
    let dp_ss = dt_pattern_has_epoch(dtpat);
    if !dtfs.has_uptime() {
        assert_eq!(
            rp_ss, dp_ss,
            "regex_pattern has epoch {}, datetime pattern has epoch {}; they must agree; declared at line {}\n  regex pattern: {:?}\n  dt_pattern {:?}\n",
            rp_ss, dp_ss, dtpd._line_num, regpat, dtpat,
        );
    } else {
        assert!(
            !rp_ss,
            "regex_pattern has epoch {:?} but dtfs has uptime {:?}; declared at line {}",
            regpat, dtfs.uptime, dtpd._line_num
        );
        assert!(
            dp_ss,
            "dt_pattern has epoch {:?} but dtfs has uptime {:?}; declared at line {}",
            dtpat, dtfs.uptime, dtpd._line_num
        );
    }
    // check test data
    assert_gt!(dtpd._test_cases.len(), 0, "No test data for dtpd declared at line {}", dtpd._line_num);
    for test_case_ in dtpd._test_cases {
        assert_lt!(
            test_case_.0,
            test_case_.1,
            "Bad test_case indexes {} {} for dtpd declared at line {}",
            test_case_.0,
            test_case_.1,
            dtpd._line_num
        );
    }
    // check cgn_first
    assert!(
        regpat.contains(dtpd.cgn_first),
        "cgn_first {:?} but not contained in regex {:?}; declared at line {}",
        dtpd.cgn_first,
        regpat,
        dtpd._line_num
    );
    assert!(
        CGN_ALL
            .iter()
            .any(|x| x == &dtpd.cgn_first),
        "cgn_first {:?} not in CGN_ALL {:?}; declared at line {}",
        dtpd.cgn_first,
        CGN_ALL,
        dtpd._line_num
    );
    let mut cgn_first_i: usize = usize::MAX;
    let mut cgn_first_s: &str = "";
    for cgn in CGN_ALL.iter() {
        let mut cgn_full = String::from('<');
        cgn_full.push_str(cgn);
        cgn_full.push('>');
        if let Some(i) = regpat.find(cgn_full.as_str()) {
            if i < cgn_first_i {
                cgn_first_s = cgn;
                cgn_first_i = i;
            }
            eprintln!();
        }
    }
    assert_eq!(
        cgn_first_s, dtpd.cgn_first,
        "cgn_first is {:?}, but analysis of the regexp found the first capture named group {:?}; declared at line {}",
        dtpd.cgn_first, cgn_first_s, dtpd._line_num
    );
    // check cgn_last
    assert!(
        regpat.contains(dtpd.cgn_last),
        "cgn_last {:?} but not contained in regex {:?}; declared at line {}",
        dtpd.cgn_last,
        regpat,
        dtpd._line_num
    );
    assert!(
        CGN_ALL
            .iter()
            .any(|x| x == &dtpd.cgn_last),
        "cgn_last {:?} not in CGN_ALL {:?}; declared at line {}",
        dtpd.cgn_last,
        CGN_ALL,
        dtpd._line_num
    );
    let mut cgn_last_i: usize = 0;
    let mut cgn_last_s: &str = "";
    for cgn in CGN_ALL.iter() {
        let mut cgn_full = String::from('<');
        cgn_full.push_str(cgn);
        cgn_full.push('>');
        if let Some(i) = regpat.find(cgn_full.as_str()) {
            if i > cgn_last_i {
                cgn_last_s = cgn;
                cgn_last_i = i;
            }
        }
    }
    assert_eq!(
        cgn_last_s, dtpd.cgn_last,
        "cgn_last is {:?}, but analysis of the regexp found the last capture named group {:?}; declared at line {}",
        dtpd.cgn_last, cgn_last_s, dtpd._line_num
    );

    // check left-brackets and right-brackets are equally present and on correct sides
    if let Some(lb_i) = regpat.find(RP_LB) {
        let rb_i = match regpat.find(RP_RB) {
            Some(i) => i,
            None => {
                panic!("regex pattern has RP_LB at {} but no RP_RB found; declared at line {}", lb_i, dtpd._line_num);
            }
        };
        assert_lt!(
            lb_i,
            rb_i,
            "regex pattern has RP_LB (left bracket) at {}, RP_RB (right bracket) at {}; declared at line {}",
            lb_i,
            rb_i,
            dtpd._line_num
        );
    }
    if regpat.find(RP_RB).is_some() && regpat.find(RP_LB).is_none() {
        panic!(
            "regex pattern has RP_RB (right bracket) no RP_LB (left bracket) found; declared at line {}",
            dtpd._line_num
        );
    }

    //
    // regex matching tests
    //
    eprintln!("Test Regex self-tests regex #{} …", dtpd.regex_id);
    eprintln!("  Regex Pattern         : {:?}", dtpd.regex_pattern);
    let r_noraw = buffer_to_string_noraw(dtpd.regex_pattern.as_bytes());
    eprintln!("  Regex Pattern (no raw): {}", r_noraw);
    eprintln!("  DateTime Pattern  : {:?}", dtpd.dtfs.pattern);
    let dummy_fpath: FPath = FPath::from("test_DATETIME_PARSE_DATAS_test_cases");
    for (i, test_case_) in dtpd
        ._test_cases
        .iter()
        .enumerate()
    {
        eprintln!("  Test Data[{i:3}] all?      : {:?}", test_case_);
        let test_case_s: String = buffer_to_string_noraw(test_case_.3);
        eprintln!("  Test Data[{i:3}]           : ({})", test_case_s);
        let test_case_str: &str = unsafe { str::from_utf8_unchecked(test_case_.3) };
        eprintln!("  Test Data[{i:3}]           : ({})", test_case_str);
        let data = test_case_.3.as_bytes();
        let slice_a: usize = std::cmp::min(dtpd.range_regex.start, data.len());
        let slice_b: usize = std::cmp::min(dtpd.range_regex.end, data.len());
        let slice_ = &data[slice_a..slice_b];
        eprintln!(
            "  Test Data slice [{:2},{:4}]: {:?}",
            dtpd.range_regex.start,
            dtpd.range_regex.end,
            slice_.as_bstr()
        );
        let dta: LineIndex = test_case_.0;
        let dtb: LineIndex = test_case_.1;
        assert_lt!(dta, dtb, "bad indexes");
        eprintln!("  Test Data expect[{:2},{:2}]  : {:?}", dta, dtb, &data[dta..dtb].as_bstr());
        let year_hint = (!dtpd.dtfs.has_year()).then_some(YearHint::Exact(YEAR_FALLBACKDUMMY_VAL));
        let uptime_zero_opt: Option<SystemTime> = if dtpd.dtfs.has_uptime() { Some(UNIX_EPOCH) } else { None };
        let s = buffer_to_string_noraw(data);
        match bytes_to_regex_to_datetime(
            slice_,
            &index,
            year_hint,
            &uptime_zero_opt,
            &FO_L,
            &FO_L_STR,
            #[cfg(any(debug_assertions, test))]
            &dummy_fpath,
        ) {
            Some(capdata) => {
                eprintln!(
                    "Passed regex #{} dtpd declared at line {} result {:?}, test data {:?}",
                    dtpd.regex_id, dtpd._line_num, capdata, s
                );
                let a: LineIndex = capdata.beg_end.start;
                let b: LineIndex = capdata.beg_end.end;
                assert_lt!(a, b, "regex #{} bad a {} b {}", dtpd.regex_id, a, b);
                // verify indexes returned by the regex
                let s_a_b = buffer_to_string_noraw(data[a..b].as_bstr());
                let s_dta_dtb = buffer_to_string_noraw(data[dta..dtb].as_bstr());
                assert_eq!(
                    (dta, dtb),
                    (a, b),
                    "For regex #{} dtpd at line {:?}, test input index {i}, unexpected index returned\n  test data \"{}\"\n  expect {:?} {:?}\n  actual {:?} {:?}\n",
                    dtpd.regex_id,
                    dtpd._line_num,
                    s,
                    (dta, dtb),
                    s_dta_dtb,
                    (a, b),
                    s_a_b,
                );
                let ymdhmsn_args_: ymdhmsn_args = test_case_.2;
                if ymdhmsn_args_ != DUMMY_ARGS {
                    // verify datetime processed
                    let fo: FixedOffset = match ymdhmsn_args_.0 {
                        O_L => *FO_L,
                        val if val < 0 => FixedOffset::west_opt(-val).unwrap(),
                        val if val >= 0 => FixedOffset::east_opt(val).unwrap(),
                        val => panic!("bad offset value {:?}", val),
                    };
                    let dt: DateTimeL = ymdhmsn(
                        &fo,
                        ymdhmsn_args_.1,
                        ymdhmsn_args_.2,
                        ymdhmsn_args_.3,
                        ymdhmsn_args_.4,
                        ymdhmsn_args_.5,
                        ymdhmsn_args_.6,
                        ymdhmsn_args_.7,
                    );
                    assert_eq!(
                        dt, capdata.dt,
                        "For regex #{} dtpd at line {:?}, test input index {i}, unexpected datetime returned\n  test data {:?}\n  expect {:?}\n  actual {:?}\n",
                        dtpd.regex_id, dtpd._line_num, s, dt, capdata.dt,
                    );
                }
            }
            None => {
                panic!(
                    "Failed regex #{} dtpd declared at line {}, test input index {i}\ntest data {:?}\nregex \"{}\"",
                    dtpd.regex_id, dtpd._line_num, s, dtpd.regex_pattern
                );
            }
        }
    }
}

#[test]
/// check of structures containing timezone names and timezone values
fn test_Map_TZ_names() {
    let regex = regex::Regex::new(CGP_TZZ).unwrap();
    // tz_name example "PST" or "pst"
    // tz_val example "-07:00"
    for (tz_name, tz_val) in MAP_TZZ_TO_TZz.entries() {
        let tz_name_u = tz_name.to_ascii_uppercase();
        let tz_name_l = tz_name.to_ascii_lowercase();
        assert!(
            tz_name == &tz_name_u.as_str() || tz_name == &tz_name_l.as_str(),
            "Bad timezone name {:?} not all uppercase or all lowercase",
            tz_name
        );
        assert!(
            MAP_TZZ_TO_TZz.contains_key(&tz_name_u),
            "Key {:?} as uppercase {:?} not found in MAP_TZZ_TO_TZz",
            tz_name,
            tz_name_u
        );
        assert!(
            MAP_TZZ_TO_TZz.contains_key(&tz_name_l),
            "Key {:?} as lowercase {:?} not found in MAP_TZZ_TO_TZz",
            tz_name,
            tz_name_l
        );
        assert!(regex.is_match(tz_name), "Key {:?} from MAP_TZZ_TO_TZz not matched by CGP_TZZ Regex", tz_name);
        let captures = regex
            .captures(tz_name)
            .unwrap();
        assert_eq!(captures.len(), 2, "CGP_TZZ Regex captured {:?} != 2 expected", captures.len());
        let tz_name_captured = captures
            .get(1)
            .unwrap()
            .as_str();
        assert_eq!(
            &tz_name_captured, tz_name,
            "CGP_TZZ Regex captured {:?} != {:?} expected",
            tz_name_captured, tz_name
        );
        assert!(CGP_TZZ.contains(tz_name), "CGP_TZZ does not contain name {:?} from MAP_TZZ_TO_TZz", tz_name);
        if !tz_val.is_empty() {
            assert_eq!(
                tz_val.len(),
                6,
                "Bad timezone value {:?} length {:?} for entry {:?}",
                tz_val,
                tz_val.len(),
                tz_name
            );
            assert!(
                "+-".contains(tz_val.chars().nth(0).unwrap()),
                "Bad timezone value starts_with {:?} for entry {:?}",
                tz_val,
                tz_name
            );
            assert!(
                "01".contains(tz_val.chars().nth(1).unwrap()),
                "Bad timezone value {:?} for entry {:?}",
                tz_val,
                tz_name
            );
            assert!(
                "0123456789".contains(tz_val.chars().nth(2).unwrap()),
                "Bad timezone value {:?} for entry {:?}",
                tz_val,
                tz_name
            );
            assert!(
                ":".contains(tz_val.chars().nth(3).unwrap()),
                "Bad timezone value {:?} for entry {:?}",
                tz_val,
                tz_name
            );
            assert!(
                tz_val.ends_with(":00") || tz_val.ends_with(":30") || tz_val.ends_with(":45"),
                "Bad timezone value ends_with {:?} for entry {:?}",
                tz_val,
                tz_name
            );
            assert!(tz_val.contains(':'), "Bad timezone value {:?} not contains ':' for entry {:?}", tz_val, tz_name);
        } else {
            // empty value means the name is ambiguous
            let tz_val_u = MAP_TZZ_TO_TZz
                .get(&tz_name_u.as_str())
                .unwrap();
            let tz_val_l = MAP_TZZ_TO_TZz
                .get(&tz_name_l.as_str())
                .unwrap();
            assert!(
                tz_val_u.is_empty(),
                "Ambiguous timezone name {:?} has uppercase version {:?} that is not empty {:?}",
                tz_name,
                tz_name_u,
                tz_val_u
            );
            assert!(
                tz_val_l.is_empty(),
                "Ambiguous timezone name {:?} has lowercase version {:?} that is not empty {:?}",
                tz_name,
                tz_name_l,
                tz_val_l
            );
        }
    }
    let start = CGP_TZZ.find('>');
    assert!(start.is_some(), "CGP_TZZ does not contain start '>'");
    let end = CGP_TZZ.find(')');
    assert!(end.is_some(), "CGP_TZZ does not contain end ')'");
    for val in CGP_TZZ[start.unwrap() + 1..end.unwrap()].split('|') {
        assert!(MAP_TZZ_TO_TZz.contains_key(val), "Substring {:?} from regex CGP_TZZ not found in MAP_TZZ_TO_TZz", val);
    }
}

#[test_case(
    "20000101T000000", "%Y%m%dT%H%M%S", false, &FO_Z,
    Some(ymdhms(&FO_Z, 2000, 1, 1, 0, 0, 0));
    "20000101T000000 %Y%m%dT%H%M%S no_tz"
)]
#[test_case(
    "20000101T000000 ", "%Y%m%dT%H%M%S", false, &FO_Z, None;
    "20000101T000000  %Y%m%dT%H%M%S no_tz (extra space data)"
)]
#[test_case(
    "20000101T000000", "%Y%m%dT%H%M%S ", false, &FO_Z, None;
    "20000101T000000 %Y%m%dT%H%M%S  no_tz (extra space pattern)"
)]
#[test_case(
    "20000101T000000,123", "%Y%m%dT%H%M%S,%3f", false, &FO_Z,
    Some(ymdhmsm(&FO_Z, 2000, 1, 1, 0, 0, 0, 123000));
    "20000101T000000,123 %Y%m%dT%H%M%S,%3f no_tz"
)]
#[test_case(
    "20000101T000000,123 -0800", "%Y%m%dT%H%M%S,%3f %:z", true, &FO_W8,
    Some(ymdhmsm(&FO_W8, 2000, 1, 1, 0, 0, 0, 123000));
    "20000101T000000,123 -0800 %Y%m%dT%H%M%S,%3f %:z has_tz"
)]
#[test_case(
    "20000101T000000,123 +1000", "%Y%m%dT%H%M%S,%3f %:z", true, &FO_E10,
    Some(ymdhmsm(&FO_E10, 2000, 1, 1, 0, 0, 0, 123000));
    "20000101T000000,123 +1000 %Y%m%dT%H%M%S,%3f %:z has_tz"
)]
#[test_case(
    "20000101T000000,123 +1000", "%Y%m%dT%H%M%S,%f %:z", true, &FO_E10,
    Some(ymdhmsn(&FO_E10, 2000, 1, 1, 0, 0, 0, 123));
    "20000101T000000,123 +1000 %Y%m%dT%H%M%S,%f %:z has_tz"
)]
#[test_case(
    "20000101T000000 +1000 ", "%Y%m%dT%H%M%S %:z", true, &FO_E10, None;
    "20000101T000000 +1000  %Y%m%dT%H%M%S %:z has_tz (extra space data)"
)]
#[test_case(
    "20000101T000000 +1000", " %Y%m%dT%H%M%S %:z", true, &FO_E10, None;
    "20000101T000000 +1000  %Y%m%dT%H%M%S %:z has_tz (extra space pattern)"
)]
#[test_case(
    "20000101T000000,123", "%Y%m%dT%H%M%S,%3f %:z", true, &FO_E10, None;
    "20000101T000000,123 %Y%m%dT%H%M%S,%3f %:z has_tz (None)"
)]
#[test_case(
    "20000101T000000,123", "%Y%m%dT%H%M%S,%3f %:z", false, &FO_E10, None;
    "20000101T000000,123 %Y%m%dT%H%M%S,%3f %:z no_tz (None)"
)]
fn test_datetime_parse_from_str(
    data: &str,
    pattern: &str,
    has_tz: bool,
    tz_offset: &FixedOffset,
    expect_dt: Option<DateTimeL>,
) {
    match datetime_parse_from_str(data, pattern, has_tz, tz_offset) {
        Some(dt) => {
            assert!(expect_dt.is_some(), "\nExpected None\nReceived {:?}\n", expect_dt);
            let e_dt = expect_dt.unwrap();
            assert_eq!(dt, e_dt, "\nExpected {:?}\nReceived {:?}\n", e_dt, dt);
        }
        None => {
            assert!(expect_dt.is_none(), "\nExpected {:?}\nReceived None\n", expect_dt);
        }
    }
}

#[test]
fn test_datetime_from_str_workaround_Issue660() {
    assert!(datetime_from_str_workaround_Issue660("", ""));
    assert!(datetime_from_str_workaround_Issue660("a", ""));
    assert!(datetime_from_str_workaround_Issue660("", "a"));
    assert!(!datetime_from_str_workaround_Issue660(" ", ""));
    assert!(!datetime_from_str_workaround_Issue660("", " "));
    assert!(datetime_from_str_workaround_Issue660(" ", " "));
    assert!(datetime_from_str_workaround_Issue660(" a", " a"));
    assert!(!datetime_from_str_workaround_Issue660(" a", "  a"));
    assert!(!datetime_from_str_workaround_Issue660("  a", " a"));
    assert!(!datetime_from_str_workaround_Issue660("  a", "   a"));
    assert!(!datetime_from_str_workaround_Issue660("a", "   a"));
    assert!(!datetime_from_str_workaround_Issue660("  a", "a"));
    assert!(datetime_from_str_workaround_Issue660("a ", "a "));
    assert!(datetime_from_str_workaround_Issue660("a  ", "a  "));
    assert!(datetime_from_str_workaround_Issue660(" a ", " a "));
    assert!(datetime_from_str_workaround_Issue660(" a  ", " a  "));
    assert!(datetime_from_str_workaround_Issue660("   a  ", "   a  "));
    assert!(datetime_from_str_workaround_Issue660("   a  ", "   a  "));
    assert!(!datetime_from_str_workaround_Issue660("   a  ", "   a   "));
    assert!(!datetime_from_str_workaround_Issue660("   a   ", "   a  "));
    assert!(!datetime_from_str_workaround_Issue660("   a   ", " a  "));
    assert!(!datetime_from_str_workaround_Issue660("a   ", " a  "));

    assert!(!datetime_from_str_workaround_Issue660(" \t", " "));
    assert!(!datetime_from_str_workaround_Issue660(" ", "\t "));
    assert!(datetime_from_str_workaround_Issue660(" \t", "\t "));
    assert!(!datetime_from_str_workaround_Issue660("\t ", "\t a\t"));

    assert!(datetime_from_str_workaround_Issue660(" \n\t", " \n\t"));
    assert!(datetime_from_str_workaround_Issue660(" \n\t", " \t\n"));
    assert!(datetime_from_str_workaround_Issue660(" \n\ta", " \t\n"));
    assert!(datetime_from_str_workaround_Issue660(" \n\t", " \t\na"));
    assert!(datetime_from_str_workaround_Issue660(" \n", " \n"));
    assert!(datetime_from_str_workaround_Issue660(" \n", "\n "));
    assert!(datetime_from_str_workaround_Issue660(" \n", "\r "));
    assert!(datetime_from_str_workaround_Issue660(" \n", " \n"));
    assert!(!datetime_from_str_workaround_Issue660("\t a", "\t a\t\n"));
    assert!(!datetime_from_str_workaround_Issue660("\t\n a\n", "\t\n a\t\n"));
}

/// FixedOffset to FixedOffset==0 (UTC)
/// testing helper
fn fo_to_fo0(dt_opt: &DateTimeLOpt) -> DateTimeLOpt {
    #[allow(clippy::manual_map)]
    match dt_opt {
        Some(dt) => Some(dt.with_timezone(&FO_0)),
        None => None,
    }
}

/// basic test of `SyslineReader.sysline_pass_filters`
#[rustfmt::skip]
#[allow(non_snake_case)]
#[test]
fn test_dt_pass_filters_fixedoffset2() {
    defn!();

    fn DTL(s: &str) -> DateTimeL {
        let tzo = FixedOffset::west_opt(3600 * 2).unwrap();
        datetime_parse_from_str(s, "%Y%m%dT%H%M%S", false, &tzo).unwrap()
    }

    for (da, dt, db, exp_result) in [
        (
            Some(DTL("20000101T010105")),
            DTL("20000101T010106"),
            Some(DTL("20000101T010107")),
            Result_Filter_DateTime2::InRange,
        ),
        (
            Some(DTL("20000101T010107")),
            DTL("20000101T010106"),
            Some(DTL("20000101T010108")),
            Result_Filter_DateTime2::BeforeRange,
        ),
        (
            Some(DTL("20000101T010101")),
            DTL("20000101T010106"),
            Some(DTL("20000101T010102")),
            Result_Filter_DateTime2::AfterRange,
        ),
        (
            Some(DTL("20000101T010101")),
            DTL("20000101T010106"),
            None,
            Result_Filter_DateTime2::InRange
        ),
        (
            Some(DTL("20000101T010102")),
            DTL("20000101T010101"),
            None,
            Result_Filter_DateTime2::BeforeRange,
        ),
        (
            Some(DTL("20000101T010101")),
            DTL("20000101T010101"),
            None,
            Result_Filter_DateTime2::InRange
        ),
        (
            None,
            DTL("20000101T010101"),
            Some(DTL("20000101T010106")),
            Result_Filter_DateTime2::InRange
        ),
        (
            None,
            DTL("20000101T010101"),
            Some(DTL("20000101T010100")),
            Result_Filter_DateTime2::AfterRange,
        ),
        (
            None,
            DTL("20000101T010101"),
            Some(DTL("20000101T010101")),
            Result_Filter_DateTime2::InRange
        ),
    ] {
        let result = dt_pass_filters(&dt, &da, &db);
        assert_eq!(exp_result, result,
            "Expected {:?} Got {:?} for {:?} among dt_pass_filters({:?}, {:?})",
            exp_result, result, dt, da, db);
        defo!("dt_pass_filters(\n\t{:?},\n\t{:?},\n\t{:?}\n)\nreturned expected {:?}", dt, da, db, result);
    }
    defx!();
}

#[rustfmt::skip]
#[allow(non_snake_case)]
#[test]
fn test_dt_pass_filters_z() {
    defn!();

    fn DTLz(s: &str) -> DateTimeL {
        let tz_dummy = FO_0;
        datetime_parse_from_str(s, "%Y%m%dT%H%M%S%z", true, &tz_dummy).unwrap()
    }

    for (da, dt, db, exp_result) in [
        (   // same TZ
            Some(DTLz("20000101T010105-0100")),
            DTLz("20000101T010106-0100"),
            Some(DTLz("20000101T010107-0100")),
            Result_Filter_DateTime2::InRange,
        ),
        (   // differing TZ
            Some(DTLz("20000101T020115+0200")),
            DTLz("20000101T010116+0100"),
            Some(DTLz("20000101T030117+0300")),
            Result_Filter_DateTime2::InRange,
        ),
        (   // same TZ
            Some(DTLz("20000101T010107-0200")),
            DTLz("20000101T010106-0200"),
            Some(DTLz("20000101T010108-0200")),
            Result_Filter_DateTime2::BeforeRange,
        ),
        (   // differing TZ
            Some(DTLz("20000101T010117+0100")),
            DTLz("20000101T020116+0200"),
            Some(DTLz("20000101T030118+0300")),
            Result_Filter_DateTime2::BeforeRange,
        ),
        (   // same TZ
            Some(DTLz("20000101T010101-0300")),
            DTLz("20000101T010106-0300"),
            Some(DTLz("20000101T010102-0300")),
            Result_Filter_DateTime2::AfterRange,
        ),
        (   // same TZ
            Some(DTLz("20000101T010101-0400")),
            DTLz("20000101T010106-0400"),
            None,
            Result_Filter_DateTime2::InRange
        ),
        (   // differing TZ
            Some(DTLz("20000101T030101+0300")),
            DTLz("20000101T010106-0100"),
            None,
            Result_Filter_DateTime2::InRange
        ),
        (   // same TZ
            Some(DTLz("20000101T010102-0500")),
            DTLz("20000101T010101-0500"),
            None,
            Result_Filter_DateTime2::BeforeRange,
        ),
        (   // differing TZ
            Some(DTLz("20000101T113102+0900")),
            DTLz("20000101T011101-0000"),
            None,
            Result_Filter_DateTime2::BeforeRange,
        ),
        (   // same TZ
            Some(DTLz("20000101T010101-0600")),
            DTLz("20000101T010101-0600"),
            None,
            Result_Filter_DateTime2::InRange
        ),
        (   // same TZ
            None,
            DTLz("20000101T010101-0700"),
            Some(DTLz("20000101T010106-0700")),
            Result_Filter_DateTime2::InRange
        ),
        (   // same TZ
            None,
            DTLz("20000101T010101-0800"),
            Some(DTLz("20000101T010100-0800")),
            Result_Filter_DateTime2::AfterRange,
        ),
        (   // same TZ
            None,
            DTLz("20000101T010101-0900"),
            Some(DTLz("20000101T010101-0900")),
            Result_Filter_DateTime2::InRange
        ),
    ] {
        let result = dt_pass_filters(&dt, &da, &db);
        // assert error message includes UTC datetimes for easier grok
        let dt0 = fo_to_fo0(&Some(dt)).unwrap();
        let da0 = fo_to_fo0(&da);
        let db0 = fo_to_fo0(&db);
        assert_eq!(exp_result, result, "
Expected {:?}
Got      {:?}
For                  {:?}
dt_pass_filters({:?}, {:?})
For                  {:?}
dt_pass_filters({:?}, {:?})
", exp_result, result, dt, da, db, dt0, da0, db0);
        defo!("dt_pass_filters(\n\t{:?},\n\t{:?},\n\t{:?}\n)\nreturned expected {:?}", dt, da, db, result);
    }
    defx!();
}

/// basic test of `SyslineReader.dt_after_or_before`
#[allow(non_snake_case)]
#[test]
fn test_dt_after_or_before() {
    defn!();

    fn DTL(s: &str) -> DateTimeL {
        let tz_offset = FO_M8;
        datetime_parse_from_str(s, "%Y%m%dT%H%M%S", false, &tz_offset).unwrap()
    }

    fn DTLz(
        s: &str,
        tz_offset: &FixedOffset,
    ) -> DateTimeL {
        datetime_parse_from_str(s, "%Y%m%dT%H%M%S%z", true, tz_offset).unwrap()
    }

    for (dt, da, exp_result) in [
        (DTL("20000101T010106"), None, Result_Filter_DateTime1::Pass),
        (DTL("20000101T010101"), Some(DTL("20000101T010103")), Result_Filter_DateTime1::OccursBefore),
        (DTL("20000101T010100"), Some(DTL("20000101T010100")), Result_Filter_DateTime1::OccursAtOrAfter),
        (DTL("20000101T010109"), Some(DTL("20000101T010108")), Result_Filter_DateTime1::OccursAtOrAfter),
        (DTLz("20000101T010106+0100", &FO_P1), None, Result_Filter_DateTime1::Pass),
        (
            DTLz("20000101T010101+0100", &FO_P1),
            Some(DTLz("20000101T010103-0700", &FO_M7)),
            Result_Filter_DateTime1::OccursBefore,
        ),
    ] {
        let result = dt_after_or_before(&dt, &da);
        assert_eq!(exp_result, result, "Expected {:?} Got {:?} for ({:?}, {:?})", exp_result, result, dt, da);
        defo!("dt_after_or_before(\n\t{:?},\n\t{:?}\n)\nreturned expected {:?}", dt, da, result);
    }
    defx!();
}

#[test_case(b"", b"xy", false)]
#[test_case(b"a", b"xy", false)]
#[test_case(b"x", b"xy", true)]
#[test_case(b"y", b"xy", true)]
#[test_case(b"ab", b"xy", false)]
#[test_case(b"ax", b"xx", true)]
#[test_case(b"xx", b"xx", true)]
#[test_case(b"ax", b"xy", true)]
#[test_case(b"xa", b"xy", true)]
#[test_case(b"ay", b"xy", true)]
#[test_case(b"ya", b"xy", true)]
#[test_case(b"xy", b"xy", true)]
#[test_case(b"yx", b"xy", true)]
#[test_case(b"abc", b"xy", false)]
#[test_case(b"xbc", b"xy", true)]
#[test_case(b"axc", b"xy", true)]
#[test_case(b"abx", b"xy", true)]
#[test_case(b"ybc", b"xy", true)]
#[test_case(b"ayc", b"xy", true)]
#[test_case(b"aby", b"xy", true)]
#[test_case(b"abcd", b"xy", false)]
#[test_case(b"xbcd", b"xy", true)]
#[test_case(b"axcd", b"xy", true)]
#[test_case(b"abxd", b"xy", true)]
#[test_case(b"abcx", b"xy", true)]
#[test_case(b"ybcd", b"xy", true)]
#[test_case(b"aycd", b"xy", true)]
#[test_case(b"abyd", b"xy", true)]
#[test_case(b"abcy", b"xy", true)]
#[test_case(b"abcy", b"yy", true)]
#[test_case(b"abcde", b"xy", false)]
#[test_case(b"xbcde", b"xy", true)]
#[test_case(b"axcde", b"xy", true)]
#[test_case(b"abxde", b"xy", true)]
#[test_case(b"abcxe", b"xy", true)]
#[test_case(b"abcdx", b"xy", true)]
#[test_case(b"abcdef", b"xy", false)]
#[test_case(b"xbcdef", b"xy", true)]
#[test_case(b"axcdef", b"xy", true)]
#[test_case(b"abxdef", b"xy", true)]
#[test_case(b"abcxef", b"xy", true)]
#[test_case(b"abcdxf", b"xy", true)]
#[test_case(b"abcdex", b"xy", true)]
#[test_case(b"ybcde", b"xy", true)]
#[test_case(b"aycde", b"xy", true)]
#[test_case(b"abyde", b"xy", true)]
#[test_case(b"abcye", b"xy", true)]
#[test_case(b"abcdy", b"xy", true)]
#[test_case(b"ybcdef", b"xy", true)]
#[test_case(b"aycdef", b"xy", true)]
#[test_case(b"abydef", b"xy", true)]
#[test_case(b"abcyef", b"xy", true)]
#[test_case(b"abcdyf", b"xy", true)]
#[test_case(b"abcdey", b"xy", true)]
#[test_case(
    b"abcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrst",
    b"12",
    false
)]
#[test_case(
    b"1bcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrst",
    b"12",
    true
)]
#[test_case(
    b"2bcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrst",
    b"12",
    true
)]
#[test_case(
    b"abcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrs1",
    b"12",
    true
)]
#[test_case(
    b"abcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrstabcdefghijklmnopqrs2",
    b"12",
    true
)]
fn test_slice_contains_X_2(
    data: &[u8],
    search: &[u8; 2],
    expect: bool,
) {
    eprintln!("test_slice_contains_X_2({:?}, {:?})", data.as_bstr(), search);
    let actual = slice_contains_X_2_unroll(data, search);
    assert_eq!(expect, actual, "slice_contains_X_2_unroll");
    #[cfg(feature = "bench_jetscii")]
    {
        let actual = slice_contains_X_2_jetscii(data, search);
        assert_eq!(expect, actual, "slice_contains_X_2_jetscii");
    }
    {
        let actual = slice_contains_X_2_memchr(data, search);
        assert_eq!(expect, actual, "slice_contains_X_2_memchr");
    }
    #[cfg(feature = "bench_stringzilla")]
    {
        let actual = slice_contains_X_2_stringzilla(data, search);
        assert_eq!(expect, actual, "slice_contains_X_2_stringzilla");
    }
    let actual = slice_contains_X_2(data, search);
    assert_eq!(expect, actual, "slice_contains_X_2");
}

#[test_case(b"", false)]
#[test_case(b"a", false)]
#[test_case(b"ab", false)]
#[test_case(b"abc", false)]
#[test_case(b"abcd", false)]
#[test_case(b"1", false)]
#[test_case(b"1a", false)]
#[test_case(b"a1", false)]
#[test_case(b"1bc", false)]
#[test_case(b"a1c", false)]
#[test_case(b"ab1", false)]
#[test_case(b"1bcd", false)]
#[test_case(b"a1cd", false)]
#[test_case(b"ab1d", false)]
#[test_case(b"abc1", false)]
#[test_case(b"12", true)]
#[test_case(b"12c", true)]
#[test_case(b"a12", true)]
#[test_case(b"1a2", false)]
#[test_case(b"12cd", true)]
#[test_case(b"a12d", true)]
#[test_case(b"ab12", true)]
#[test_case(b"1b2d", false)]
#[test_case(b"1bc2", false)]
#[test_case(b"a1c2", false)]
fn test_slice_contains_D2(
    data: &[u8],
    expect: bool,
) {
    eprintln!("test_slice_contains_D2(data={:?}, expect={:?})", data.as_bstr(), expect);
    let actual = slice_contains_D2_custom(data);
    assert_eq!(expect, actual, "slice_contains_D2_custom");
    #[cfg(feature = "bench_jetscii")]
    {
        let actual = slice_contains_D2_jetscii(data);
        assert_eq!(expect, actual, "slice_contains_D2_jetscii");
    }
    #[cfg(feature = "bench_stringzilla")]
    {
        let actual = slice_contains_D2_stringzilla(data);
        assert_eq!(expect, actual, "slice_contains_D2_stringzilla");
    }
    let actual = slice_contains_D2(data);
    assert_eq!(expect, actual, "slice_contains_D2");
}

#[test_case(b"", false)]
#[test_case(b"a", false)]
#[test_case(b"1", true)]
#[test_case(b"3", false)]
#[test_case(b"ab", false)]
#[test_case(b"3a", false)]
#[test_case(b"a3", false)]
#[test_case(b"1a", true)]
#[test_case(b"a2", true)]
#[test_case(b"12", true)]
#[test_case(b"34", true)]
#[test_case(b"abc", false)]
#[test_case(b"3bc", false)]
#[test_case(b"a3c", false)]
#[test_case(b"ab3", false)]
#[test_case(b"2bc", true)]
#[test_case(b"a2c", true)]
#[test_case(b"ab2", true)]
#[test_case(b"12c", true)]
#[test_case(b"a12", true)]
#[test_case(b"1a2", true)]
#[test_case(b"34c", true)]
#[test_case(b"a34", true)]
#[test_case(b"3a4", false)]
#[test_case(b"abcd", false)]
#[test_case(b"3bcd", false)]
#[test_case(b"a3cd", false)]
#[test_case(b"ab3d", false)]
#[test_case(b"abc3", false)]
#[test_case(b"1bcd", true)]
#[test_case(b"a1cd", true)]
#[test_case(b"ab1d", true)]
#[test_case(b"abc1", true)]
#[test_case(b"12cd", true)]
#[test_case(b"a12d", true)]
#[test_case(b"ab12", true)]
#[test_case(b"34cd", true)]
#[test_case(b"a34d", true)]
#[test_case(b"ab34", true)]
#[test_case(b"3b4d", false)]
#[test_case(b"3bc4", false)]
#[test_case(b"a3c4", false)]
fn test_slice_contains_12_D2(
    data: &[u8],
    expect: bool,
) {
    eprintln!("test_slice_contains_12_D2({:?}, {:?})", data.as_bstr(), expect);
    let actual = slice_contains_12_D2(data);
    assert_eq!(actual, expect);
}
