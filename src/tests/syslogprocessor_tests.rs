// src/tests/syslogprocessor_tests.rs

//! tests for `syslogprocessor.rs`

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::sync::LazyLock;

use ::chrono::Datelike;
use ::const_format::concatcp;
use ::more_asserts::assert_gt;
#[allow(unused_imports)]
use ::si_trace_print::printers::{
    defn,
    defo,
    defx,
    defñ,
};
use ::test_case::test_case;

use crate::common::{
    Count,
    DurOutOfOrderMax,
    DurOutOfOrderMaxOpt,
    FPath,
    FileOffset,
    RegexId,
    summary_stats_enable,
};
use crate::data::datetime::{
    DateTimeL,
    DateTimeLOpt,
    DateTimePattern_str,
    FixedOffset,
    REGEX_ALL_COMPILED,
    SystemTime,
    Year,
    datetime_parse_from_str,
    regex_id_compiled,
    seconds_to_systemtime,
    ymdhms,
    ymdhms0,
};
use crate::data::sysline::SyslineP;
#[cfg(target_family = "unix")]
use crate::debug::helpers::create_temp_file_no_permissions;
use crate::debug::helpers::{
    NamedTempFile,
    create_temp_file,
    create_temp_file_data,
    create_temp_file_with_suffix,
    ntf_fpath,
};
use crate::readers::blockreader::{
    BlockSz,
    SummaryBlockReader,
};
use crate::readers::filepreprocessor::{
    PathToFiletypeResult,
    fpath_to_filetype,
};
#[cfg(target_family = "unix")]
use crate::readers::helpers::path_to_fpath;
use crate::readers::linereader::SummaryLineReader;
use crate::readers::summary::SummaryReaderData;
use crate::readers::syslinereader::{
    DateTimePatternCounts,
    ResultFindSysline,
    SummarySyslineReader,
};
use crate::readers::syslogprocessor::{
    FileProcessingResultBlockZero,
    SYSLOG_SZ_MAX_BSZ,
    SummarySyslogProcessor,
    SyslogProcessor,
};
#[cfg(target_family = "unix")]
use crate::tests::common::FILETYPE_UTF8;
use crate::tests::common::{
    FO_M2,
    FO_M9,
    FO_0,
    NTF_GZ_8BYTE_FPATH,
    NTF_GZ_EMPTY_FPATH,
    NTF_LOG_EMPTY_FPATH,
    eprint_file,
    eprint_file_blocks,
    path_id_generator,
};

const SZ: BlockSz = SyslogProcessor::BLOCKSZ_MIN;

//
// NTF1S_A
//

// a one line file with a short datetime pattern
// 2019-03-01 16:56

const NTF1S_A_DATA_LINE0: &str = "jan 1 12:34:56";

const NTF1S_A_DATA: &str = concatcp!(NTF1S_A_DATA_LINE0,);

/// Unix epoch time for time `NTF1S_A_DATA_LINE0` year 2001 at UTC
const NTF1S_A_MTIME_UNIXEPOCH: i64 = 978381296;

const REGEX_ID_NTF1S_A: RegexId = 33;

//
// NTF1S_B
//

// a one line file with a short datetime pattern
// 2019-03-01 16:56

const NTF1S_B_DATA_LINE0: &str = "jan 1 12:34:56\n";

const NTF1S_B_DATA: &str = concatcp!(NTF1S_B_DATA_LINE0,);

/// Unix epoch time for time `NTF1S_B_DATA_LINE0` year 2001 at UTC
const NTF1S_B_MTIME_UNIXEPOCH: i64 = 978381296;

const REGEX_ID_NTF1S_B: RegexId = 33;

//
// NTF1S_C - deliberately short data
//

const NTF1S_C_DATA_LINE0: &str = "ABC";

const NTF1S_C_DATA: &str = concatcp!(NTF1S_C_DATA_LINE0,);

/// Unix epoch time for time `NTF1S_C_DATA_LINE0` year 2001 at UTC
const NTF1S_C_MTIME_UNIXEPOCH: i64 = 978381296;

//
// NTF2S_A
//

// a one line file with a short datetime pattern
// 2019-03-01 16:56

const NTF2S_A_DATA_LINE0: &str = "jan 1 12:34:56\n";
const NTF2S_A_DATA_LINE1: &str = "jan 2 23:45:60\n";

const NTF2S_A_DATA: &str = concatcp!(NTF2S_A_DATA_LINE0, NTF2S_A_DATA_LINE1,);

/// Unix epoch time for time `NTF1S_B_DATA_LINE0` year 2001 at UTC
const NTF2S_A_MTIME_UNIXEPOCH: i64 = 978381296;

const REGEX_ID_NTF2S_A: RegexId = 33;

//
// NTF5
//

// the five lines of data that makes up file `NTF5`
const NTF5_DATA_LINE0: &str = "Jan 1 01:00:11 5a\n";
const NTF5_DATA_LINE1: &str = "Feb 29 02:00:22 5b\n";
const NTF5_DATA_LINE2: &str = "Mar 3 03:00:33 5c\n";
const NTF5_DATA_LINE3: &str = "Apr 4 04:00:44 5d\n";
const NTF5_DATA_LINE4: &str = "May 5 05:00:55 5e\n";

const REGEX_ID_NTF5: RegexId = 33;

/// Unix epoch time for time `NTF5_DATA_LINE4` at UTC
const NTF5_MTIME_UNIXEPOCH: i64 = 957502855;

const NTF5_DATA: &str = concatcp!(NTF5_DATA_LINE0, NTF5_DATA_LINE1, NTF5_DATA_LINE2, NTF5_DATA_LINE3, NTF5_DATA_LINE4,);

#[allow(dead_code)] // XXX: used in `LazyLock`
const NTF5_LINE2_DATETIME_STR: &str = "Mar 3 03:00:00 +0000";
#[allow(dead_code)] // XXX: used in `LazyLock`
const NTF5_LINE2_DATETIME_PATTERN: &DateTimePattern_str = "%b %e %H:%M:%S %z";

//
// NTF5X4
//

// the five lines of data that makes up file `NTF5X4`
// the first line is different datetime format from the others, see Issue #74
const NTF5X4_DATA_LINE0: &str = "Jan 1 01:00:11 5X4a\n";
const NTF5X4_DATA_LINE1: &str = "2000-02-12T02:00:22 5X4b\n";
const NTF5X4_DATA_LINE2: &str = "2000-03-13T03:00:33 5X4c\n";
const NTF5X4_DATA_LINE3: &str = "2000-04-14T04:00:44 5X4d\n";
const NTF5X4_DATA_LINE4: &str = "2000-05-15T05:00:55 5X4e\n";

const REGEX_ID_NTF5X4: RegexId = 33;

/// Unix epoch time for time `NTF5X4_DATA_LINE4` at UTC
const NTF5X4_MTIME_UNIXEPOCH: i64 = 958392055;

const NTF5X4_DATA: &str =
    concatcp!(NTF5X4_DATA_LINE0, NTF5X4_DATA_LINE1, NTF5X4_DATA_LINE2, NTF5X4_DATA_LINE3, NTF5X4_DATA_LINE4,);

//
// NTF3
//

const NTF3_DATA_LINE0: &str = "Jan 1 01:00:00 2000 A3\n";
const NTF3_DATA_LINE1: &str = "Feb 2 02:00:00 2000 B3\n";
const NTF3_DATA_LINE2: &str = "Mar 3 03:00:00 2000 C3\n";

const REGEX_ID_NTF3: RegexId = 31;

const NTF3_DATA: &str = concatcp!(NTF3_DATA_LINE0, NTF3_DATA_LINE1, NTF3_DATA_LINE2,);

#[allow(dead_code)] // XXX: used in `LazyLock`
const NTF3_LINE1_DATETIME_STR: &str = "Feb 2 02:00:00 2000 +0000";
#[allow(dead_code)] // XXX: used in `LazyLock`
const NTF3_LINE1_DATETIME_PATTERN: &DateTimePattern_str = "%b %e %H:%M:%S %Y %z";

const NTF3_DATA_SYSLINES: [&str; 3] = [
    NTF3_DATA_LINE0,
    NTF3_DATA_LINE1,
    NTF3_DATA_LINE2,
];

//
// NTF9
//

// the nine lines of data that makes up file `NTF9`
const NTF9_DATA_LINE0: &str = "Jan 11 01:31:21 2000 9à\n";
const NTF9_DATA_LINE1: &str = "Feb 29 02:32:22 2000 9bb\n";
const NTF9_DATA_LINE2: &str = "Mar 13 03:33:23 2000 9ccc\n";
const NTF9_DATA_LINE3: &str = "Apr 14 04:34:24 2000 9dddd\n";
const NTF9_DATA_LINE4: &str = "May 15 05:35:25 2000 9èèèèè\n";
const NTF9_DATA_LINE5: &str = "Jun 16 05:36:26 2000 9ffffff\n";
const NTF9_DATA_LINE6: &str = "Jul 17 05:37:27 2000 9ggggggg\n";
const NTF9_DATA_LINE7: &str = "Aug 18 05:38:28 2000 9hhhhhhhh\n";
const NTF9_DATA_LINE8: &str = "Sep 19 05:39:29 2000 9ììììììììì\n";
const NTF9_DATA_LINE9: &str = "Oct 20 05:39:30 2000 10λλλλλλλλλλ\n";
const NTF9_DATA_LINE10: &str = "Nov 21 05:39:31 2000 11ΜΜΜΜΜΜΜΜΜΜΜ\n";

const REGEX_ID_NTF9: RegexId = 31;

const NTF9_DATA: &str = concatcp!(
    NTF9_DATA_LINE0,
    NTF9_DATA_LINE1,
    NTF9_DATA_LINE2,
    NTF9_DATA_LINE3,
    NTF9_DATA_LINE4,
    NTF9_DATA_LINE5,
    NTF9_DATA_LINE6,
    NTF9_DATA_LINE7,
    NTF9_DATA_LINE8,
    NTF9_DATA_LINE9,
    NTF9_DATA_LINE10,
);

const NTF9_DATA_LINE0_OFFSET: usize = 0;
const NTF9_DATA_LINE1_OFFSET: usize = NTF9_DATA_LINE0_OFFSET
    + NTF9_DATA_LINE0.len();
const NTF9_DATA_LINE2_OFFSET: usize = NTF9_DATA_LINE1_OFFSET
    + NTF9_DATA_LINE1.len();
#[allow(dead_code)]
const NTF9_DATA_LINE3_OFFSET: usize = NTF9_DATA_LINE2_OFFSET
    + NTF9_DATA_LINE2.len();
const NTF9_BLOCKSZ_MIN: BlockSz = (NTF9_DATA_LINE2_OFFSET + NTF9_DATA_LINE2_OFFSET % 2) as BlockSz;

//
// NTF7_2
//

// seven syslines with two lines each that makes up file `NTF7_2`
const NTF7_2_DATA_LINE0: &str = "Jan 11 01:31:21 2000 6-3 à\n";
const NTF7_2_DATA_LINE1: &str = "ββββββββββββββββββββββββββ\n";
const NTF7_2_DATA_LINE2: &str = "Mar 13 03:33:23 2000 6-3 ccc\n";
const NTF7_2_DATA_LINE3: &str = "ΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔΔ\n";
const NTF7_2_DATA_LINE4: &str = "May 15 05:35:25 2000 6-3 èèèèè\n";
const NTF7_2_DATA_LINE5: &str = "ζζζζζζζζζζζζζζζζζζζζζζζζζζζζζζ\n";
const NTF7_2_DATA_LINE6: &str = "Jul 17 07:37:27 2000 6-3 ggggggg\n";
const NTF7_2_DATA_LINE7: &str = "ΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗΗ\n";
const NTF7_2_DATA_LINE8: &str = "Sep 19 09:39:29 2000 6-3 ììììììììì\n";
const NTF7_2_DATA_LINE9: &str = "ιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιι\n";
const NTF7_2_DATA_LINE10: &str = "Nov 21 11:41:41 2000 6-3 ììììììììì\n";
const NTF7_2_DATA_LINE11: &str = "ιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιιι\n";
const NTF7_2_DATA_LINE12: &str = "Jan 31 01:02:03 2001 6-3 KKKKKKKKKK\n";
const NTF7_2_DATA_LINE13: &str = "ΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛΛ\n";
const NTF7_2_DATA_LINE14: &str = "Feb 2 02:03:04 2001 6-3 mmmmmmmmmmmm\n";
const NTF7_2_DATA_LINE15: &str = "ηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηηη\n";

const REGEX_ID_NTF7_2: RegexId = 31;

const NTF7_2_DATA: &str = concatcp!(
    NTF7_2_DATA_LINE0,
    NTF7_2_DATA_LINE1,
    NTF7_2_DATA_LINE2,
    NTF7_2_DATA_LINE3,
    NTF7_2_DATA_LINE4,
    NTF7_2_DATA_LINE5,
    NTF7_2_DATA_LINE6,
    NTF7_2_DATA_LINE7,
    NTF7_2_DATA_LINE8,
    NTF7_2_DATA_LINE9,
    NTF7_2_DATA_LINE10,
    NTF7_2_DATA_LINE11,
    NTF7_2_DATA_LINE12,
    NTF7_2_DATA_LINE13,
    NTF7_2_DATA_LINE14,
    NTF7_2_DATA_LINE15,
);

const NTF7_2_DATA_LINE0_OFFSET: usize = 0;
const NTF7_2_DATA_LINE1_OFFSET: usize = NTF7_2_DATA_LINE0_OFFSET
    + NTF7_2_DATA_LINE0.len();
const NTF7_2_DATA_LINE2_OFFSET: usize = NTF7_2_DATA_LINE1_OFFSET
    + NTF7_2_DATA_LINE1.len();
const NTF7_2_DATA_LINE3_OFFSET: usize = NTF7_2_DATA_LINE2_OFFSET
    + NTF7_2_DATA_LINE2.len();
const NTF7_2_DATA_LINE4_OFFSET: usize = NTF7_2_DATA_LINE3_OFFSET
    + NTF7_2_DATA_LINE3.len();
#[allow(dead_code)]
const NTF7_2_DATA_LINE5_OFFSET: usize = NTF7_2_DATA_LINE4_OFFSET
    + NTF7_2_DATA_LINE4.len();
const NTF7_2_BLOCKSZ_MIN: BlockSz = (NTF7_2_DATA_LINE2_OFFSET + NTF7_2_DATA_LINE2_OFFSET % 2) as BlockSz;

#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE0: &str = concatcp!(NTF7_2_DATA_LINE0, NTF7_2_DATA_LINE1);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE1: &str = concatcp!(NTF7_2_DATA_LINE2, NTF7_2_DATA_LINE3);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE2: &str = concatcp!(NTF7_2_DATA_LINE4, NTF7_2_DATA_LINE5);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE3: &str = concatcp!(NTF7_2_DATA_LINE6, NTF7_2_DATA_LINE7);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE4: &str = concatcp!(NTF7_2_DATA_LINE8, NTF7_2_DATA_LINE9);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE5: &str = concatcp!(NTF7_2_DATA_LINE10, NTF7_2_DATA_LINE11);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE6: &str = concatcp!(NTF7_2_DATA_LINE12, NTF7_2_DATA_LINE13);
#[allow(dead_code)]
const NTF7_2_DATA_SYSLINE7: &str = concatcp!(NTF7_2_DATA_LINE14, NTF7_2_DATA_LINE15);

#[allow(dead_code)]
const NTF7_2_DATA_SYSLINES: [&str; 8] = [
    NTF7_2_DATA_SYSLINE0,
    NTF7_2_DATA_SYSLINE1,
    NTF7_2_DATA_SYSLINE2,
    NTF7_2_DATA_SYSLINE3,
    NTF7_2_DATA_SYSLINE4,
    NTF7_2_DATA_SYSLINE5,
    NTF7_2_DATA_SYSLINE6,
    NTF7_2_DATA_SYSLINE7,
];

//
// NTF0X12000
//

#[allow(dead_code)] // XXX: used in `LazyLock`
const NTF0X12000_DATA: &[u8; 12000] = &[0; 12000];
#[allow(dead_code)] // XXX: used in `LazyLock`
const TIMEZONE_0: FixedOffset = FixedOffset::west_opt(0).unwrap();


//
// NTF1S_A
//

static NTF1S_A: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF1S_A_DATA);
    // set the file's modified time to `NTF1S_A_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF1S_A_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF1S_A_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF1S_A));

/// a `DateTimeL` instance three minutes after `NTF1S_A_DATA_LINE0`
static NTF1S_A_DATA_LINE0_AFTER: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("2001-01-01T12:37:56-00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

//
// NTF1S_B
//

static NTF1S_B: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF1S_B_DATA);
    // set the file's modified time to `NTF1S_B_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF1S_B_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF1S_B_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF1S_B));

/// a `DateTimeL` instance three minutes after `NTF1S_B_DATA_LINE0`
#[allow(dead_code)]
static NTF1S_B_DATA_LINE0_AFTER: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("2001-01-01T12:37:56-00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

//
// NTF1S_C
//

static NTF1S_C: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF1S_C_DATA);
    // set the file's modified time to `NTF1S_C_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF1S_C_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF1S_C_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF1S_C));

//
// NTF2S_A
//

static NTF2S_A: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF2S_A_DATA);
    // set the file's modified time to `NTF2S_A_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF2S_A_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF2S_A_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF2S_A));

/// a `DateTimeL` instance at `NTF2S_A_DATA_LINE1`
#[allow(dead_code)]
static NTF2S_A_DATA_LINE1_AFTER: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("2001-01-02T23:45:60-00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

//
// NTF5
//

/// a `DateTimeL` instance a few hours before `NTF5_DATA_LINE2` and after
/// `NTF5_DATA_LINE1`
static NTF5_DATA_LINE2_BEFORE: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("2000-03-01T12:00:00-00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

/// a `DateTimeL` instance some hours after `NTF5_DATA_LINE4`
static NTF5_DATA_LINE4_AFTER: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("2000-05-05T23:00:00-00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

static DTF9D_CLOSEYEAREND_LEAPDAY_PATH: LazyLock<FPath> =
    LazyLock::new(|| FPath::from("./logs/other/tests/dtf9d-54-12x3-closeyearend-leapday.log"));

static DTF9D_CLOSEYEAREND_LEAPDAY_AFTER: LazyLock<DateTimeLOpt> = LazyLock::new(|| {
    match DateTimeL::parse_from_rfc3339("1996-02-29T00:00:00+00:00") {
        Ok(dt) => Some(dt),
        Err(err) => panic!("Error parse_from_rfc3339 failed {:?}", err),
    }
});

#[allow(dead_code)]
static NTF5_LINE2_DATETIME: LazyLock<DateTimeL> = LazyLock::new(|| {
    match datetime_parse_from_str(
        NTF5_LINE2_DATETIME_STR, NTF5_LINE2_DATETIME_PATTERN, true, &TIMEZONE_0
    ) {
        Some(dt) => dt,
        None => {
            panic!("bad parameters to datetime_parse_from_str for NTF5_LINE2_DATETIME_STR");
        }
    }
});

static NTF5: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF5_DATA);
    // set the file's modified time to `NTF5_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF5_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF5_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF5));

//
// NTF5X4
//

static NTF5X4: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let ntf = create_temp_file(NTF5X4_DATA);
    // set the file's modified time to `NTF5X4_MTIME_UNIXEPOCH`
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(NTF5X4_MTIME_UNIXEPOCH as u64);
    match std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ) {
        Ok(_) => {},
        Err(err) => panic!("Error failed to set_times({:?}, {:?}) {:?}", ntf.path(), mtime, err),
    }

    ntf
});

static NTF5X4_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF5X4));

//
// NTF3
//
#[allow(dead_code)]
static NTF3_LINE1_DATETIME: LazyLock<DateTimeL> = LazyLock::new(|| {
    match datetime_parse_from_str(
        NTF3_LINE1_DATETIME_STR, NTF3_LINE1_DATETIME_PATTERN, true, &TIMEZONE_0
    ) {
        Some(dt) => dt,
        None => {
            panic!("bad parameters to datetime_parse_from_str for NTF3_LINE1_DATETIME_STR");
        }
    }
});

static NTF3: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF3_DATA));

static NTF3_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF3));

//
// NTF9
//

static NTF9: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF9_DATA));

static NTF9_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF9));

//
// NTF7_2
//

static NTF7_2: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF7_2_DATA));

static NTF7_2_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF7_2));

//
// NTF0X12000
// zero-byte x12,000 times
//

static NTF0X12000: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file_data(NTF0X12000_DATA));

static NTF0X12000_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF0X12000));

//

/// 76208400
/// Thursday, June 1, 1972 1:00:00 AM GMT+00:00
/// Wednesday, May 31, 1972 6:00:00 PM GMT-07:00
static SYSTEMTIME_1972_06_01: LazyLock<SystemTime> = LazyLock::new(|| seconds_to_systemtime(&76208400));

/// 107744400
/// Friday, June 1, 1973 1:00:00 AM GMT+00:00
/// Thursday, May 31, 1973 6:00:00 PM GMT-07:00
#[allow(dead_code)]
static SYSTEMTIME_1973_06_01: LazyLock<SystemTime> = LazyLock::new(|| seconds_to_systemtime(&107744400));

/// Helper to wrap the match and panic checks
fn new_SyslogProcessor(
    path: &FPath,
    blocksz: BlockSz,
) -> SyslogProcessor {
    new_SyslogProcessor_with_filters(path, blocksz, None, None)
}

fn new_SyslogProcessor_with_filters(
    path: &FPath,
    blocksz: BlockSz,
    filter_dt_after_opt: DateTimeLOpt,
    filter_dt_before_opt: DateTimeLOpt,
) -> SyslogProcessor {
    let tzo: FixedOffset = FO_0;
    defñ!("SyslogProcessor::new({:?}, {:?}, {:?})", path, blocksz, tzo);
    let result = fpath_to_filetype(path, true, true);
    let filetype = match result {
        PathToFiletypeResult::Filetype(ft) => ft,
        PathToFiletypeResult::Archive(..)
        | PathToFiletypeResult::AppleUnifiedLogs(..) => {
            panic!("ERROR: fpath_to_filetype({:?}) returned an PathToFiletypeResult::Archive|AppleUnifiedLogs", path);
        }
    };
    match SyslogProcessor::new(
        path_id_generator(),
        path.clone(),
        filetype,
        blocksz,
        tzo,
        filter_dt_after_opt,
        filter_dt_before_opt,
    ) {
        Ok(val) => val,
        Err(err) => {
            panic!("ERROR: SyslogProcessor::new({:?}, {:?}, {:?}) failed {}", path, blocksz, tzo, err);
        }
    }
}

// -------------------------------------------------------------------------------------------------

/// test `SyslogProcessor::new`
#[test]
fn test_SyslogProcessor_new_empty() {
    new_SyslogProcessor(&NTF_LOG_EMPTY_FPATH, SZ);
}

#[test]
#[should_panic]
fn test_SyslogProcessor_new_bad_path_panics() {
    new_SyslogProcessor(&FPath::from("/THIS/PATH/DOES///EXIST!!!!!"), SZ);
}

#[cfg(target_family = "unix")]
#[test]
fn test_new_SyslogProcessor_no_file_permissions() {
    let ntf = create_temp_file_no_permissions(".log");
    let path = ntf.path();
    let fpath = path_to_fpath(path);
    match SyslogProcessor::new(path_id_generator(), fpath.clone(), FILETYPE_UTF8, 1024, FO_0, None, None) {
        Ok(_) => {
            panic!("no permissions to read {:?}", path);
        }
        Err(err) => {
            defo!("no permissions to read {:?}", path);
            defo!("error (expected): {}", err);
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[test]
fn test_process_missing_year_1972() {
    let mut slp = new_SyslogProcessor(&NTF5_PATH, SZ);
    slp.process_missing_year(*SYSTEMTIME_1972_06_01);
}

#[test_case(
    "Dec 31 23:59:59 before\nJan 1 00:00:01 after\n",
    2021, 2, 0, None,
    ymdhms0(2020, 12, 31, 23, 59, 59),
    ymdhms0(2021, 1, 1, 0, 0, 1),
    None;
    "ordered rollover"
)]
#[test_case(
    "Dec 31 23:59:59 before\nJan 1 00:00:02 after\nJan 1 00:00:01 backwards\n",
    2021, 3, 1, Some(DurOutOfOrderMax::from_secs(1)),
    ymdhms0(2020, 12, 31, 23, 59, 59),
    ymdhms0(2021, 1, 1, 0, 0, 2),
    None;
    "real backward jump after rollover"
)]
#[test_case(
    "Jan 1 01:00:00 leap start\nFeb 29 02:00:00 leap day\nMar 3 03:00:00 after\n",
    2021, 3, 0, None,
    ymdhms0(2020, 1, 1, 1, 0, 0),
    ymdhms0(2020, 3, 3, 3, 0, 0),
    Some(ymdhms0(2020, 2, 29, 2, 0, 0));
    "leap day revises non-leap year"
)]
#[test_case(
    "Jan 1 01:00:00 leap start\nFeb 29 02:00:00 leap day\nMar 3 03:00:00 after\n",
    2020, 3, 0, None,
    ymdhms0(2020, 1, 1, 1, 0, 0),
    ymdhms0(2020, 3, 3, 3, 0, 0),
    Some(ymdhms0(2020, 2, 29, 2, 0, 0));
    "leap day retains leap year"
)]
#[test_case(
    "Jan 1 01:00:00 century start\nFeb 29 02:00:00 leap day\nMar 3 03:00:00 after\n",
    2100, 3, 0, None,
    ymdhms0(2096, 1, 1, 1, 0, 0),
    ymdhms0(2096, 3, 3, 3, 0, 0),
    Some(ymdhms0(2096, 2, 29, 2, 0, 0));
    "century non-leap year selects prior leap year"
)]
#[test_case(
    "Feb 29 02:00:00 leap day\nDec 31 23:00:00 before\nJan 1 01:00:00 after\n",
    2022, 3, 0, None,
    ymdhms0(2020, 2, 29, 2, 0, 0),
    ymdhms0(2021, 1, 1, 1, 0, 0),
    Some(ymdhms0(2020, 2, 29, 2, 0, 0));
    "leap day in earlier year shifts all years"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nJan 5 12:00:00 next year\n",
    2025, 2, 0, None,
    ymdhms0(2024, 2, 29, 12, 0, 0),
    ymdhms0(2025, 1, 5, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "leap day at offset zero rolls over without restart"
)]
#[test_case(
    "Jan 10 12:00:00 before\nFeb 29 12:00:00 leap day\nJan 5 12:00:00 next year\n",
    2025, 3, 0, None,
    ymdhms0(2024, 1, 10, 12, 0, 0),
    ymdhms0(2025, 1, 5, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "leap day rollover is not a continuation"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nJan 5 12:00:00 next year\n",
    2026, 2, 0, None,
    ymdhms0(2024, 2, 29, 12, 0, 0),
    ymdhms0(2025, 1, 5, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "leap day rolls over after correcting mtime"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nFeb 28 11:00:00 backwards\n",
    2025, 2, 1, Some(DurOutOfOrderMax::from_secs(25 * 3600)),
    ymdhms0(2024, 2, 28, 11, 0, 0),
    ymdhms0(2024, 2, 29, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "exactly 25 hours is not a rollover"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nFeb 28 12:00:00 backwards\n",
    2024, 2, 1, Some(DurOutOfOrderMax::from_secs(24 * 3600)),
    ymdhms0(2024, 2, 28, 12, 0, 0),
    ymdhms0(2024, 2, 29, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "24 hours is not a rollover"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nJan 5 12:00:00 backwards\n",
    2024, 2, 1, Some(DurOutOfOrderMax::from_secs(55 * 24 * 3600)),
    ymdhms0(2024, 1, 5, 12, 0, 0),
    ymdhms0(2024, 2, 29, 12, 0, 0),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "do not retry a valid leap day in a non-leap year"
)]
#[test_case(
    "Feb 29 12:00:00 leap day\nFeb 28 10:59:59 next year\n",
    2026, 2, 0, None,
    ymdhms0(2024, 2, 29, 12, 0, 0),
    ymdhms0(2025, 2, 28, 10, 59, 59),
    Some(ymdhms0(2024, 2, 29, 12, 0, 0));
    "25 hours and one second is a rollover even after restart"
)]
#[test_case(
    "Jan 1 00:00:00 start\nFeb 29 02:00:00 leap day\nDec 31 23:00:00 before\nJan 1 01:00:00 after\nFeb 29 04:00:00 leap day\nDec 31 23:00:00 before\nJan 1 01:00:00 after\n",
    2023, 6, 0, None,
    ymdhms0(2019, 1, 1, 0, 0, 0),
    ymdhms0(2021, 1, 1, 1, 0, 0),
    Some(ymdhms0(2020, 2, 29, 4, 0, 0));
    "contradictory second leap day becomes continuation"
)]
#[test_case(
    "May 5 05:00:00 before\nJun 31 06:00:00 invalid\nJul 7 07:00:00 after\n",
    2020, 2, 0, None,
    ymdhms0(2020, 5, 5, 5, 0, 0),
    ymdhms0(2020, 7, 7, 7, 0, 0),
    None;
    "other invalid date remains continuation"
)]
fn test_process_missing_year_out_of_order_max_uses_final_syslines(
    data: &str,
    mtime_year: Year,
    expected_syslines: Count,
    expected_count: Count,
    expected_max: DurOutOfOrderMaxOpt,
    expected_first: DateTimeL,
    expected_last: DateTimeL,
    expected_leap: Option<DateTimeL>,
) {
    summary_stats_enable();
    let suffix = String::from(".log");
    let ntf = create_temp_file_with_suffix(data, &suffix);
    let mtime_seconds: u64 = ymdhms0(mtime_year, 12, 31, 23, 59, 59).timestamp() as u64;
    let mtime = std::time::SystemTime::UNIX_EPOCH
        + std::time::Duration::from_secs(mtime_seconds);
    std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ).unwrap();
    let fpath = ntf_fpath(&ntf);
    let mut slp = new_SyslogProcessor(&fpath, SZ);

    assert_eq!(
        slp.process_missing_year(seconds_to_systemtime(&mtime_seconds)),
        FileProcessingResultBlockZero::FileOk,
    );
    assert_eq!(slp.count_syslines_stored(), expected_syslines);
    let mut actual_first: Option<DateTimeL> = None;
    let mut actual_last: Option<DateTimeL> = None;
    let mut leap_found = false;
    let mut offset = 0;
    loop {
        match slp.find_sysline_between_datetime_filters(offset) {
            ResultFindSysline::Found((next_offset, syslinep)) => {
                let datetime = *syslinep.dt();
                actual_first = Some(actual_first.map_or(datetime, |first| first.min(datetime)));
                actual_last = Some(actual_last.map_or(datetime, |last| last.max(datetime)));
                // only match a sysline whose own datetime line is Feb 29,
                // not a sysline with a Feb 29 continuation line
                if syslinep.to_string_noraw().starts_with("Feb 29") {
                    assert_eq!(Some(datetime), expected_leap);
                    leap_found = true;
                }
                offset = next_offset;
            }
            ResultFindSysline::Done => break,
            ResultFindSysline::Err(err) => panic!("Error {err}"),
        }
    }
    assert_eq!(actual_first, Some(expected_first));
    assert_eq!(actual_last, Some(expected_last));
    assert_eq!(leap_found, expected_leap.is_some());
    let summary = slp.summary_complete();
    match summary.readerdata {
        SummaryReaderData::Syslog((_, _, summarysyslinereader, _)) => {
            assert_eq!(summarysyslinereader.syslinereader_datetime_first, actual_first);
            assert_eq!(summarysyslinereader.syslinereader_datetime_last, actual_last);
            assert_eq!(summarysyslinereader.syslinereader_datetime_out_of_order, expected_count);
            assert_eq!(summarysyslinereader.syslinereader_out_of_order_max, expected_max);
        }
        _ => panic!("expected syslog summary"),
    }
}

#[test_case(ymdhms0(2024, 1, 6, 0, 0, 0), Some(2020); "leap day after January mtime")]
#[test_case(ymdhms0(2024, 2, 28, 10, 59, 59), Some(2020); "more than 25 hours after mtime")]
#[test_case(ymdhms0(2024, 2, 28, 11, 0, 0), None; "exactly 25 hours after mtime")]
#[test_case(ymdhms0(2024, 12, 31, 0, 0, 0), None; "leap day before mtime")]
fn test_process_missing_year_leap_day_mtime(
    mtime: DateTimeL,
    inferred: Option<Year>,
) {
    summary_stats_enable();
    let ntf = create_temp_file("Feb 28 12:00:00 before\nFeb 29 12:00:00 leap day\nJan 5 12:00:00 after\n");
    let mut slp = new_SyslogProcessor(&ntf_fpath(&ntf), SZ);
    assert_eq!(slp.process_missing_year(mtime.into()), FILEOK);

    let year = inferred.unwrap_or(2024);
    let mut offset = 0;
    for expected in [
        ymdhms0(year, 2, 28, 12, 0, 0),
        ymdhms0(year, 2, 29, 12, 0, 0),
        ymdhms0(2024, 1, 5, 12, 0, 0),
    ] {
        let ResultFindSysline::Found((next, syslinep)) = slp.find_sysline(offset) else {
            panic!("expected sysline at {offset}");
        };
        assert_eq!(*syslinep.dt(), expected);
        offset = next;
    }
    assert_eq!(slp.summary().syslogprocessor_missing_year, Some(2024));
    assert_eq!(slp.summary().leap_day_year_from_mtime, inferred);
}

#[test_case(
    "Feb 29 12:00:00 first\nJan 5 12:00:00 next\nDec 31 12:00:00 end\nJan 1 12:00:00 start\n\
     Dec 31 12:00:00 end\nJan 1 12:00:00 start\nDec 31 12:00:00 end\n\
     Feb 29 12:00:00 second\nMar 1 12:00:00 last\n";
    "explicit intervening rollovers"
)]
#[test_case(
    "Feb 29 12:00:00 first\nJan 5 12:00:00 next\nMar 1 12:00:00 middle\n\
     Feb 29 12:00:00 second\nMar 1 12:00:00 last\n";
    "sparse intervening years"
)]
fn test_process_missing_year_two_leap_days(data: &str) {
    let ntf = create_temp_file(data);
    let mut slp = new_SyslogProcessor(&ntf_fpath(&ntf), SZ);
    let mtime = ymdhms0(2025, 12, 31, 23, 59, 59).into();
    assert_eq!(slp.process_missing_year(mtime), FileProcessingResultBlockZero::FileOk);
    assert_eq!(slp.count_syslines_stored(), data.lines().count() as Count);
    assert_eq!(slp.summary().syslogprocessor_missing_year, Some(2024));
    let mut offset = 0;
    let mut leap_years = Vec::new();
    for line in data.lines() {
        let ResultFindSysline::Found((next_offset, syslinep)) = slp.find_sysline(offset) else {
            panic!("expected sysline at {offset}");
        };
        assert_eq!(syslinep.to_String().trim_end(), line);
        assert!(syslinep.dt().year() >= 2020);
        if line.starts_with("Feb 29") {
            leap_years.push(syslinep.dt().year());
        }
        offset = next_offset;
    }
    assert_eq!(leap_years, [2020, 2024]);
}

#[test]
fn test_process_missing_year_leading_text_does_not_overwrite() {
    summary_stats_enable();
    let ntf = create_temp_file("header\nJan 5 12:00:00 only sysline\n");
    let mut slp = new_SyslogProcessor(&ntf_fpath(&ntf), SZ);
    let mtime = ymdhms0(2025, 12, 31, 23, 59, 59).into();
    assert_eq!(slp.process_missing_year(mtime), FileProcessingResultBlockZero::FileOk);
    let ResultFindSysline::Found((_, syslinep)) = slp.find_sysline(0) else {
        panic!("expected sysline after header");
    };
    assert_eq!(*syslinep.dt(), ymdhms0(2025, 1, 5, 12, 0, 0));
    let SummaryReaderData::Syslog((_, _, reader, _)) = slp.summary_complete().readerdata else {
        panic!("expected syslog summary");
    };
    assert_eq!(reader.syslinereader_syslines, 1);
}

#[test_case(
    "./logs/other/tests/dtf9d-12x3-37.log", 0x100, 1_041_379_200, 38,
    Some(ymdhms(&FO_M9, 2000, 2, 29, 2, 0, 0)), 1999, 2003;
    "valid leap year small block"
)]
#[test_case(
    "./logs/other/tests/dtf9d-12x3-37.log", 65532, 1_041_379_200, 38,
    Some(ymdhms(&FO_M9, 2000, 2, 29, 2, 0, 0)), 1999, 2003;
    "valid leap year large block"
)]
#[test_case(
    "./logs/other/tests/dtf9d-54-12x3-closeyearend-leapday.log",
    0x100, 946_771_200, 54,
    Some(ymdhms(&FO_M2, 1996, 2, 29, 2, 0, 0)), 1995, 1999;
    "revised leap year small block"
)]
#[test_case(
    "./logs/other/tests/dtf9d-54-12x3-closeyearend-leapday.log",
    65532, 946_771_200, 54,
    Some(ymdhms(&FO_M2, 1996, 2, 29, 2, 0, 0)), 1995, 1999;
    "revised leap year large block"
)]
fn test_process_missing_year_out_of_order_multi_year(
    path: &str,
    blocksz: BlockSz,
    mtime_seconds: u64,
    expected_count: Count,
    expected_leap: Option<DateTimeL>,
    expected_first_year: Year,
    expected_last_year: Year,
) {
    summary_stats_enable();
    let fpath = FPath::from(path);
    let mut slp = new_SyslogProcessor(&fpath, blocksz);
    assert_eq!(
        slp.process_missing_year(seconds_to_systemtime(&mtime_seconds)),
        FileProcessingResultBlockZero::FileOk,
    );
    let mut offset = 0;
    let mut previous = None;
    let mut first = None;
    let mut last = None;
    let mut leap_found = false;
    let mut count = 0;
    loop {
        match slp.find_sysline_between_datetime_filters(offset) {
            ResultFindSysline::Found((next_offset, syslinep)) => {
                let datetime = *syslinep.dt();
                if let Some(previous) = previous {
                    assert!(previous <= datetime, "retained timestamps must be ordered");
                }
                first.get_or_insert(datetime);
                previous = Some(datetime);
                last = Some(datetime);
                if syslinep.to_string_noraw().contains("Feb 29") {
                    assert_eq!(Some(datetime), expected_leap);
                    leap_found = true;
                }
                count += 1;
                offset = next_offset;
            }
            ResultFindSysline::Done => break,
            ResultFindSysline::Err(err) => panic!("Error {err}"),
        }
    }
    assert_eq!(count, expected_count);
    assert_eq!(leap_found, expected_leap.is_some());
    assert_eq!(first.map(|dt| dt.year()), Some(expected_first_year));
    assert_eq!(last.map(|dt| dt.year()), Some(expected_last_year));
    match slp.summary_complete().readerdata {
        SummaryReaderData::Syslog((_, _, summarysyslinereader, _)) => {
            assert_eq!(summarysyslinereader.syslinereader_datetime_first, first);
            assert_eq!(summarysyslinereader.syslinereader_datetime_last, last);
            assert_eq!(summarysyslinereader.syslinereader_datetime_out_of_order, 0);
            assert_eq!(summarysyslinereader.syslinereader_out_of_order_max, None);
        }
        _ => panic!("expected syslog summary"),
    }
}

// -------------------------------------------------------------------------------------------------

#[test]
fn test_find_sysline() {
    if !regex_id_compiled(REGEX_ID_NTF5) {
        eprintln!("Regex #{} not compiled; skip test", REGEX_ID_NTF5);
        return;
    }
    let mut slp = new_SyslogProcessor(&NTF5_PATH, SZ);
    let mut fo: FileOffset = 0;
    loop {
        let result = slp.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("Error {err}");
            }
        }
    }
}

#[test]
fn test_find_sysline_between_datetime_filters_Found() {
    if !regex_id_compiled(REGEX_ID_NTF5) {
        eprintln!("Regex #{} not compiled; skip test", REGEX_ID_NTF5);
        return;
    }
    let mut slp = new_SyslogProcessor(&NTF5_PATH, SZ);

    let result = slp.find_sysline_between_datetime_filters(0);
    match result {
        ResultFindSysline::Found((_fo, _syslinep)) => {}
        ResultFindSysline::Done => {
            panic!("Unexpected Done");
        }
        ResultFindSysline::Err(err) => {
            panic!("Error {err}");
        }
    }
}

#[test]
fn test_find_sysline_between_datetime_filters_Done() {
    if !regex_id_compiled(REGEX_ID_NTF5) {
        eprintln!("Regex #{} not compiled; skip test", REGEX_ID_NTF5);
        return;
    }
    let mut slp = new_SyslogProcessor(&NTF5_PATH, SZ);
    let fo: FileOffset = NTF5_DATA.len() as FileOffset;

    let result = slp.find_sysline_between_datetime_filters(fo);
    match result {
        ResultFindSysline::Found((_fo, _syslinep)) => {
            panic!("Unexpected Found");
        }
        ResultFindSysline::Done => {}
        ResultFindSysline::Err(err) => {
            panic!("Error {err}");
        }
    }
}

// -------------------------------------------------------------------------------------------------

const FILEOK: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileOk;
const FILEEMPTY: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrEmpty;
const FILENOSYSLINESFOUND: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrNoSyslinesFound;
const FILENULLBYTES: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrNullBytes;
const FILETOOSMALL: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrTooSmall;
#[allow(dead_code)]
const FILENOSYSLINESINRANGE: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrNoSyslinesInDtRange;
#[allow(dead_code)]
const FILEWRONGTYPE: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrWrongType;
#[allow(dead_code)]
const FILEDECOMPRESS: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrDecompress;
#[allow(dead_code)]
const FILESTUB: FileProcessingResultBlockZero = FileProcessingResultBlockZero::FileErrStub;

#[test_case(&NTF_LOG_EMPTY_FPATH, SYSLOG_SZ_MAX_BSZ, FILEEMPTY)]
#[test_case(&NTF_GZ_EMPTY_FPATH, SYSLOG_SZ_MAX_BSZ, FILEEMPTY)]
#[test_case(&NTF3_PATH, SYSLOG_SZ_MAX_BSZ, FILEOK)]
fn test_process_stage0(
    path: &FPath,
    blocksz: BlockSz,
    fprbz_expect: FileProcessingResultBlockZero,
) {
    eprint_file_blocks(path, blocksz);
    let mut slp = new_SyslogProcessor(path, blocksz);

    let fprbz_actual = slp.process_stage0_valid_file_check();
    assert_eq!(
        fprbz_actual, fprbz_expect,
        "process_stage0_valid_file_check\n  expected {:?}, actual {:?}",
        fprbz_expect, fprbz_actual,
    );
}

#[test_case(
    &*NTF7_2_PATH,
    REGEX_ID_NTF7_2,
    (NTF7_2_DATA_LINE1_OFFSET + (NTF7_2_DATA_LINE1_OFFSET % 2)) as BlockSz,
    FILEOK;
    "NTF7_2_PATH NTF7_2_DATA_LINE1_OFFSET"
)]
#[test_case(
    &*NTF7_2_PATH,
    REGEX_ID_NTF7_2,
    (NTF7_2_DATA_LINE2_OFFSET + (NTF7_2_DATA_LINE2_OFFSET % 2)) as BlockSz,
    FILEOK;
    "NTF7_2_PATH NTF7_2_DATA_LINE2_OFFSET"
)]
#[test_case(
    &*NTF7_2_PATH,
    REGEX_ID_NTF7_2,
    (NTF7_2_DATA_LINE3_OFFSET + (NTF7_2_DATA_LINE3_OFFSET % 2)) as BlockSz,
    FILEOK;
    "NTF7_2_PATH NTF7_2_DATA_LINE3_OFFSET"
)]
#[test_case(
    &*NTF7_2_PATH,
    REGEX_ID_NTF7_2,
    (NTF7_2_DATA_LINE4_OFFSET + (NTF7_2_DATA_LINE4_OFFSET % 2)) as BlockSz,
    FILEOK;
    "NTF7_2_PATH NTF7_2_DATA_LINE4_OFFSET"
)]
#[test_case(&*NTF7_2_PATH, REGEX_ID_NTF7_2, 0x10, FILENOSYSLINESFOUND)]
#[test_case(&*NTF7_2_PATH, REGEX_ID_NTF7_2, 0x100, FILEOK)]
#[test_case(&*NTF7_2_PATH, REGEX_ID_NTF7_2, 0x200, FILEOK)]
#[test_case(&*NTF7_2_PATH, REGEX_ID_NTF7_2, 0x1000, FILEOK)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x10, FILENOSYSLINESFOUND)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x14, FILENOSYSLINESFOUND)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x16, FILENOSYSLINESFOUND)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x18, FILEOK)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x1A, FILEOK)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x20, FILEOK)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x40, FILEOK)]
#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x1000, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x4, FILENOSYSLINESFOUND)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x10, FILENOSYSLINESFOUND)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x20, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x30, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x40, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x50, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x60, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x70, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x80, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x100, FILEOK)]
#[test_case(&*NTF5X4_PATH, REGEX_ID_NTF5X4, 0x200, FILEOK)]
#[test_case(&*NTF0X12000_PATH, 0, 0x10, FILENULLBYTES)]
#[test_case(&*NTF0X12000_PATH, 0, SYSLOG_SZ_MAX_BSZ * 2, FILENULLBYTES)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0x4, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xA, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xB, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xC, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xD, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xE, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0xF, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0x10, FILEOK)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, 0x100, FILEOK)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0x4, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xA, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xB, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xC, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xD, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xE, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0xF, FILENOSYSLINESFOUND)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0x10, FILEOK)]
#[test_case(&*NTF1S_B_PATH, REGEX_ID_NTF1S_B, 0x100, FILEOK)]
#[test_case(&*NTF1S_C_PATH, 0, 0x4, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xA, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xB, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xC, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xD, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xE, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0xF, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0x10, FILETOOSMALL)]
#[test_case(&*NTF1S_C_PATH, 0, 0x100, FILETOOSMALL)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0x4, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xA, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xB, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xC, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xD, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xE, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0xF, FILENOSYSLINESFOUND)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0x10, FILEOK)]
#[test_case(&*NTF2S_A_PATH, REGEX_ID_NTF2S_A, 0x100, FILEOK)]
fn test_process_stage1_blockzero_analysis_varying(
    path: &FPath,
    regex_id: RegexId,
    blocksz: BlockSz,
    fprbz_expect: FileProcessingResultBlockZero,
) {
    if !regex_id_compiled(regex_id) {
        eprintln!("Regex #{} not compiled; skip test", regex_id);
        return;
    }
    eprint_file_blocks(path, blocksz);
    let mut slp = new_SyslogProcessor(path, blocksz);

    match slp.process_stage0_valid_file_check() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            panic!("Unexpected result stage0 {:?}; expected FileOk, blocksz {} 0x{:02X}", result, blocksz, blocksz);
        }
    }

    let fprbz_actual = slp.process_stage1_blockzero_analysis();
    assert_eq!(
        fprbz_actual, fprbz_expect,
        "process_stage1_blockzero_analysis\n  expected {:?}, actual {:?}",
        fprbz_expect, fprbz_actual,
    );
}

#[test_case(&*NTF3_PATH, REGEX_ID_NTF3, 0x200, FILEOK, &NTF3_DATA_SYSLINES)]
fn test_process_stages_0to5(
    path: &FPath,
    regex_id: RegexId,
    blocksz: BlockSz,
    fprbz_expect: FileProcessingResultBlockZero,
    syslines_expect: &[&str],
) {
    if !regex_id_compiled(regex_id) {
        eprintln!("Regex #{} not compiled; skip test", regex_id);
        return;
    }
    let mut slp = new_SyslogProcessor(path, blocksz);

    match slp.process_stage0_valid_file_check() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(
                result, fprbz_expect,
                "process_stage0_valid_file_check\n  expected {:?}, actual {:?}",
                fprbz_expect, result,
            );
            return;
        }
    }

    match slp.process_stage1_blockzero_analysis() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(
                result, fprbz_expect,
                "process_stage1_blockzero_analysis\n  expected {:?}, actual {:?}",
                fprbz_expect, result,
            );
            return;
        }
    }

    match slp.process_stage2_find_dt() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(
                result, fprbz_expect,
                "process_stage2_find_dt\n  expected {:?}, actual {:?}",
                fprbz_expect, result,
            );
        }
    }

    match slp.process_stage3_stream_syslines() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            panic!("Unexpected result stage3 {:?}", result);
        }
    }

    let checks = syslines_expect;
    let mut check_counter: usize = 0;
    let mut fo: FileOffset = 0;
    loop {
        defo!("check_counter {}, slp.find_sysline({})", check_counter, fo);
        let result = slp.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, syslinep)) => {
                fo = fo_;
                assert_eq!(checks[check_counter], syslinep.to_String().as_str(), "failed check {}", check_counter,);
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("Error {err}");
            }
        }
        check_counter += 1;
    }
    assert_eq!(
        checks.len(),
        check_counter,
        "only counted {} syslines, expected to count {} syslines",
        check_counter,
        checks.len()
    );

    let _summary = slp.process_stage4_summary();
}

#[test]
fn test_process_stage2_after_does_not_hide_leap_day() {
    let ntf = create_temp_file(NTF5_DATA);
    let mtime: std::time::SystemTime = ymdhms0(2025, 5, 6, 0, 0, 0).into();
    std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ).unwrap();
    let after = Some(ymdhms0(2025, 4, 1, 0, 0, 0));
    let mut slp = new_SyslogProcessor_with_filters(&ntf_fpath(&ntf), 0xFFFF, after, None);
    assert_eq!(slp.process_stage0_valid_file_check(), FILEOK);
    assert_eq!(slp.process_stage1_blockzero_analysis(), FILEOK);
    assert_eq!(slp.process_stage2_find_dt(), FILEOK);

    assert_eq!(slp.summary().syslogprocessor_missing_year, Some(2024));
    assert!(matches!(slp.find_sysline_between_datetime_filters(0), ResultFindSysline::Done));
}

// Year inference processes the whole file before applying the datetime filters.
#[test_case(&*NTF5_PATH, REGEX_ID_NTF5, &None, 5, None, None)]
#[test_case(&*NTF5_PATH, REGEX_ID_NTF5, &NTF5_DATA_LINE2_BEFORE, 5, None, None)]
#[test_case(&*NTF5_PATH, REGEX_ID_NTF5, &NTF5_DATA_LINE4_AFTER, 5, None, None)]
#[test_case(&*NTF1S_A_PATH, REGEX_ID_NTF1S_A, &NTF1S_A_DATA_LINE0_AFTER, 1, None, None)]
#[test_case(
    &*DTF9D_CLOSEYEAREND_LEAPDAY_PATH,
    REGEX_ID_NTF5,
    &*DTF9D_CLOSEYEAREND_LEAPDAY_AFTER,
    54,
    Some((ymdhms(&FO_M2, 1996, 2, 29, 2, 0, 0), "Feb 29 02:00:00 FNT 4")),
    Some(ymdhms(&FO_M2, 1995, 12, 31, 23, 0, 0));
    "correct leap-day timestamp is first accepted sysline"
)]
fn test_process_stage2_find_dt_and_missing_year(
    path: &FPath,
    regex_id: RegexId,
    filter_dt_after_opt: &DateTimeLOpt,
    count_syslines_expect: Count,
    expect_first: Option<(DateTimeL, &str)>,
    expect_processed_first: Option<DateTimeL>,
) {
    if !regex_id_compiled(regex_id) {
        eprintln!("Regex #{} not compiled; skip test", regex_id);
        return;
    }

    summary_stats_enable();
    eprint_file(path);
    let mut slp = new_SyslogProcessor_with_filters(path, 0xFFFF, *filter_dt_after_opt, None);

    match slp.process_stage0_valid_file_check() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            panic!("Unexpected result stage0 {:?}", result);
        }
    }

    match slp.process_stage1_blockzero_analysis() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            panic!("Unexpected result stage1 {:?}", result);
        }
    }

    match slp.process_stage2_find_dt() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            panic!("Unexpected result stage2 {:?}", result);
        }
    }

    assert_eq!(slp.count_syslines_stored(), count_syslines_expect);
    if let Some((expected_datetime, expected_text)) = expect_first {
        match slp.find_sysline_between_datetime_filters(0) {
            ResultFindSysline::Found((_offset, syslinep)) => {
                assert_eq!(*syslinep.dt(), expected_datetime);
                assert!(syslinep.to_string_noraw().contains(expected_text));
            }
            ResultFindSysline::Done => panic!("expected accepted leap-day sysline"),
            ResultFindSysline::Err(err) => panic!("Error {err}"),
        }
    }
    if let Some(expected_datetime) = expect_processed_first {
        match slp.summary_complete().readerdata {
            SummaryReaderData::Syslog((_, _, summarysyslinereader, _)) => {
                assert_eq!(summarysyslinereader.syslinereader_datetime_first, Some(expected_datetime));
            }
            _ => panic!("expected syslog summary"),
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[test_case(&NTF9_PATH, REGEX_ID_NTF9, NTF9_BLOCKSZ_MIN, FILEOK)]
#[test_case(&NTF7_2_PATH, REGEX_ID_NTF7_2, NTF7_2_BLOCKSZ_MIN, FILENOSYSLINESFOUND)]
#[test_case(&NTF7_2_PATH, REGEX_ID_NTF7_2, NTF7_2_BLOCKSZ_MIN * 2, FILEOK)]
fn test_process_stage0to3_drop_data(
    path: &FPath,
    regex_id: RegexId,
    blocksz: BlockSz,
    fprbz_expect: FileProcessingResultBlockZero,
) {
    if !regex_id_compiled(regex_id) {
        eprintln!("Regex #{} not compiled; skip test", regex_id);
        return;
    }

    eprint_file(path);
    let mut slp = new_SyslogProcessor(path, blocksz);

    match slp.process_stage0_valid_file_check() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(result, fprbz_expect, "Unexpected result stage0");
            return;
        }
    }

    match slp.process_stage1_blockzero_analysis() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(result, fprbz_expect, "Unexpected result stage1");
            return;
        }
    }

    match slp.process_stage2_find_dt() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(result, fprbz_expect, "Unexpected result stage2");
            return;
        }
    }

    match slp.find_sysline_between_datetime_filters(0) {
        ResultFindSysline::Found(_) => {}
        ResultFindSysline::Done => {
            panic!("Unexpected Done");
        }
        ResultFindSysline::Err(err) => {
            panic!("ERROR: SyslogProcessor.find_sysline_between_datetime_filters(0) Path {:?} Error {}", path, err);
        }
    }

    match slp.process_stage3_stream_syslines() {
        FileProcessingResultBlockZero::FileOk => {}
        result => {
            assert_eq!(result, fprbz_expect, "Unexpected result stage3");
            return;
        }
    }

    let mut fo: FileOffset = 0;
    let mut syslinep_last_opt: Option<SyslineP> = None;
    loop {
        match slp.find_sysline(fo) {
            ResultFindSysline::Found((fo_, syslinep)) => {
                fo = fo_;
                if let Some(syslinep_) = syslinep_last_opt {
                    slp.drop_data_try(&syslinep_);
                }
                syslinep_last_opt = Some(syslinep);
            }
            ResultFindSysline::Done => break,
            ResultFindSysline::Err(err) => {
                panic!("ERROR: SyslogProcessor.find_sysline({}) Path {:?} Error {}", fo, path, err);
            }
        }
    }

    let dropped_syslines = slp.dropped_syslines();
    assert_gt!(
        dropped_syslines.len(),
        0,
        "Expected *some* dropped Syslines but zero were dropped, blocksz {:?}, filesz {:?}",
        blocksz,
        slp.filesz()
    );
    let dropped_lines = slp.dropped_lines();
    assert_gt!(
        dropped_lines.len(),
        0,
        "Expected *some* dropped Lines but zero were dropped, blocksz {:?}, filesz {:?}",
        blocksz,
        slp.filesz()
    );
    let dropped_blocks = slp.dropped_blocks();
    assert_gt!(
        dropped_blocks.len(),
        0,
        "Expected *some* dropped Blocks but zero were dropped, blocksz {:?}, filesz {:?}",
        blocksz,
        slp.filesz()
    );
}

/// test `SyslogProcessor::summary` and `SyslogProcessor::summary_complete`
/// before doing any processing
#[test_case(&NTF_LOG_EMPTY_FPATH, 0x100)]
#[test_case(&NTF_GZ_8BYTE_FPATH, 0x100)]
fn test_SyslogProcessor_summary_empty(
    path: &FPath,
    blocksz: BlockSz,
) {
    let syslogprocessor = new_SyslogProcessor(path, blocksz);
    _ = syslogprocessor.summary();
    _ = syslogprocessor.summary_complete();
}

#[test_case(
    &*NTF5X4_PATH,
    0x64,
    SummaryBlockReader {
        blockreader_bytes: 120,
        blockreader_bytes_total: 120,
        blockreader_blocks: 2,
        blockreader_blocks_total: 2,
        blockreader_blocksz: 100,
        blockreader_filesz: 120,
        blockreader_filesz_actual: 120,
        blockreader_read_block_lru_cache_hit: 4,
        blockreader_read_block_lru_cache_miss: 2,
        blockreader_read_block_lru_cache_put: 2,
        blockreader_read_blocks_hit: 0,
        blockreader_read_blocks_miss: 2,
        blockreader_read_blocks_put: 2,
        blockreader_read_blocks_reread_error: 0,
        blockreader_blocks_highest: 2,
        blockreader_blocks_dropped_ok: 0,
        blockreader_blocks_dropped_err: 0,
    },
    SummaryLineReader {
        linereader_line_longest_processed: 25,
        linereader_lines: 5,
        linereader_lines_stored_highest: 5,
        linereader_lines_hits: 0,
        linereader_lines_miss: 9,
        linereader_line_parts_created: 6,
        linereader_find_line_lru_cache_hit: 4,
        linereader_find_line_lru_cache_miss: 5,
        linereader_find_line_lru_cache_put: 5,
        linereader_drop_line_ok: 0,
        linereader_drop_line_errors: 0,
    },
    SummarySyslineReader {
        syslinereader_sysline_longest: 25,
        syslinereader_syslines: 5,
        syslinereader_syslines_stored_highest: 5,
        syslinereader_syslines_hit: 0,
        syslinereader_syslines_miss: 6,
        syslinereader_syslines_by_range_hit: 0,
        syslinereader_syslines_by_range_miss: 6,
        syslinereader_syslines_by_range_put: 5,
        syslinereader_patterns: DateTimePatternCounts::from([(32, 1), (78, 4)]),
        syslinereader_datetime_first: Some(ymdhms0(1972, 1, 1, 1, 0, 11)),
        syslinereader_datetime_last: Some(ymdhms0(2000, 5, 15, 5, 0, 55)),
        syslinereader_datetime_out_of_order: 0,
        syslinereader_out_of_order_max: None,
        syslinereader_find_sysline_lru_cache_hit: 0,
        syslinereader_find_sysline_lru_cache_miss: 6,
        syslinereader_find_sysline_lru_cache_put: 6,
        syslinereader_parse_datetime_in_line_lru_cache_hit: 4,
        syslinereader_parse_datetime_in_line_lru_cache_miss: 5,
        syslinereader_parse_datetime_in_line_lru_cache_put: 0,
        syslinereader_get_boxptrs_singleptr: 115,
        syslinereader_get_boxptrs_doubleptr: 1,
        syslinereader_get_boxptrs_multiptr: 0,
        syslinereader_regex_captures_attempted: 116,
        syslinereader_regex_captures_matched: 5,
        syslinereader_drop_sysline_ok: 0,
        syslinereader_drop_sysline_errors: 0,
        syslinereader_ezcheck12_hit: 0,
        syslinereader_ezcheck12_miss: 0,
        syslinereader_ezcheck12_hit_max: 0,
        syslinereader_ezcheckd2_hit: 0,
        syslinereader_ezcheckd2_miss: 10,
        syslinereader_ezcheckd2_hit_max: 0,
        syslinereader_ezcheck12d2_hit: 0,
        syslinereader_ezcheck12d2_miss: 106,
        syslinereader_ezcheck12d2_hit_max: 0,
    },
    SummarySyslogProcessor {
        syslogprocessor_missing_year: None,
        leap_day_year_from_mtime: None,
    }; "NTF5X4_PATH 0x64"
)]
fn test_Reader_summary(
    path: &FPath,
    blocksz: BlockSz,
    expect_summaryblockreader: SummaryBlockReader,
    expect_summarylinereader: SummaryLineReader,
    expect_summarysyslinereader: SummarySyslineReader,
    expect_summarysyslogprocessor: SummarySyslogProcessor,
) {
    if !REGEX_ALL_COMPILED {
        eprintln!("not all regex compiled; skip");
        return;
    }
    summary_stats_enable();
    let mut syslogprocessor = new_SyslogProcessor(path, blocksz);

    // find all the entries
    let mut fo: FileOffset = 0;
    loop {
        let result = syslogprocessor.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("Error {err}");
            }
        }
    }

    // get the summaries
    let summary = syslogprocessor.summary_complete();
    let (summaryblockreader, summarylinereader, summarysyslinereader, summarysyslogreader) = match summary.readerdata {
        SummaryReaderData::Syslog((
            summaryblockreader,
            summarylinereader,
            summarysyslinereader,
            summarysyslogreader,
        )) => (summaryblockreader, summarylinereader, summarysyslinereader, summarysyslogreader),
        _ => panic!(),
    };
    eprintln!("\nsummaryblockreader:\n{:?}\n", summaryblockreader);
    eprintln!("\nsummarylinereader:\n{:?}\n", summarylinereader);
    eprintln!("\nsummarysyslinereader:\n{:?}\n", summarysyslinereader);
    eprintln!("\nsummarysyslogreader:\n{:?}\n", summarysyslogreader);
    assert_eq!(
        summaryblockreader, expect_summaryblockreader,
        "summaryblockreader does not match expected summaryblockreader"
    );
    assert_eq!(
        summarylinereader, expect_summarylinereader,
        "summarylinereader does not match expected summarylinereader"
    );
    assert_eq!(
        summarysyslinereader, expect_summarysyslinereader,
        "summarysyslinereader does not match expected summarysyslinereader"
    );
    assert_eq!(
        summarysyslogreader, expect_summarysyslogprocessor,
        "summarysyslogreader does not match expected summarysyslogprocessor"
    );

    let summarysyslogreader2 = syslogprocessor.summary();
    assert_eq!(summarysyslogreader2, expect_summarysyslogprocessor,);
}
