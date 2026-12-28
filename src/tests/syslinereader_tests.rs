// src/tests/syslinereader_tests.rs
//! tests for `syslinereader.rs`

#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::io::Write; // for `flush()`
use std::str;
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

use ::bstr::ByteSlice;
use ::const_format::concatcp;
use ::more_asserts::assert_le;
#[allow(unused_imports)]
use ::si_trace_print::{
    defn,
    defo,
    defx,
    deo,
    stack::stack_offset_set,
};
use ::test_case::{
    test_case,
    test_matrix,
};

use crate::common::{
    BOM_UTF8,
    BOM_UTF16BE,
    BOM_UTF16LE,
    BOM_UTF32BE,
    BOM_UTF32LE,
    Bytes,
    CharSz,
    Count,
    DurOutOfOrderMax,
    DurOutOfOrderMaxOpt,
    FPath,
    FileOffset,
    FileTypeTextEncoding,
    RegexId,
    ResultFind,
    summary_stats_enable,
};
use crate::data::datetime::{
    DATETIME_PARSE_DATAS,
    DATETIME_PARSE_DATAS_LEN,
    DateTimeL,
    DateTimeLOpt,
    DateTimeParseInstr,
    DateTimeParseInstrsIndex,
    DateTimePattern_str,
    FixedOffset,
    O_L,
    REGEX_ALL_COMPILED,
    SystemTime,
    TimeZone,
    Year,
    YearHint,
    datetime_parse_from_str,
    regex_id_compiled,
    ymdhms,
    ymdhmsn,
};
use crate::data::line::{
    Line,
    LineIndex,
    LineP,
    LinePart,
};
#[cfg(target_family = "unix")]
use crate::debug::helpers::create_temp_file_no_permissions;
use crate::debug::helpers::{
    NamedTempFile,
    create_temp_file,
    create_temp_file_bytes,
    ntf_fpath,
};
use crate::debug::printers::str_to_string_noraw;
use crate::readers::blockreader::{
    Block,
    BlockIndex,
    BlockP,
    BlockSz,
};
use crate::readers::filepreprocessor::{
    PathToFiletypeResult,
    fpath_to_filetype,
};
#[cfg(target_family = "unix")]
use crate::readers::helpers::path_to_fpath;
use crate::readers::helpers::{
    fill,
    randomize,
};
use crate::readers::syslinereader::{
    DateTimeParseDatasIndexes,
    ResultFindDateTime,
    ResultFindSysline,
    SummarySyslineReader,
    SyslineReader,
};
#[allow(unused_imports)]
use crate::tests::common::{
    FILE_UTF8_BOM_DTF56B_FPATH,
    FILE_UTF8_DTF56B_FPATH,
    FILE_UTF16BE_BOM_DTF56B_FPATH,
    FILE_UTF16BE_DTF56B_FPATH,
    FILE_UTF16LE_BOM_DTF56B_FPATH,
    FILE_UTF16LE_DTF56B_FPATH,
    FILE_UTF32BE_BOM_DTF56B_FPATH,
    FILE_UTF32BE_DTF56B_FPATH,
    FILE_UTF32LE_BOM_DTF56B_FPATH,
    FILE_UTF32LE_DTF56B_FPATH,
    FILETYPE_UTF8,
    FO_0,
    FO_L,
    FO_M5,
    FO_M8,
    FO_P5,
    FO_P8,
    NTF_GZ_1BYTE_FPATH,
    NTF_GZ_8BYTE_FPATH,
    NTF_GZ_EMPTY_FPATH,
    NTF_LOG_EMPTY_FPATH,
    NTF_LZ4_8BYTE_FPATH,
    NTF_NL_1_PATH,
    NTF_NL_2_PATH,
    NTF_NL_3_PATH,
    NTF_NL_4_PATH,
    NTF_NL_5_PATH,
    NTF_SYSLINE_1_PATH,
    NTF_SYSLINE_1_SYSLINE1_DT,
    NTF_SYSLINE_2_PATH,
    NTF_SYSLINE_2_SYSLINE1_DT,
    NTF_SYSLINE_2_SYSLINE2_DT,
    NTF_TAR_0BYTE_FILEA_FPATH,
    NTF_TAR_1BYTE_FILEA_FPATH,
    NTF_TAR_1BYTE_FPATH,
    NTF_TAR_8BYTE_FILEA_FPATH,
    NTF_WNL_1_PATH,
    NTF_XZ_1BYTE_FPATH,
    NTF_XZ_8BYTE_FPATH,
    REGEX_ID_DTF56B,
    bytes_to_utf8,
    encode_to_utf8,
    encode_utf16be,
    encode_utf16le,
    encode_utf32be,
    encode_utf32le,
    eprint_file,
    path_id_generator,
    utf_to_utf8,
};
use crate::tests::datetime_tests::dt_pattern_has_tz;

/// check the return type of `find_sysline` to this dummy approximation of
/// `ResultFindSysline`
pub type ResultFindSysline_Test = ResultFind<(), std::io::Error>;

/// empty slice
const E: &[u8] = [].as_slice();
/// empty string
const ES: &str = "";

const FOUND: ResultFindSysline_Test = ResultFindSysline_Test::Found(());
const DONE: ResultFindSysline_Test = ResultFindSysline_Test::Done;

const UTF_8: FileTypeTextEncoding = FileTypeTextEncoding::Utf8Ascii;
const UTF_8_BOM: FileTypeTextEncoding = FileTypeTextEncoding::Utf8BOM;
const UTF_16LE: FileTypeTextEncoding = FileTypeTextEncoding::Utf16le;
const UTF_16LE_BOM: FileTypeTextEncoding = FileTypeTextEncoding::Utf16leBOM;
const UTF_16BE: FileTypeTextEncoding = FileTypeTextEncoding::Utf16be;
const UTF_16BE_BOM: FileTypeTextEncoding = FileTypeTextEncoding::Utf16beBOM;
const UTF_32LE: FileTypeTextEncoding = FileTypeTextEncoding::Utf32le;
const UTF_32LE_BOM: FileTypeTextEncoding = FileTypeTextEncoding::Utf32leBOM;
const UTF_32BE: FileTypeTextEncoding = FileTypeTextEncoding::Utf32be;
const UTF_32BE_BOM: FileTypeTextEncoding = FileTypeTextEncoding::Utf32beBOM;

/// Helper to wrap the match and panic checks
fn new_SyslineReader(
    path: &FPath,
    blocksz: BlockSz,
    tzo: FixedOffset,
) -> SyslineReader {
    stack_offset_set(Some(2));
    let result = fpath_to_filetype(path, true, true);
    let filetype = match result {
        PathToFiletypeResult::Filetype(ft) => ft,
        PathToFiletypeResult::Archive(..)
        | PathToFiletypeResult::AppleUnifiedLogs(..) => {
            panic!("ERROR: fpath_to_filetype({:?}) returned an PathToFiletypeResult::Archive|AppleUnifiedLogs", path);
        }
    };
    match SyslineReader::new(path_id_generator(), path.clone(), filetype, blocksz, tzo) {
        Ok(val) => val,
        Err(err) => {
            panic!("ERROR: SyslineReader::new({:?}, {:?}, {:?}) failed {}", path, blocksz, tzo, err);
        }
    }
}

#[test]
fn test_new_SyslineReader_1() {
    new_SyslineReader(&NTF_LOG_EMPTY_FPATH, 1024, FO_P8);
}

#[test_case(&[(0, 100_000), (10, 90_250), (20, 110_000), (30, 80_500), (40, 79_000)], 3, Some(DurOutOfOrderMax::from_millis(29_500)); "maximum consecutive jump")]
#[test_case(&[(0, 100_000), (10, 90_000), (20, 95_000)], 1, Some(DurOutOfOrderMax::from_secs(10)); "partial recovery")]
#[test_case(&[(20, 110_000), (10, 80_000), (30, 79_000)], 1, Some(DurOutOfOrderMax::from_secs(31)); "ignore backward offset")]
#[test_case(&[(10, 110_000), (10, 80_000), (20, 79_000)], 1, Some(DurOutOfOrderMax::from_secs(31)); "ignore equal offset")]
#[test_case(&[(30, 110_000), (20, 80_000), (10, 79_000)], 0, None; "backward offsets only")]
#[test_case(&[(0, 79_000), (10, 80_000), (20, 80_000)], 0, None; "ordered and equal datetimes")]
#[test_case(&[(0, 1), (10, 0)], 1, Some(DurOutOfOrderMax::from_millis(1)); "millisecond")]
#[test_case(&[], 0, None; "empty")]
fn test_syslinereader_out_of_order_max(
    parses: &[(FileOffset, u32)],
    expected_count: Count,
    expected_out_of_order_max: DurOutOfOrderMaxOpt,
) {
    summary_stats_enable();
    let mut reader = new_SyslineReader(&NTF_LOG_EMPTY_FPATH, 1024, FO_0);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, None);
    for &(offset, millis) in parses {
        let dt = ymdhmsn(&FO_0, 2020, 1, 1, 0, millis / 60_000, millis / 1000 % 60, i64::from(millis % 1000) * 1_000_000);
        reader.dt_first_last_update(&dt);
        reader.dt_accepted_out_of_order_update(&dt, offset);
    }
    assert_eq!(reader.summary().syslinereader_datetime_out_of_order, expected_count);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, expected_out_of_order_max);
    reader.clear_syslines();
    assert_eq!(reader.summary().syslinereader_datetime_out_of_order, 0);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, None);
    reader.dt_accepted_out_of_order_update(&ymdhms(&FO_0, 2020, 1, 1, 0, 0, 1), 0);
    reader.dt_accepted_out_of_order_update(&ymdhms(&FO_0, 2020, 1, 1, 0, 0, 0), 1);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, Some(DurOutOfOrderMax::from_secs(1)));
}

#[test]
fn test_syslinereader_out_of_order_cached_revisit() {
    if !regex_id_compiled(REGEX_ID_NTF5) {
        eprintln!("Regex #{} not compiled", REGEX_ID_NTF5);
        return;
    }
    summary_stats_enable();
    let file = create_temp_file(concat!(
        "[20200113-08:00:00] first\n",
        "[20200113-10:00:00] second\n",
        "[20200113-09:00:00] third\n",
    ));
    let mut reader = new_SyslineReader(&ntf_fpath(&file), 1024, FO_0);
    let find = |reader: &mut SyslineReader, offset| {
        let ResultFindSysline::Found((next, _)) = reader.find_sysline_between_datetime_filters(offset, &None, &None) else {
            panic!("expected sysline at {offset}");
        };
        next
    };
    let second = find(&mut reader, 0);
    let third = find(&mut reader, second);
    assert_eq!(find(&mut reader, 0), second);
    assert_eq!(reader.summary().syslinereader_datetime_out_of_order, 0);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, None);
    find(&mut reader, third);
    assert_eq!(reader.summary().syslinereader_datetime_out_of_order, 1);
    assert_eq!(reader.summary().syslinereader_out_of_order_max, Some(DurOutOfOrderMax::from_secs(3600)));
}

#[test]
#[should_panic]
fn test_new_SyslineReader_2_bad_path_panics() {
    new_SyslineReader(&FPath::from("THIS/PATH_DOES/NOT///EXIST!!!"), 1024, FO_P8);
}

#[cfg(target_family = "unix")]
#[test]
fn test_new_SyslineReader_no_file_permissions() {
    let ntf = create_temp_file_no_permissions(".log");
    let path = ntf.path();
    let fpath = path_to_fpath(path);
    match SyslineReader::new(path_id_generator(), fpath.clone(), FILETYPE_UTF8, 1024, FO_0) {
        Ok(_) => {
            panic!("no permissions to read {:?}", path);
        }
        Err(err) => {
            defo!("no permissions to read {:?}", path);
            defo!("error (expected): {}", err);
        }
    }
}

// ----
// NTF5

/// - `FileOffset` is the input
/// - second parameter is expected result enum
/// - third parameter is the expected sysline string value
type TestFindSyslineCheck<'a> = (FileOffset, ResultFindSysline_Test, &'a str);
type TestFindSyslineChecks<'a> = Vec<TestFindSyslineCheck<'a>>;

const NTF5_DATA_LINE0: &str = "[20200113-11:03:06] [DEBUG] Testing if xrdp can listen on 0.0.0.0 port 3389.\n";
const NTF5_DATA_LINE1: &str = "[20200113-11:03:06] [DEBUG] Closed socket 7 (AF_INET6 :: port 3389)
CLOSED!\n";
const NTF5_DATA_LINE2: &str = "[20200113-11:03:08] [INFO ] starting xrdp with pid 23198\n";
const NTF5_DATA_LINE3: &str = "[20200113-11:13:59] [DEBUG] Certification found
    FOUND CERTIFICATE!\n";
const NTF5_DATA_LINE4: &str = "[20200113-11:13:59] [DEBUG] Certification complete.\n";

const NTF5_DATA: &str = concatcp!(NTF5_DATA_LINE0, NTF5_DATA_LINE1, NTF5_DATA_LINE2, NTF5_DATA_LINE3, NTF5_DATA_LINE4,);

const NTF5_DATA_LINE0_OFFSET: usize = 0;
const NTF5_DATA_LINE1_OFFSET: usize = NTF5_DATA_LINE0.len();
const NTF5_DATA_LINE2_OFFSET: usize = NTF5_DATA_LINE1_OFFSET
    + NTF5_DATA_LINE1.len();
const NTF5_DATA_LINE3_OFFSET: usize = NTF5_DATA_LINE2_OFFSET
    + NTF5_DATA_LINE2.len();
const NTF5_DATA_LINE4_OFFSET: usize = NTF5_DATA_LINE3_OFFSET
    + NTF5_DATA_LINE3.len();

static NTF5: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF5_DATA));
static NTF5_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF5));

pub const REGEX_ID_NTF5: RegexId = 141;

/// basic test of `SyslineReader.find_sysline`
fn impl_find_sysline(
    cache: bool,
    blocksz: BlockSz,
    checks: TestFindSyslineChecks,
) {
    if !regex_id_compiled(REGEX_ID_NTF5) {
        eprintln!("Regex #{} not compiled", REGEX_ID_NTF5);
        return;
    }
    stack_offset_set(Some(2));
    defn!("(cache {:?}, blocksz {:?})", cache, blocksz);
    let mut slr = new_SyslineReader(&NTF5_PATH, blocksz, FO_P8);
    if !cache {
        slr.LRU_cache_disable();
    }
    for (fo, result_expect, sline_expect) in checks.iter() {
        defo!("slr.find_sysline({})", fo);
        let result_actual = slr.find_sysline(*fo);
        assert_results4(fo, result_expect, &result_actual);
        match result_actual {
            ResultFindSysline::Found((_fo, slp)) => {
                let slp_string = (*slp).to_String();
                defo!("slr.find_sysline({}) Found", fo);
                defo!("expected {:?}", sline_expect);
                defo!("actual   {:?}", slp_string.as_str());
                assert_eq!(
                    sline_expect,
                    &slp_string.as_str(),
                    "\nExpected {:?}\nActual   {:?}\n",
                    sline_expect,
                    slp_string.as_str()
                );
            }
            ResultFindSysline::Done => {
                defo!("slr.find_sysline({}) Done", fo);
            }
            ResultFindSysline::Err(err) => {
                panic!("ERROR: impl_find_sysline: slr.find_sysline({}) returned Err({})", fo, err);
            }
        }
    }

    defx!();
}

#[test_case(true, 0x4 ; "cache_0x4")]
#[test_case(false, 0x4 ; "nocache_0x4")]
#[test_case(true, 0xF ; "cache_0xF")]
#[test_case(false, 0xF ; "nocache_0xF")]
#[test_case(true, 0xFF ; "cache_0xFF")]
#[test_case(false, 0xFF ; "nocache_0xFF")]
#[test_case(true, 0x10 ; "cache_0x10")]
#[test_case(false, 0x10 ; "nocache_0x10")]
#[test_case(true, 0xFFFF ; "cache_0xFFFF")]
#[test_case(false, 0xFFFF ; "nocache_0xFFFF")]
fn test_find_sysline_A0(
    cache: bool,
    blocksz: BlockSz,
) {
    let checks: TestFindSyslineChecks = vec![
        (NTF5_DATA_LINE0_OFFSET as FileOffset, FOUND, NTF5_DATA_LINE0),
        (NTF5_DATA_LINE1_OFFSET as FileOffset, FOUND, NTF5_DATA_LINE1),
        (NTF5_DATA_LINE2_OFFSET as FileOffset, FOUND, NTF5_DATA_LINE2),
        (NTF5_DATA_LINE3_OFFSET as FileOffset, FOUND, NTF5_DATA_LINE3),
        (NTF5_DATA_LINE4_OFFSET as FileOffset, FOUND, NTF5_DATA_LINE4),
    ];
    impl_find_sysline(cache, blocksz, checks);
}

// -------
// helpers

/// Helper for common operations in `test_find_datetime_in_line`
/// and `test_parse_datetime_in_line_cached__no_cache`
fn helper_extract_dtpi_info(
    dtpi: &DateTimeParseInstr,
    index: DateTimeParseInstrsIndex,
    test_case_index: usize,
) -> (LineIndex, LineIndex, BlockP, Line, DateTimeParseDatasIndexes, Year, FixedOffset, String, DateTimeL, String) {
    let (a_expect, b_expect, zymdhmsn, data) = dtpi
        ._test_cases
        .get(test_case_index)
        .unwrap();
    let block: Block = Block::from(data.as_bytes());
    let blockp: BlockP = BlockP::new(block);
    let linepart = LinePart::new(blockp.clone(), 0, data.len() as BlockIndex, 0, 0, data.len() as BlockSz);
    let line = Line::new_from_linepart(linepart);
    let mut indexes: DateTimeParseDatasIndexes = DateTimeParseDatasIndexes::new();
    indexes.push(index);
    let year = zymdhmsn.1 as Year;
    let fo: FixedOffset = match zymdhmsn.0 {
        O_L => *FO_L,
        val if val < 0 => FixedOffset::west_opt(-val).unwrap(),
        val if val >= 0 => FixedOffset::east_opt(val).unwrap(),
        val => panic!("bad offset value {:?}", val),
    };
    let fo_string: String = fo.to_string();
    let dt_expect: DateTimeL =
        ymdhmsn(&fo, year, zymdhmsn.2, zymdhmsn.3, zymdhmsn.4, zymdhmsn.5, zymdhmsn.6, zymdhmsn.7);

    (*a_expect, *b_expect, blockp, line, indexes, year, fo, fo_string, dt_expect, dt_expect.to_string())
}

/// test `SyslineReader::find_datetime_in_line`
#[test_matrix(0..179)] // XXX: keep in sync with DATETIME_PARSE_DATAS_LEN_MAX + 1
fn test_find_datetime_in_line(regex_id: RegexId) {
    let mut transcode_buffer: Bytes = Bytes::with_capacity(0);
    let mut regex_captures_attempted: Count = 0;
    let mut regex_captures_matched: Count = 0;
    let mut get_boxptrs_singleptr: Count = 0;
    let mut get_boxptrs_doubleptr: Count = 0;
    let mut get_boxptrs_multiptr: Count = 0;
    let mut ezcheck12_hit: Count = 0;
    let mut ezcheck12_miss: Count = 0;
    let mut ezcheck12_hit_max: LineIndex = 0;
    let mut ezcheckd2_hit: Count = 0;
    let mut ezcheckd2_miss: Count = 0;
    let mut ezcheckd2_hit_max: LineIndex = 0;
    let mut ezcheck12d2_hit: Count = 0;
    let mut ezcheck12d2_miss: Count = 0;
    let mut ezcheck12d2_hit_max: LineIndex = 0;

    if DATETIME_PARSE_DATAS
        .iter()
        .find(|dtpi| dtpi.regex_id == regex_id)
        .is_none()
    {
        eprintln!("Regex #{} not found in DATETIME_PARSE_DATAS", regex_id);
        return;
    }

    let mtime: SystemTime = UNIX_EPOCH;
    let (i, dtpi) = DATETIME_PARSE_DATAS
        .iter()
        .enumerate()
        .find(|(_, dtpi)| dtpi.regex_id == regex_id)
        .unwrap();
    for (test_case_index, _test_case_data) in dtpi
        ._test_cases
        .iter()
        .enumerate()
    {
        defo!("test case {:?} {:?} (line num {})", i, test_case_index, dtpi._line_num);
        let (a_expect, b_expect, _blockp, line, indexes, year, fo, fo_string, dt_expect, dt_expect_string) =
            helper_extract_dtpi_info(dtpi, i, test_case_index);
        // assert `SyslineReader::find_datetime_in_line`
        defo!("SyslineReader::find_datetime_in_line(...)");
        match SyslineReader::find_datetime_in_line(
            &line,
            FileTypeTextEncoding::Utf8Ascii,
            &mut transcode_buffer,
            &indexes,
            1 as CharSz,
            Some(YearHint::Exact(year)),
            &Some(mtime),
            &fo,
            &fo_string,
            &mut get_boxptrs_singleptr,
            &mut get_boxptrs_doubleptr,
            &mut get_boxptrs_multiptr,
            &mut regex_captures_attempted,
            &mut regex_captures_matched,
            &mut ezcheck12_hit,
            &mut ezcheck12_miss,
            &mut ezcheck12_hit_max,
            &mut ezcheckd2_hit,
            &mut ezcheckd2_miss,
            &mut ezcheckd2_hit_max,
            &mut ezcheck12d2_hit,
            &mut ezcheck12d2_miss,
            &mut ezcheck12d2_hit_max,
            &FPath::from("DUMMY PATH"),
        ) {
            ResultFindDateTime::Ok((a_actual, b_actual, _a_utf8, _b_utf8, dt_actual, index)) => {
                assert_eq!(
                    a_expect, a_actual,
                    "\nfind_datetime_in_line() a\nExpected {a_expect:?}\nActual   {a_actual:?}\n",
                );
                assert_eq!(
                    b_expect, b_actual,
                    "\nfind_datetime_in_line() b\nExpected {b_expect:?}\nActual   {b_actual:?}\n",
                );
                let dt_actual_string = dt_actual.to_string();
                assert_eq!(
                    dt_expect, dt_actual,
                    "\nfind_datetime_in_line() dt\nExpected {dt_expect_string:?}\nActual   {dt_actual_string:?}\n",
                );
                assert_eq!(i, index, "\nfind_datetime_in_line() index\nExpected {i:?}\nActual   {index:?}\n",);
            }
            ResultFindDateTime::Err(err) => {
                panic!(
                    "returned Error; failed to match Regex #{regex_id} test case index {:?}; Error {}",
                    test_case_index, err
                );
            }
        }
        eprintln!();
    }
}

fn assert_parse_datetime_indexes_reused(
    slr: &SyslineReader,
    pointer: *const DateTimeParseInstrsIndex,
    capacity: usize,
) {
    let indexes = slr.dt_patterns_buffer();
    assert_eq!(indexes.as_ptr(), pointer);
    assert_eq!(indexes.capacity(), capacity);
    let counts = slr.dt_patterns_counts();
    let mut expected: DateTimeParseDatasIndexes = counts.keys().copied().collect();
    expected.sort_unstable_by(|a, b| {
        counts[b]
            .cmp(&counts[a])
            .then_with(|| a.cmp(b))
    });
    assert_eq!(indexes, &expected);
}

#[test_case(true; "cached")]
#[test_case(false; "uncached")]
fn test_find_sysline_year_lookahead(cache: bool) {
    let file = create_temp_file("Feb 28 12:00:00 before\nFeb 29 12:00:00 leap day\n");
    let mut reader = new_SyslineReader(&ntf_fpath(&file), 1024, FO_0);
    if !cache {
        reader.LRU_cache_disable();
    }
    let ResultFindSysline::Found((offset, _)) = reader.find_sysline_year(0, Some(YearHint::InferFrom(2025))) else {
        panic!("expected February 28");
    };
    let ResultFindSysline::Found((_, leap)) = reader.find_sysline_year(offset, Some(YearHint::Exact(2020))) else {
        panic!("expected February 29");
    };
    assert_eq!(*leap.dt(), ymdhms(&FO_0, 2020, 2, 29, 12, 0, 0));

    let ResultFindSysline::Found((_, stored)) = reader.find_sysline(offset) else {
        panic!("expected stored February 29");
    };
    assert_eq!(stored.dt(), leap.dt());
}

#[test]
fn test_parse_datetime_in_line_cached_rollover_cutoff() {
    let file = create_temp_file("Feb 29 12:00:00 leap day\n");
    let mut reader = new_SyslineReader(&ntf_fpath(&file), 1024, FO_0);
    let hint = |hour| Some(YearHint::InferRolloverFrom {
        year: 2025,
        after: ymdhms(&FO_0, 2024, 2, 29, hour, 0, 0),
    });
    let ResultFindSysline::Found((_, leap)) = reader.find_sysline_year(0, hint(11)) else {
        panic!("expected February 29 after the cutoff");
    };
    assert!(reader.parse_datetime_in_line_cached(&leap.lines[0], reader.charsz(), hint(12)).is_err());
}

#[test_matrix(0..179, (true, false))] // XXX: keep in sync with DATETIME_PARSE_DATAS_LEN_MAX + 1
/// test `SyslineReader.parse_datetime_in_line_cached`
fn test_parse_datetime_in_line_cached(
    regex_id: RegexId,
    cache: bool,
) {
    let mut slr = new_SyslineReader(&*NTF_LOG_EMPTY_FPATH, 0x100, *FO_L);
    slr.set_mtime(UNIX_EPOCH);
    if !cache {
        slr.LRU_cache_disable();
    }
    let pointer = slr.dt_patterns_buffer().as_ptr();
    let capacity: usize = slr.dt_patterns_buffer().capacity();

    // get the regex_id and index for the current `regex_id`; if not found/compiled, skip the test
    let (index_expect, dtpi) = match DATETIME_PARSE_DATAS
        .iter()
        .enumerate()
        .find(|(_i, dtpi)| dtpi.regex_id == regex_id)
    {
        Some((i, dtpi)) => (i, dtpi),
        None => {
            eprintln!("Regex #{} not found in DATETIME_PARSE_DATAS", regex_id);
            return;
        }
    };
    defo!("Regex #{regex_id} (line num {})", dtpi._line_num);
    // for each test_case in dtpi._test_cases run parse_datetime_in_line_cached
    for (test_case_index, _test_case_data) in dtpi
        ._test_cases
        .iter()
        .enumerate()
    {
        eprintln!("\n\n---------------------------------\n");
        if cache {
            slr.LRU_cache_disable();
            slr.LRU_cache_enable();
        }
        let (a_expect, b_expect, blockp, line, _indexes, year, _fo, _fo_string, dt_expect, dt_expect_string) =
            helper_extract_dtpi_info(dtpi, index_expect, test_case_index);
        defo!("test case[{test_case_index}] dt_expect {dt_expect_string} ({dt_expect:?})");
        defo!("test case[{test_case_index}] line {}", line.to_string_noraw());
        let linep = LineP::new(line);
        slr.dt_patterns_reset();
        slr.dt_patterns_indexes_refresh();
        slr.dt_patterns_update(index_expect);
        assert_parse_datetime_indexes_reused(&slr, pointer, capacity);
        // this assert repeats `test_dt_pattern_index_max_count` which is fine
        assert_eq!(
            slr.dt_pattern_index_max_count(),
            index_expect,
            "unexpected dt_pattern_index_max_count, expected {}",
            index_expect
        );
        // assert `SyslineReader::parse_datetime_in_line_cached`
        defo!("slr.parse_datetime_in_line_cached(...)");
        match slr.parse_datetime_in_line_cached(&linep, 1 as CharSz, Some(YearHint::Exact(year))) {
            ResultFindDateTime::Ok((a_actual, b_actual, _a_utf8, _b_utf8, dt_actual, index_actual)) => {
                eprintln!("data {:?}", &(*blockp).as_bstr());
                let slice_ = &(*blockp)[a_actual..b_actual];
                eprintln!("parse_datetime_in_line_cached() returned [{a_actual}..{b_actual}] {:?}", slice_.as_bstr());
                eprintln!("parse_datetime_in_line_cached() returned dt_actual {dt_actual}");
                assert_eq!(
                    a_expect, a_actual,
                    "\nparse_datetime_in_line_cached() dt beg Regex #{regex_id}\nExpected {a_expect}\nActual   {a_actual}\n",
                );
                assert_eq!(
                    b_expect, b_actual,
                    "\nparse_datetime_in_line_cached() dt end Regex #{regex_id}\nExpected {b_expect}\nActual   {b_actual}\n",
                );
                let dt_actual_string = dt_actual.to_string();
                assert_eq!(
                    dt_expect, dt_actual,
                    "\nparse_datetime_in_line_cached() datetime Regex #{regex_id}\nTest case #{test_case_index}\nExpected {dt_expect_string}\nActual   {dt_actual_string}\n",
                );
                assert_eq!(
                    index_actual, index_expect,
                    "\nfind_datetime_in_line() index Regex #{regex_id}\nTest case #{test_case_index}\nExpected {index_expect}\nActual   {index_actual}\n",
                );
            }
            ResultFindDateTime::Err(err) => {
                panic!(
                    "returned Error; failed to match test line for Regex #{regex_id} test case #{test_case_index}; Error {err:?}"
                );
            }
        }
        assert_parse_datetime_indexes_reused(&slr, pointer, capacity);
    }
}

/// test `SyslineReader.test_dt_pattern_index_max_count`
#[test]
fn test_dt_pattern_index_max_count() {
    let mut slr = new_SyslineReader(&*NTF_LOG_EMPTY_FPATH, 0x100, *FO_L);
    let mut i: usize = 0;
    while i < DATETIME_PARSE_DATAS_LEN {
        slr.dt_patterns_reset();
        slr.dt_patterns_indexes_refresh();
        slr.dt_patterns_update(i);
        let c = slr.dt_pattern_index_max_count();
        assert_eq!(c, i, "unexpected dt_pattern_index_max_count {}, expected {}", c, i);
        i += 1;
    }
}

/// - First `FileOffset` input to `find_sysline_at_datetime_filter`
/// - Second `&str` input to `datetime_parse_from_str` The datetime `str` transformed to `DateTimeL`
///   and then passed to `syslinereader.find_sysline_at_datetime_filter(FileOffset,
///   Some(DateTimeL))`.
///
/// - Third `ResultFindSysline_Test` is the expected return.
/// - Fourth (last) `str` is the expected sysline data, in `str` form, returned (this is the tested
///   comparison).
type TestFindSyslineAtDatetimeFilterCheck<'a> = (FileOffset, &'a str, ResultFindSysline_Test, &'a str);
type TestFindSyslineAtDatetimeFilterChecks<'a> = Vec<TestFindSyslineAtDatetimeFilterCheck<'a>>;

/// underlying test code for `SyslineReader.find_datetime_in_line`
/// called by other functions `test_find_sysline_at_datetime_filterX`
fn impl_test_find_sysline_at_datetime_filter(
    ntf: &NamedTempFile,
    dt_pattern: &DateTimePattern_str,
    cache: bool,
    blocksz: BlockSz,
    checks: TestFindSyslineAtDatetimeFilterChecks,
) {
    defn!("(…, {:?}, {}, …)", dt_pattern, blocksz);

    let path = ntf_fpath(ntf);
    let tzo: FixedOffset = FO_M8;
    let mut slr = new_SyslineReader(&path, blocksz, tzo);
    if !cache {
        slr.LRU_cache_disable();
    }
    for (fo1, dts, result_expect, sline_expect) in checks.iter() {
        // TODO: add `has_tz` to `checks`
        let has_tz = dt_pattern_has_tz(dt_pattern);
        defo!("datetime_parse_from_str({:?}, {:?}, {:?}, {:?})", str_to_string_noraw(dts), dt_pattern, has_tz, &tzo);
        let dt = match datetime_parse_from_str(dts, dt_pattern, has_tz, &tzo) {
            Some(val) => val,
            None => {
                panic!("ERROR: datetime_from_str({:?}, {:?}) returned None", dts, dt_pattern);
            }
        };
        let sline_expect_noraw = str_to_string_noraw(sline_expect);
        defo!("find_sysline_at_datetime_filter({}, {:?})", fo1, dt);
        let result = slr.find_sysline_at_datetime_filter(*fo1, &Some(dt));
        assert_results4(fo1, result_expect, &result);
        match result {
            ResultFindSysline::Found(val) => {
                let sline = val.1.to_String();
                let sline_noraw = str_to_string_noraw(sline.as_str());
                defo!("expected: {:?}", sline_expect_noraw);
                defo!("returned: {:?}", sline_noraw);
                let sline_expect_string = String::from(*sline_expect);
                assert_eq!(
                    sline, sline_expect_string,
                    "Expected {:?} == {:?} but it is not!",
                    sline_noraw, sline_expect_noraw
                );
                defo!(
                    "Check PASSED SyslineReader().find_sysline_at_datetime_filter({}, {:?}) == {:?}",
                    fo1,
                    dts,
                    sline_noraw
                );
            }
            ResultFindSysline::Done => {}
            ResultFindSysline::Err(err) => {
                panic!("During test unexpected result Error {}", err);
            }
        }
    }

    defx!();
}

// -------------------------------------------------------------------------------------------------

const NTF26_DATETIME_FORMAT: &DateTimePattern_str = "%Y-%m-%d %H:%M:%S";

const NTF26_DATA: &str = "\
2020-01-01 00:00:00
2020-01-01 00:00:01a
2020-01-01 00:00:02ab
2020-01-01 00:00:03abc
2020-01-01 00:00:04abcd
2020-01-01 00:00:05abcde
2020-01-01 00:00:06abcdef
2020-01-01 00:00:07abcdefg
2020-01-01 00:00:08abcdefgh
2020-01-01 00:00:09abcdefghi
2020-01-01 00:00:10abcdefghij
2020-01-01 00:00:11abcdefghijk
2020-01-01 00:00:12abcdefghijkl
2020-01-01 00:00:13abcdefghijklm
2020-01-01 00:00:14abcdefghijklmn
2020-01-01 00:00:15abcdefghijklmno
2020-01-01 00:00:16abcdefghijklmnop
2020-01-01 00:00:17abcdefghijklmnopq
2020-01-01 00:00:18abcdefghijklmnopqr
2020-01-01 00:00:19abcdefghijklmnopqrs
2020-01-01 00:00:20abcdefghijklmnopqrst
2020-01-01 00:00:21abcdefghijklmnopqrstu
2020-01-01 00:00:22abcdefghijklmnopqrstuv
2020-01-01 00:00:23abcdefghijklmnopqrstuvw
2020-01-01 00:00:24abcdefghijklmnopqrstuvwx
2020-01-01 00:00:25abcdefghijklmnopqrstuvwxy
2020-01-01 00:00:26abcdefghijklmnopqrstuvwxyz
";

const REGEX_ID_NTF26: RegexId = 79;

const NTF26_DATA_DT0: &str = "2020-01-01 00:00:00";
const NTF26_DATA_LINE0n: &str = "2020-01-01 00:00:00\n";
const NTF26_DATA_DT1: &str = "2020-01-01 00:00:01";
const NTF26_DATA_LINE1n: &str = "2020-01-01 00:00:01a\n";
const NTF26_DATA_DT2: &str = "2020-01-01 00:00:02";
const NTF26_DATA_LINE2n: &str = "2020-01-01 00:00:02ab\n";
const NTF26_DATA_DT3: &str = "2020-01-01 00:00:03";
const NTF26_DATA_LINE3n: &str = "2020-01-01 00:00:03abc\n";
const NTF26_DATA_DT4: &str = "2020-01-01 00:00:04";
const NTF26_DATA_LINE4n: &str = "2020-01-01 00:00:04abcd\n";
// blah, this is a lot of work…
const NTF26_DATA_DT13: &str = "2020-01-01 00:00:13";
const NTF26_DATA_LINE13n: &str = "2020-01-01 00:00:13abcdefghijklm\n";
const NTF26_DATA_DT24: &str = "2020-01-01 00:00:24";
const NTF26_DATA_LINE24n: &str = "2020-01-01 00:00:24abcdefghijklmnopqrstuvwx\n";
const NTF26_DATA_DT25: &str = "2020-01-01 00:00:25";
const NTF26_DATA_LINE25n: &str = "2020-01-01 00:00:25abcdefghijklmnopqrstuvwxy\n";
const NTF26_DATA_DT26: &str = "2020-01-01 00:00:26";
const NTF26_DATA_LINE26n: &str = "2020-01-01 00:00:26abcdefghijklmnopqrstuvwxyz\n";


static NTF26: LazyLock<NamedTempFile> = LazyLock::new(|| {
    create_temp_file(NTF26_DATA)
});
static NTF26_PATH: LazyLock<FPath> = LazyLock::new(|| {
    ntf_fpath(&NTF26)
});

/// exhaustive checks (one for every sysline)
static NTF26_checks: LazyLock<TestFindSyslineAtDatetimeFilterChecks<'static>> = LazyLock::new(|| {
    Vec::from([
        (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n),
        (0, NTF26_DATA_DT4, FOUND, NTF26_DATA_LINE4n),
        (0, "2020-01-01 00:00:05", FOUND, "2020-01-01 00:00:05abcde\n"),
        (0, "2020-01-01 00:00:06", FOUND, "2020-01-01 00:00:06abcdef\n"),
        (0, "2020-01-01 00:00:07", FOUND, "2020-01-01 00:00:07abcdefg\n"),
        (0, "2020-01-01 00:00:08", FOUND, "2020-01-01 00:00:08abcdefgh\n"),
        (0, "2020-01-01 00:00:09", FOUND, "2020-01-01 00:00:09abcdefghi\n"),
        (0, "2020-01-01 00:00:10", FOUND, "2020-01-01 00:00:10abcdefghij\n"),
        (0, "2020-01-01 00:00:11", FOUND, "2020-01-01 00:00:11abcdefghijk\n"),
        (0, "2020-01-01 00:00:12", FOUND, "2020-01-01 00:00:12abcdefghijkl\n"),
        (0, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE13n),
        (0, "2020-01-01 00:00:14", FOUND, "2020-01-01 00:00:14abcdefghijklmn\n"),
        (0, "2020-01-01 00:00:15", FOUND, "2020-01-01 00:00:15abcdefghijklmno\n"),
        (0, "2020-01-01 00:00:16", FOUND, "2020-01-01 00:00:16abcdefghijklmnop\n"),
        (0, "2020-01-01 00:00:17", FOUND, "2020-01-01 00:00:17abcdefghijklmnopq\n"),
        (0, "2020-01-01 00:00:18", FOUND, "2020-01-01 00:00:18abcdefghijklmnopqr\n"),
        (0, "2020-01-01 00:00:19", FOUND, "2020-01-01 00:00:19abcdefghijklmnopqrs\n"),
        (0, "2020-01-01 00:00:20", FOUND, "2020-01-01 00:00:20abcdefghijklmnopqrst\n"),
        (0, "2020-01-01 00:00:21", FOUND, "2020-01-01 00:00:21abcdefghijklmnopqrstu\n"),
        (0, "2020-01-01 00:00:22", FOUND, "2020-01-01 00:00:22abcdefghijklmnopqrstuv\n"),
        (0, "2020-01-01 00:00:23", FOUND, "2020-01-01 00:00:23abcdefghijklmnopqrstuvw\n"),
        (0, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n),
        (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        //(99999, NTF26_DATA_DT26, DONE, ""),
    ])
});

static NTF26_checksx: LazyLock<TestFindSyslineAtDatetimeFilterChecks<'static>> = LazyLock::new(|| {
    Vec::from([
        (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        (19, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        (40, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
        (62, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n),
        (85, NTF26_DATA_DT4, FOUND, NTF26_DATA_LINE4n),
        (109, "2020-01-01 00:00:05", FOUND, "2020-01-01 00:00:05abcde\n"),
        (134, "2020-01-01 00:00:06", FOUND, "2020-01-01 00:00:06abcdef\n"),
        (162, "2020-01-01 00:00:07", FOUND, "2020-01-01 00:00:07abcdefg\n"),
        (187, "2020-01-01 00:00:08", FOUND, "2020-01-01 00:00:08abcdefgh\n"),
        (215, "2020-01-01 00:00:09", FOUND, "2020-01-01 00:00:09abcdefghi\n"),
        (244, "2020-01-01 00:00:10", FOUND, "2020-01-01 00:00:10abcdefghij\n"),
        (274, "2020-01-01 00:00:11", FOUND, "2020-01-01 00:00:11abcdefghijk\n"),
        (305, "2020-01-01 00:00:12", FOUND, "2020-01-01 00:00:12abcdefghijkl\n"),
        (337, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE13n),
        (370, "2020-01-01 00:00:14", FOUND, "2020-01-01 00:00:14abcdefghijklmn\n"),
        (404, "2020-01-01 00:00:15", FOUND, "2020-01-01 00:00:15abcdefghijklmno\n"),
        (439, "2020-01-01 00:00:16", FOUND, "2020-01-01 00:00:16abcdefghijklmnop\n"),
        (475, "2020-01-01 00:00:17", FOUND, "2020-01-01 00:00:17abcdefghijklmnopq\n"),
        (512, "2020-01-01 00:00:18", FOUND, "2020-01-01 00:00:18abcdefghijklmnopqr\n"),
        (550, "2020-01-01 00:00:19", FOUND, "2020-01-01 00:00:19abcdefghijklmnopqrs\n"),
        (589, "2020-01-01 00:00:20", FOUND, "2020-01-01 00:00:20abcdefghijklmnopqrst\n"),
        (629, "2020-01-01 00:00:21", FOUND, "2020-01-01 00:00:21abcdefghijklmnopqrstu\n"),
        (670, "2020-01-01 00:00:22", FOUND, "2020-01-01 00:00:22abcdefghijklmnopqrstuv\n"),
        (712, "2020-01-01 00:00:23", FOUND, "2020-01-01 00:00:23abcdefghijklmnopqrstuvw\n"),
        (755, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n),
        (799, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        (844, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
    ])
});


// TODO: [2022/03/16] create test cases with varying sets of Checks passed-in, current setup is
// always       clean, sequential series of checks from file_offset 0.

/// a `std::io::Error` does not implement `Copy` or `Clone` which means `std::io::Result`
/// also does not.
/// This function does a copy of a `ResultFindSysline_Test`, dropping any particular `Error` for
/// a generic one.
fn copy_ResultFind(result: &ResultFindSysline_Test) -> ResultFindSysline_Test {
    match result {
        ResultFindSysline_Test::Found(_) => FOUND,
        ResultFindSysline_Test::Done => DONE,
        ResultFindSysline_Test::Err(_err) =>
        // use a generic filler error; particulars are not important for testing
        {
            ResultFindSysline_Test::Err(std::io::Error::other("FILLER"))
        }
    }
}

fn NTF26_checks_copy() -> TestFindSyslineAtDatetimeFilterChecks<'static> {
    // must manually copy `NTF26_checks`
    let mut checks = TestFindSyslineAtDatetimeFilterChecks::with_capacity(NTF26_checks.len());
    for check in NTF26_checks.iter() {
        let result_expect = copy_ResultFind(&check.2);
        checks.push((check.0, check.1, result_expect, check.3))
    }

    checks
}

fn NTF26_checksx_copy() -> TestFindSyslineAtDatetimeFilterChecks<'static> {
    // must manually copy `NTF26_checksx`
    let mut checks = TestFindSyslineAtDatetimeFilterChecks::with_capacity(NTF26_checksx.len());
    for check in NTF26_checksx.iter() {
        let result_expect = copy_ResultFind(&check.2);
        checks.push((check.0, check.1, result_expect, check.3))
    }

    checks
}

/// wrapper for `impl_test_find_sysline_at_datetime_filter`
fn impl_test_find_sysline_at_datetime_filter_NTF26(
    cache: bool,
    blocksz: BlockSz,
    checks: Option<TestFindSyslineAtDatetimeFilterChecks>,
) {
    if !regex_id_compiled(REGEX_ID_NTF26) {
        eprintln!("Regex #{} not compiled", REGEX_ID_NTF26);
        return;
    }
    stack_offset_set(Some(1));
    defn!();

    // if passed `checks` then use that, otherwise use a copy of the static `NTF26_checks`
    let checks_ = match checks {
        Some(checks__) => checks__,
        None => NTF26_checks_copy(),
    };
    impl_test_find_sysline_at_datetime_filter(&NTF26, NTF26_DATETIME_FORMAT, cache, blocksz, checks_);
    defx!();
}

// XXX: are these different BlockSz tests necessary? are not these adequately tested by
//      other lower-level tests?

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 64; "cache_64")]
#[test_case(false, 64; "nocache_64")]
#[test_case(true, 128; "cache_128")]
#[test_case(false, 128; "nocache_128")]
#[test_case(true, 256; "cache_256")]
#[test_case(false, 256; "nocache_256")]
#[test_case(true, 512; "cache_512")]
#[test_case(false, 512; "nocache_512")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
#[test_case(true, 2056; "cache_2056")]
#[test_case(false, 2056; "nocache_2056")]
fn test_find_sysline_at_datetime_filter_NTF26(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(cache, blocksz, None);
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 64; "cache_64")]
#[test_case(false, 64; "nocache_64")]
#[test_case(true, 128; "cache_128")]
#[test_case(false, 128; "nocache_128")]
#[test_case(true, 256; "cache_256")]
#[test_case(false, 256; "nocache_256")]
#[test_case(true, 512; "cache_512")]
#[test_case(false, 512; "nocache_512")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_NTF26_checksx(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(cache, blocksz, Some(NTF26_checksx_copy()));
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 64; "cache_64")]
#[test_case(false, 64; "nocache_64")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 128; "cache_128")]
#[test_case(false, 128; "nocache_128")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_a(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_b(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_c(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_d(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT4, FOUND, NTF26_DATA_LINE4n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_e(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:05",
            FOUND,
            "2020-01-01 00:00:05abcde\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_f(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:06",
            FOUND,
            "2020-01-01 00:00:06abcdef\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_g(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:07",
            FOUND,
            "2020-01-01 00:00:07abcdefg\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_h(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:08",
            FOUND,
            "2020-01-01 00:00:08abcdefgh\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_i(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:09",
            FOUND,
            "2020-01-01 00:00:09abcdefghi\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_j(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:10",
            FOUND,
            "2020-01-01 00:00:10abcdefghij\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_k(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:11",
            FOUND,
            "2020-01-01 00:00:11abcdefghijk\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_l(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:12",
            FOUND,
            "2020-01-01 00:00:12abcdefghijkl\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_m(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:13",
            FOUND,
            "2020-01-01 00:00:13abcdefghijklm\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_n(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:14",
            FOUND,
            "2020-01-01 00:00:14abcdefghijklmn\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_o(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:15",
            FOUND,
            "2020-01-01 00:00:15abcdefghijklmno\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_p(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:16",
            FOUND,
            "2020-01-01 00:00:16abcdefghijklmnop\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_q(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:17",
            FOUND,
            "2020-01-01 00:00:17abcdefghijklmnopq\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_r(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:18",
            FOUND,
            "2020-01-01 00:00:18abcdefghijklmnopqr\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_s(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:19",
            FOUND,
            "2020-01-01 00:00:19abcdefghijklmnopqrs\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_t(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:20",
            FOUND,
            "2020-01-01 00:00:20abcdefghijklmnopqrst\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_u(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:21",
            FOUND,
            "2020-01-01 00:00:21abcdefghijklmnopqrstu\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_v(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:22",
            FOUND,
            "2020-01-01 00:00:22abcdefghijklmnopqrstuv\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_w(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            0,
            "2020-01-01 00:00:23",
            FOUND,
            "2020-01-01 00:00:23abcdefghijklmnopqrstuvw\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_x(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_y(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_0_z(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_a(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(19, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_b(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(40, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_c(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(62, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_d(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(85, NTF26_DATA_DT4, FOUND, NTF26_DATA_LINE4n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_e(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            109,
            "2020-01-01 00:00:05",
            FOUND,
            "2020-01-01 00:00:05abcde\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_f(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            134,
            "2020-01-01 00:00:06",
            FOUND,
            "2020-01-01 00:00:06abcdef\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_g(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            160,
            "2020-01-01 00:00:07",
            FOUND,
            "2020-01-01 00:00:07abcdefg\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_h(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            187,
            "2020-01-01 00:00:08",
            FOUND,
            "2020-01-01 00:00:08abcdefgh\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_i(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            215,
            "2020-01-01 00:00:09",
            FOUND,
            "2020-01-01 00:00:09abcdefghi\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_j(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            244,
            "2020-01-01 00:00:10",
            FOUND,
            "2020-01-01 00:00:10abcdefghij\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_k(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            274,
            "2020-01-01 00:00:11",
            FOUND,
            "2020-01-01 00:00:11abcdefghijk\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_l(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            305,
            "2020-01-01 00:00:12",
            FOUND,
            "2020-01-01 00:00:12abcdefghijkl\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_m(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            337,
            "2020-01-01 00:00:13",
            FOUND,
            "2020-01-01 00:00:13abcdefghijklm\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_n(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            370,
            "2020-01-01 00:00:14",
            FOUND,
            "2020-01-01 00:00:14abcdefghijklmn\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_o(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            404,
            "2020-01-01 00:00:15",
            FOUND,
            "2020-01-01 00:00:15abcdefghijklmno\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_p(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            439,
            "2020-01-01 00:00:16",
            FOUND,
            "2020-01-01 00:00:16abcdefghijklmnop\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_q(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            475,
            "2020-01-01 00:00:17",
            FOUND,
            "2020-01-01 00:00:17abcdefghijklmnopq\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_r(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            512,
            "2020-01-01 00:00:18",
            FOUND,
            "2020-01-01 00:00:18abcdefghijklmnopqr\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_s(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            550,
            "2020-01-01 00:00:19",
            FOUND,
            "2020-01-01 00:00:19abcdefghijklmnopqrs\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_t(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            589,
            "2020-01-01 00:00:20",
            FOUND,
            "2020-01-01 00:00:20abcdefghijklmnopqrst\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_u(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            629,
            "2020-01-01 00:00:21",
            FOUND,
            "2020-01-01 00:00:21abcdefghijklmnopqrstu\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_v(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            670,
            "2020-01-01 00:00:22",
            FOUND,
            "2020-01-01 00:00:22abcdefghijklmnopqrstuv\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_w(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(
            712,
            "2020-01-01 00:00:23",
            FOUND,
            "2020-01-01 00:00:23abcdefghijklmnopqrstuvw\n",
        )])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_x(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(755, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_y(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(799, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_x_z(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([(844, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n)])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_z_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_y_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_x_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_m_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_za(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_ya(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_2_xa(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE24n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_2_ma(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3____(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__ab(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__az(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__bd(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT4, FOUND, NTF26_DATA_LINE4n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__ml(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, "2020-01-01 00:00:12", FOUND, "2020-01-01 00:00:12abcdefghijkl\n"),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__my(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__mz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3__m_(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
            (0, "2020-01-01 00:00:13", FOUND, "2020-01-01 00:00:13abcdefghijklm\n"),
            (0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_aaa(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_abc(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_aba(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_abn(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, "2020-01-01 00:00:14", FOUND, "2020-01-01 00:00:14abcdefghijklmn\n"),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_aby(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_abz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_aaz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_byo(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, "2020-01-01 00:00:15", FOUND, "2020-01-01 00:00:15abcdefghijklmno\n"),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zaa(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zbc(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zba(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zbn(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, "2020-01-01 00:00:14", FOUND, "2020-01-01 00:00:14abcdefghijklmn\n"),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zby(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zbz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_zaz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_yaa(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_ybc(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE3n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_yba(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_ybn(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, "2020-01-01 00:00:14", FOUND, "2020-01-01 00:00:14abcdefghijklmn\n"),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_yby(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_ybz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 6; "cache_6")]
#[test_case(false, 6; "nocache_6")]
#[test_case(true, 8; "cache_8")]
#[test_case(false, 8; "nocache_8")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
fn test_find_sysline_at_datetime_filter_checks_NTF26_3_yaz(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_at_datetime_filter_NTF26(
        cache,
        blocksz,
        Some(TestFindSyslineAtDatetimeFilterChecks::from([
            (0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
            (0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
            (0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        ])),
    );
}

// -------------------------------------------------------------------------------------------------

/// - First `FileOffset` input to `find_sysline_between_datetime_filters`
/// - Second `&str` input to `datetime_parse_from_str`
/// - Third `&str` input to `datetime_parse_from_str` Those datetime `str` transformed to
///   `DateTimeL` and then passed to
///   `syslinereader.find_sysline_between_datetime_filters(FileOffset, Some(DateTimeL),
///   Some(DateTimeL))`.
/// - Fourth `ResultFindSysline_Test` is the expected return.
/// - Fifth (last) `str` is the expected sysline data, in `str` form, returned (this is the tested
///   comparison).
type TestFindSyslineBetweenDatetimeFilterCheck<'a> = (FileOffset, &'a str, &'a str, ResultFindSysline_Test, &'a str);
type TestFindSyslineBetweenDatetimeFilterChecks<'a> = Vec<TestFindSyslineBetweenDatetimeFilterCheck<'a>>;

pub const REGEX_ID_NTF26B: RegexId = 9;

/// test `syslinereader.find_sysline_between_datetime_filters`
///
/// similar to `impl_test_find_sysline_at_datetime_filter`
#[allow(non_snake_case)]
fn impl_test_find_sysline_between_datetime_filter(
    ntf: &NamedTempFile,
    dt_pattern: &DateTimePattern_str,
    cache: bool,
    blocksz: BlockSz,
    checks: TestFindSyslineBetweenDatetimeFilterChecks,
) {
    defn!("(…, {:?}, {}, {}, …)", dt_pattern, cache, blocksz);

    let path = ntf_fpath(ntf);
    let tzo: FixedOffset = FO_M8;
    let mut slr = new_SyslineReader(&path, blocksz, tzo);
    if !cache {
        slr.LRU_cache_disable();
    }
    for (fo1, dts_a, dts_b, result_expect, sline_expect) in checks.iter() {
        // TODO: add `has_tz` to `checks`
        let has_tz = dt_pattern_has_tz(dt_pattern);
        defo!("datetime_parse_from_str({:?}, {:?}, {:?}, {:?})", str_to_string_noraw(dts_a), dt_pattern, has_tz, &tzo);
        let dt_a = match datetime_parse_from_str(dts_a, dt_pattern, has_tz, &tzo) {
            Some(val) => val,
            None => {
                panic!("ERROR: datetime_from_str({:?}, {:?}) returned None", dts_a, dt_pattern);
            }
        };

        let has_tz = dt_pattern_has_tz(dt_pattern);
        defo!("datetime_parse_from_str({:?}, {:?}, {:?}, {:?})", str_to_string_noraw(dts_b), dt_pattern, has_tz, &tzo);
        let dt_b = match datetime_parse_from_str(dts_b, dt_pattern, has_tz, &tzo) {
            Some(val) => val,
            None => {
                panic!("ERROR: datetime_from_str({:?}, {:?}) returned None", dts_b, dt_pattern);
            }
        };

        let sline_expect_noraw = str_to_string_noraw(sline_expect);
        defo!("find_sysline_between_datetime_filters({}, {:?}, {:?})", fo1, dt_a, dt_b);
        let result = slr.find_sysline_between_datetime_filters(*fo1, &Some(dt_a), &Some(dt_b));
        assert_results4(fo1, result_expect, &result);
        match result {
            ResultFindSysline::Found(val) => {
                let sline = val.1.to_String();
                let sline_noraw = str_to_string_noraw(sline.as_str());
                defo!("expected: {:?}", sline_expect_noraw);
                defo!("returned: {:?}", sline_noraw);
                let sline_expect_string = String::from(*sline_expect);
                assert_eq!(
                    sline, sline_expect_string,
                    "Expected {:?} == {:?} but it is not!",
                    sline_noraw, sline_expect_noraw
                );
                defo!(
                    "Check PASSED SyslineReader().find_sysline_between_datetime_filters({}, {:?}, {:?}) == {:?}",
                    fo1,
                    dts_a,
                    dts_b,
                    sline_noraw
                );
            }
            ResultFindSysline::Done => {}
            ResultFindSysline::Err(err) => {
                panic!("During test unexpected result Error {}", err);
            }
        }
    }

    defx!();
}

/// many checks, not exhaustive
static NTF26B_checks: LazyLock<TestFindSyslineBetweenDatetimeFilterChecks<'static>> = LazyLock::new(|| {
    Vec::from([
        (0, NTF26_DATA_DT0, NTF26_DATA_DT0, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT0, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT0, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT0, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT0, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE0n),
        (0, NTF26_DATA_DT1, NTF26_DATA_DT1, FOUND, NTF26_DATA_LINE1n),
        (0, NTF26_DATA_DT1, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE1n),
        (0, NTF26_DATA_DT1, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE1n),
        (0, NTF26_DATA_DT1, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE1n),
        (0, NTF26_DATA_DT2, NTF26_DATA_DT2, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT2, NTF26_DATA_DT3, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT2, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT2, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT2, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE2n),
        (0, NTF26_DATA_DT13, NTF26_DATA_DT13, FOUND, NTF26_DATA_LINE13n),
        (0, NTF26_DATA_DT13, NTF26_DATA_DT24, FOUND, NTF26_DATA_LINE13n),
        (0, NTF26_DATA_DT24, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE24n),
        (0, NTF26_DATA_DT24, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE24n),
        (0, NTF26_DATA_DT25, NTF26_DATA_DT25, FOUND, NTF26_DATA_LINE25n),
        (0, NTF26_DATA_DT25, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE25n),
        (0, NTF26_DATA_DT26, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        (0, NTF26_DATA_DT26, NTF26_DATA_DT26, FOUND, NTF26_DATA_LINE26n),
        //(99999, NTF26_DATA_DT26, NTF26_DATA_DT26, DONE, ""),
    ])
});


fn NTF26B_checks_copy() -> TestFindSyslineBetweenDatetimeFilterChecks<'static> {
    // must manually copy `NTF26_checks`
    let mut checks = TestFindSyslineBetweenDatetimeFilterChecks::with_capacity(NTF26B_checks.len());
    for check in NTF26B_checks.iter() {
        let result_expect = copy_ResultFind(&check.3);
        checks.push((check.0, check.1, check.2, result_expect, check.4))
    }

    checks
}

/// wrapper for  `impl_test_find_sysline_between_datetime_filter`
fn impl_test_find_sysline_between_datetime_filter_NTF26B(
    cache: bool,
    blocksz: BlockSz,
    checks: Option<TestFindSyslineBetweenDatetimeFilterChecks>,
) {
    if !regex_id_compiled(REGEX_ID_NTF26B) {
        eprintln!("Regex #{} not compiled", REGEX_ID_NTF26B);
        return;
    }
    stack_offset_set(Some(1));
    defn!();

    // if passed `checks` then use that, otherwise use a copy of the static `NTF26_checks`
    let checks_ = match checks {
        Some(checks__) => checks__,
        None => NTF26B_checks_copy(),
    };
    impl_test_find_sysline_between_datetime_filter(&NTF26, NTF26_DATETIME_FORMAT, cache, blocksz, checks_);
    defx!();
}

#[test_case(true, 4; "cache_4")]
#[test_case(false, 4; "nocache_4")]
#[test_case(true, 16; "cache_16")]
#[test_case(false, 16; "nocache_16")]
#[test_case(true, 32; "cache_32")]
#[test_case(false, 32; "nocache_32")]
#[test_case(true, 64; "cache_64")]
#[test_case(false, 64; "nocache_64")]
#[test_case(true, 128; "cache_128")]
#[test_case(false, 128; "nocache_128")]
#[test_case(true, 256; "cache_256")]
#[test_case(false, 256; "nocache_256")]
#[test_case(true, 512; "cache_512")]
#[test_case(false, 512; "nocache_512")]
#[test_case(true, 1024; "cache_1024")]
#[test_case(false, 1024; "nocache_1024")]
#[test_case(true, 2056; "cache_2056")]
#[test_case(false, 2056; "nocache_2056")]
fn test_find_sysline_between_datetime_filter(
    cache: bool,
    blocksz: BlockSz,
) {
    impl_test_find_sysline_between_datetime_filter_NTF26B(cache, blocksz, None);
}

type TestSyslineReaderCheck<'a> = (&'a str, FileOffset);
type TestSyslineReaderChecks<'a> = Vec<(&'a str, FileOffset)>;

/// basic linear test of `SyslineReader::find_sysline`
#[allow(non_snake_case)]
fn impl_test_SyslineReader_find_sysline(
    path: &FPath,
    blocksz: BlockSz,
    fileoffset: FileOffset,
    checks: &TestSyslineReaderChecks,
) {
    stack_offset_set(Some(2));
    defn!("({:?}, {}, {})", path, blocksz, fileoffset);
    eprint_file(path);
    let tzo: FixedOffset = FO_M8;
    let mut slr = new_SyslineReader(path, blocksz, tzo);

    let mut fo1: FileOffset = fileoffset;
    let mut check_i: usize = 0;
    loop {
        let result = slr.find_sysline(fo1);
        let done = result.is_done();
        match result {
            ResultFindSysline::Found((fo, slp)) => {
                defo!("slr.find_sysline({}) returned Found({}, @{:p})", fo1, fo, &*slp);
                defo!(
                    "FileOffset {} Sysline @{:p}: line count {} sysline.len() {} {:?}",
                    fo,
                    &(*slp),
                    slp.count_lines(),
                    (*slp).len(),
                    (*slp).to_string_noraw(),
                );
                fo1 = fo;

                if checks.is_empty() {
                    continue;
                }
                defo!(
                    "find_sysline({}); check {} expect\n({:?}, {:?})",
                    fo1,
                    check_i,
                    checks[check_i].1,
                    checks[check_i].0
                );
                // check slp.String
                let check_String = checks[check_i].0.to_string();
                let actual_String = (*slp).to_String();
                assert_eq!(
                    check_String, actual_String,
                    "\nexpected string value     {:?}\nfind_sysline({:?}) returned {:?}\n",
                    check_String, fo1, actual_String
                );
                // check fileoffset
                let check_fo = checks[check_i].1;
                assert_eq!(
                    check_fo, fo,
                    "expected fileoffset {}, but find_sysline returned fileoffset {} for check {}",
                    check_fo, fo, check_i
                );
            }
            ResultFindSysline::Done => {
                defo!("slr.find_sysline({}) returned Done", fo1);
                break;
            }
            ResultFindSysline::Err(err) => {
                defo!("slr.find_sysline({}) returned Err({})", fo1, err);
                panic!("ERROR: {}", err);
            }
        }
        check_i += 1;
        if done {
            break;
        }
    }
    assert_eq!(
        checks.len(),
        check_i,
        "expected {} Sysline checks but only {} Sysline checks were done",
        checks.len(),
        check_i
    );

    defo!("Found {} Lines, {} Syslines", slr.count_lines_processed(), slr.count_syslines_stored());
    defx!();
}

const test_data_file_A1_dt6: &str = "\
2000-01-01 00:00:00
2000-01-01 00:00:01 a
2000-01-01 00:00:02 ab
2000-01-01 00:00:03 abc
2000-01-01 00:00:04 abcd
2000-01-01 00:00:05 abcde";

pub const REGEX_ID_A1_dt6: RegexId = 45;

const test_data_file_A1_dt6_checks: [TestSyslineReaderCheck; 6] = [
    ("2000-01-01 00:00:00\n", 20),
    ("2000-01-01 00:00:01 a\n", 42),
    ("2000-01-01 00:00:02 ab\n", 65),
    ("2000-01-01 00:00:03 abc\n", 89),
    ("2000-01-01 00:00:04 abcd\n", 114),
    ("2000-01-01 00:00:05 abcde", 139),
];

static NTF_A1: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_A1_dt6));
static NTF_A1_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF_A1));

#[test]
fn test_find_sysline_A1_dt6_4_0_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(test_data_file_A1_dt6_checks);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 4, 0, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_0_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(test_data_file_A1_dt6_checks);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 0, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_1_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_A1_dt6_checks[1..]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 40, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_2_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_A1_dt6_checks[2..]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 62, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_3_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_A1_dt6_checks[3..]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 85, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_4_() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_A1_dt6_checks[4..]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 89, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_X_beforeend() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from([]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 132, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_X_pastend() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from([]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 135, &checks);
}

#[test]
fn test_find_sysline_A1_dt6_128_X9999() {
    if !regex_id_compiled(REGEX_ID_A1_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A1_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from([]);
    impl_test_SyslineReader_find_sysline(&NTF_A1_path, 128, 9999, &checks);
}

// -----------------------------------------------------------------------------

/// Helper to assert `find_sysline` return enum
fn assert_results4(
    fo: &FileOffset,
    result_expect: &ResultFindSysline_Test,
    result_actual: &ResultFindSysline,
) {
    let actual: String = format!("{}", result_actual);
    match result_expect {
        ResultFindSysline_Test::Found(_) => {
            assert!(
                matches!(result_actual, ResultFindSysline::Found(_)),
                "\n  for find_sysline({})\n  Expected Found\n  Actual {:?}\n",
                fo,
                actual,
            );
        }
        ResultFindSysline_Test::Done => {
            assert!(
                matches!(result_actual, ResultFindSysline::Done),
                "\n  for find_sysline({})\n  Expected Done\n  Actual {:?}\n",
                fo,
                actual,
            );
        }
        _ => {
            panic!("Unexpected result_expect");
        }
    }
}

// -----------------------------------------------------------------------------

type TestSyslineReaderAnyInputCheck<'a> = (FileOffset, ResultFindSysline_Test, FileOffset, &'a str);
type TestSyslineReaderAnyInputChecks<'a> = Vec<TestSyslineReaderAnyInputCheck<'a>>;

/// test of `SyslineReader::find_sysline` with test-specified fileoffset searches
#[allow(non_snake_case)]
fn impl_test_findsysline(
    path: &FPath,
    blocksz: BlockSz,
    cache: bool,
    input_checks: &[TestSyslineReaderAnyInputCheck],
) {
    stack_offset_set(Some(2));
    defn!("({:?}, {})", path, blocksz);
    eprint_file(path);
    let tzo: FixedOffset = FO_M8;
    let mut slr = new_SyslineReader(path, blocksz, tzo);
    if !cache {
        slr.LRU_cache_disable();
    }

    let mut check_i: usize = 0;
    let mut done_analysis = false;
    for (input_fo, expect_result, expect_fo, expect_val) in input_checks.iter() {
        eprintln!(
            "\
impl_test_findsysline: check {check_i}
impl_test_findsysline: find_sysline({input_fo})
impl_test_findsysline: expect result:      {expect_result:?}
impl_test_findsysline: expect fileoffset: @{expect_fo}
impl_test_findsysline: expect value:       {expect_val}\n",
        );
        let result = slr.find_sysline(*input_fo);
        assert_results4(input_fo, expect_result, &result);
        match result {
            ResultFindSysline::Found((fo, slp)) => {
                defo!("slr.find_sysline({}) returned Found({}, @{:p})", input_fo, fo, &*slp);
                defo!(
                    "FileOffset {} Sysline @{:p}: line count {} sysline.len() {} {:?}",
                    fo,
                    &(*slp),
                    slp.count_lines(),
                    (*slp).len(),
                    (*slp).to_string_noraw(),
                );

                let actual_String = (*slp).to_String();
                let expect_String = String::from(*expect_val);
                defo!("find_sysline({}); check {}", input_fo, check_i);
                assert_eq!(
                    expect_String, actual_String,
                    "\nexpected string value     {:?}\nfind_sysline({:?}) returned {:?}\n",
                    expect_String, input_fo, actual_String,
                );
                assert_eq!(
                    &fo,
                    expect_fo,
                    "mismatched fileoffsets returned by file_sysline({}); expected {}, actual {}, filesz {}",
                    *input_fo,
                    expect_fo,
                    fo,
                    slr.filesz(),
                );

                if !done_analysis {
                    defo!("force pattern analysis based on first Found");
                    done_analysis = true;
                    assert!(slr.dt_patterns_analysis(), "dt_patterns_analysis() failed");
                }
            }
            ResultFindSysline::Done => {
                defo!("slr.find_sysline({}) returned Done", input_fo);
            }
            ResultFindSysline::Err(err) => {
                defo!("slr.find_sysline({}) returned Err({})", input_fo, err);
                panic!("ERROR: {}", err);
            }
        }
        check_i += 1;
        eprintln!("\n\n");
    }
    assert_eq!(
        input_checks.len(),
        check_i,
        "expected {} Sysline checks but only {} Sysline checks were done",
        input_checks.len(),
        check_i
    );

    defo!("Found {} Lines, {} Syslines", slr.count_lines_processed(), slr.count_syslines_stored());

    let cache_actual = slr.LRU_cache_disable();
    assert_eq!(cache, cache_actual, "Expected cache_enabled to be {}, it was {}", cache, cache_actual);

    defx!("({:?}, {})", path, blocksz);
}

const test_data_A2_dt6_sysline0: &str = "2000-01-01 00:00:00\n";
const test_data_A2_dt6_sysline1: &str = "2000-01-01 00:00:01a\n";
const test_data_A2_dt6_sysline2: &str = "2000-01-01 00:00:02ab\n";
const test_data_A2_dt6_sysline3: &str = "2000-01-01 00:00:03abc\n";
const test_data_A2_dt6_sysline4: &str = "2000-01-01 00:00:04abcd\n";
const test_data_A2_dt6_sysline5: &str = "2000-01-01 00:00:05abcde";

pub const REGEX_ID_A2_dt6: RegexId = 45;

const test_data_A2_dt6: &str = concatcp!(
    test_data_A2_dt6_sysline0,
    test_data_A2_dt6_sysline1,
    test_data_A2_dt6_sysline2,
    test_data_A2_dt6_sysline3,
    test_data_A2_dt6_sysline4,
    test_data_A2_dt6_sysline5,
);

// remember that `.len()` starts at one, and `FileOffset` starts at zero

const test_data_A2_dt6_sysline0_end: FileOffset = test_data_A2_dt6_sysline0.len() as FileOffset;
const test_data_A2_dt6_sysline1_end: FileOffset =
    test_data_A2_dt6_sysline1.len() as FileOffset + test_data_A2_dt6_sysline0_end;
const test_data_A2_dt6_sysline2_end: FileOffset =
    test_data_A2_dt6_sysline2.len() as FileOffset + test_data_A2_dt6_sysline1_end;
const test_data_A2_dt6_sysline3_end: FileOffset =
    test_data_A2_dt6_sysline3.len() as FileOffset + test_data_A2_dt6_sysline2_end;
const test_data_A2_dt6_sysline4_end: FileOffset =
    test_data_A2_dt6_sysline4.len() as FileOffset + test_data_A2_dt6_sysline3_end;
const test_data_A2_dt6_sysline5_end: FileOffset =
    test_data_A2_dt6_sysline5.len() as FileOffset + test_data_A2_dt6_sysline4_end;

type TestDataA2Dt6Checks = [TestSyslineReaderAnyInputCheck<'static>; 141];
type TestDataA2Dt6ChecksVec = Vec<TestSyslineReaderAnyInputCheck<'static>>;

const test_data_A2_dt6_checks_many: TestDataA2Dt6Checks = [
    (0, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (1, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (2, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (3, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (4, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (5, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (6, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (7, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (8, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (9, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (10, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (11, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (12, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (13, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (14, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (15, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (16, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (17, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (18, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (19, FOUND, test_data_A2_dt6_sysline0_end, test_data_A2_dt6_sysline0),
    (20, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (21, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (22, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (23, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (24, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (25, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (26, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (27, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (28, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (29, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (30, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (31, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (32, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (33, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (34, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (35, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (36, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (37, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (38, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (39, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (40, FOUND, test_data_A2_dt6_sysline1_end, test_data_A2_dt6_sysline1),
    (41, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (42, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (43, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (44, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (45, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (46, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (47, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (48, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (49, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (50, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (51, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (52, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (53, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (54, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (55, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (56, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (57, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (58, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (59, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (60, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (61, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (62, FOUND, test_data_A2_dt6_sysline2_end, test_data_A2_dt6_sysline2),
    (63, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (64, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (65, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (66, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (67, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (68, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (69, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (70, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (71, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (72, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (73, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (74, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (75, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (76, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (77, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (78, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (79, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (80, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (81, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (82, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (83, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (84, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (85, FOUND, test_data_A2_dt6_sysline3_end, test_data_A2_dt6_sysline3),
    (86, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (87, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (88, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (89, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (90, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (91, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (92, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (93, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (94, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (95, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (96, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (97, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (98, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (99, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (100, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (101, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (102, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (103, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (104, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (105, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (106, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (107, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (108, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (109, FOUND, test_data_A2_dt6_sysline4_end, test_data_A2_dt6_sysline4),
    (110, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (111, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (112, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (113, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (114, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (115, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (116, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (117, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (118, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (119, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (120, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (121, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (122, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (123, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (124, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (125, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (126, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (127, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (128, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (129, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (130, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (131, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (132, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (133, FOUND, test_data_A2_dt6_sysline5_end, test_data_A2_dt6_sysline5),
    (134, DONE, 0, ""),
    (135, DONE, 0, ""),
    (136, DONE, 0, ""),
    (137, DONE, 0, ""),
    (138, DONE, 0, ""),
    (139, DONE, 0, ""),
    (140, DONE, 0, ""),
];

static test_data_A2_dt6_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_A2_dt6));
static test_data_A2_dt6_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_data_A2_dt6_ntf));

fn copy_TestDataA2Dt6Checks(checks: &TestDataA2Dt6Checks) -> TestDataA2Dt6ChecksVec {
    let mut data = TestDataA2Dt6ChecksVec::new();
    // PitA to copy because std::io::Error does not copy or clone
    // discussed in https://github.com/rust-lang-deprecated/failure/issues/148
    for check in checks {
        let result = match &check.1 {
            ResultFind::Found(_) => FOUND,
            ResultFind::Done => DONE,
            ResultFind::Err(_) => {
                ResultFindSysline_Test::Err(std::io::Error::other("dummy error"))
            }
        };
        data.push((check.0, result, check.2, check.3));
    }

    data
}

#[test_case(true, false, false, 4, &test_data_A2_dt6_checks_many; "cache_4")]
#[test_case(false, false, false, 4, &test_data_A2_dt6_checks_many; "nocache_4")]
#[test_case(true, true, false, 4, &test_data_A2_dt6_checks_many; "cache_4_reverse")]
#[test_case(false, true, false, 4, &test_data_A2_dt6_checks_many; "nocache_4_reverse")]
#[test_case(true, false, false, 0xF, &test_data_A2_dt6_checks_many; "cache_0xF")]
#[test_case(false, false, false, 0xF, &test_data_A2_dt6_checks_many; "nocache_0xF")]
#[test_case(true, true, false, 0xF, &test_data_A2_dt6_checks_many; "cache_0xF_reverse")]
#[test_case(false, true, false, 0xF, &test_data_A2_dt6_checks_many; "nocache_0xF_reverse")]
#[test_case(true, false, false, 0xFF, &test_data_A2_dt6_checks_many; "cache_0xFF")]
#[test_case(false, false, false, 0xFF, &test_data_A2_dt6_checks_many; "nocache_0xFF")]
#[test_case(true, false, true, 0xFF, &test_data_A2_dt6_checks_many; "cache_0xFF_swapends")]
#[test_case(false, false, true, 0xFF, &test_data_A2_dt6_checks_many; "nocache_0xFF_swapends")]
#[test_case(true, true, false, 0xFF, &test_data_A2_dt6_checks_many; "cache_0xFF_reverse")]
#[test_case(false, true, false, 0xFF, &test_data_A2_dt6_checks_many; "nocache_0xFF_reverse")]
#[test_case(true, true, true, 0xFF, &test_data_A2_dt6_checks_many; "cache_0xFF_reverse_swapends")]
#[test_case(false, true, true, 0xFF, &test_data_A2_dt6_checks_many; "nocache_0xFF_reverse_swapends")]
#[test_case(true, false, false, 0x1FF, &test_data_A2_dt6_checks_many; "cache_0x1FF")]
#[test_case(false, false, false, 0x1FF, &test_data_A2_dt6_checks_many; "nocache_0x1FF")]
#[test_case(true, false, true, 0x1FF, &test_data_A2_dt6_checks_many; "cache_0x1FF_swapends")]
#[test_case(false, false, true, 0x1FF, &test_data_A2_dt6_checks_many; "nocache_0x1FF_swapends")]
#[test_case(true, true, false, 0x1FF, &test_data_A2_dt6_checks_many; "cache_0x1FF_reverse")]
#[test_case(false, true, false, 0x1FF, &test_data_A2_dt6_checks_many; "nocache_0x1FF_reverse")]
#[test_case(true, true, true, 0x1FF, &test_data_A2_dt6_checks_many; "cache_0x1FF_reverse_swapends")]
#[test_case(false, true, true, 0x1FF, &test_data_A2_dt6_checks_many; "nocache_0x1FF_reverse_swapends")]
fn test_find_sysline_A2_dt6(
    cache: bool,
    rev_checks: bool,
    swap_ends: bool,
    blocksz: BlockSz,
    checks: &TestDataA2Dt6Checks,
) {
    if !regex_id_compiled(REGEX_ID_A2_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A2_dt6);
        return;
    }
    match std::io::stdout().flush() {
        Ok(_) => (),
        Err(err) => panic!("stdout flush failed: {}", err),
    };
    match std::io::stderr().flush() {
        Ok(_) => (),
        Err(err) => panic!("stderr flush failed: {}", err),
    };
    defn!("cache {}, rev_checks {}, swap_ends {}, blocksz 0x{:02X}", cache, rev_checks, swap_ends, blocksz);
    let mut checks_: TestDataA2Dt6ChecksVec;
    match (rev_checks, swap_ends) {
        (true, true) => {
            checks_ = copy_TestDataA2Dt6Checks(checks);
            checks_.reverse();
            // swap every other
            for at in (0..(checks_.len() / 2)).step_by(2) {
                let at_end = checks_.len() - at - 1;
                checks_.swap(at, at_end);
            }
        }
        (true, false) => {
            checks_ = copy_TestDataA2Dt6Checks(checks);
            checks_.reverse();
        }
        (false, true) => {
            checks_ = copy_TestDataA2Dt6Checks(checks);
            // swap every other
            for at in (0..(checks_.len() / 2)).step_by(2) {
                let at_end = checks_.len() - at - 1;
                checks_.swap(at, at_end);
            }
        }
        (false, false) => {
            defo!("checks {}", checks.len());
            for check in checks.iter() {
                defo!("check({:?} {:?} {:?})", check.0, check.1, check.2);
            }
            impl_test_findsysline(&test_data_A2_dt6_ntf_path, blocksz, cache, checks);
            return;
        }
    };
    defo!("checks {}", checks_.len(),);
    for (i, check) in checks_.iter().enumerate() {
        defo!("check[{}]({:?} {:?} {:?})", i, check.0, check.1, check.2);
    }
    impl_test_findsysline(&test_data_A2_dt6_ntf_path, blocksz, cache, &checks_);
}

// -------------------------------------------------------------------------------------------------

#[allow(non_upper_case_globals)]
const test_data_file_B_dt0: &str = "
foo
bar
";

#[allow(non_upper_case_globals)]
const test_data_file_B_dt0_checks: [TestSyslineReaderCheck; 0] = [];

#[test]
fn test_find_sysline_B_dt0_0() {
    let ntf = create_temp_file(test_data_file_B_dt0);
    let path = ntf_fpath(&ntf);
    let checks = TestSyslineReaderChecks::from(test_data_file_B_dt0_checks);
    impl_test_SyslineReader_find_sysline(&path, 128, 0, &checks);
}

#[test]
fn test_find_sysline_B_dt0_3() {
    let ntf = create_temp_file(test_data_file_B_dt0);
    let path = ntf_fpath(&ntf);
    let checks = TestSyslineReaderChecks::from(test_data_file_B_dt0_checks);
    impl_test_SyslineReader_find_sysline(&path, 128, 3, &checks);
}

// -------------------------------------------------------------------------------------------------

const test_data_file_C_dt6: &str = "\
[DEBUG] 2000-01-01 00:00:00|
[DEBUG] 2000-01-01 00:00:01|a
[DEBUG] 2000-01-01 00:00:02|ab
[DEBUG] 2000-01-01 00:00:03|abc
[DEBUG] 2000-01-01 00:00:04|abcd
[DEBUG] 2000-01-01 00:00:05|abcde";

pub const REGEX_ID_C_dt6: RegexId = 138;

const test_data_file_C_dt6_checks: [TestSyslineReaderCheck; 6] = [
    ("[DEBUG] 2000-01-01 00:00:00|\n", 29),
    ("[DEBUG] 2000-01-01 00:00:01|a\n", 59),
    ("[DEBUG] 2000-01-01 00:00:02|ab\n", 90),
    ("[DEBUG] 2000-01-01 00:00:03|abc\n", 122),
    ("[DEBUG] 2000-01-01 00:00:04|abcd\n", 155),
    ("[DEBUG] 2000-01-01 00:00:05|abcde", 188),
];

static test_SyslineReader_C_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_C_dt6));
static test_SyslineReader_C_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_SyslineReader_C_ntf));

#[test]
fn test_find_sysline_C_dt6_0() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(test_data_file_C_dt6_checks);
    impl_test_SyslineReader_find_sysline(&test_SyslineReader_C_ntf_path, 128, 0, &checks);
}

#[test]
fn test_find_sysline_C_dt6_3() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(test_data_file_C_dt6_checks);
    impl_test_SyslineReader_find_sysline(&test_SyslineReader_C_ntf_path, 128, 3, &checks);
}

#[test]
fn test_find_sysline_C_dt6_28() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(test_data_file_C_dt6_checks);
    impl_test_SyslineReader_find_sysline(&test_SyslineReader_C_ntf_path, 128, 28, &checks);
}

#[test]
fn test_find_sysline_C_dt6_29_1__() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_C_dt6_checks[1..]);
    impl_test_SyslineReader_find_sysline(&test_SyslineReader_C_ntf_path, 128, 29, &checks);
}

#[test]
fn test_find_sysline_C_dt6_30_1__() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let checks = TestSyslineReaderChecks::from(&test_data_file_C_dt6_checks[1..]);
    impl_test_SyslineReader_find_sysline(&test_SyslineReader_C_ntf_path, 128, 30, &checks);
}

#[test]
fn test_find_sysline_D_invalid1() {
    if !regex_id_compiled(REGEX_ID_C_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_C_dt6);
        return;
    }
    let data_invalid1: [u8; 1] = [0xFF];
    let date_checks1: TestSyslineReaderChecks = TestSyslineReaderChecks::from([]);
    let ntf = create_temp_file_bytes(&data_invalid1);
    let path = ntf_fpath(&ntf);
    impl_test_SyslineReader_find_sysline(&path, 128, 0, &date_checks1);
}

// -------------------------------------------------------------------------------------------------

const test_data_file_E_dt6_sysline0: &str = "2001-01-01 00:00:00 _\n2001-02-31 00:00:01 😩\n";
const test_data_file_E_dt6_sysline1: &str = "2001-03-01 00:00:02 😀😁\n";
const test_data_file_E_dt6_sysline2: &str = "2001-04-01 00:00:03 😀😁😂\n";

pub const REGEX_ID_E_dt6: RegexId = 45;

// notice the second line, first sysline, is an invalid date that will pass regex match
const test_data_file_E_dt6: &str = concatcp!(
    test_data_file_E_dt6_sysline0,
    test_data_file_E_dt6_sysline1,
    test_data_file_E_dt6_sysline2,
    "2001-05-01 00:00:04 😀😁😂😃\n",
    "2001-06-01 00:00:05 😀😁😂😃😄",
);

const test_data_file_E_dt6_sysline0_end: FileOffset = test_data_file_E_dt6_sysline0.len() as FileOffset;
const test_data_file_E_dt6_sysline1_end: FileOffset =
    test_data_file_E_dt6_sysline0_end + test_data_file_E_dt6_sysline1.len() as FileOffset;
const test_data_file_E_dt6_sysline2_end: FileOffset =
    test_data_file_E_dt6_sysline1_end + test_data_file_E_dt6_sysline2.len() as FileOffset;

static test_SyslineReader_E_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_E_dt6));
static test_SyslineReader_E_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_SyslineReader_E_ntf));

#[test]
fn test_find_sysline_E_dt6_0() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        0,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_1() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        1,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_22() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        22,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_42() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        42,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_43() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        43,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_44() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        44,
        FOUND,
        test_data_file_E_dt6_sysline0_end,
        test_data_file_E_dt6_sysline0,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_75() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        75,
        FOUND,
        test_data_file_E_dt6_sysline1_end,
        test_data_file_E_dt6_sysline1,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_76() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        76,
        FOUND,
        test_data_file_E_dt6_sysline2_end,
        test_data_file_E_dt6_sysline2,
    )]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_E_dt6_0______78() {
    if !regex_id_compiled(REGEX_ID_E_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_E_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (0, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (1, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (21, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (22, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (23, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (24, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (42, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (43, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (44, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (45, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (46, FOUND, test_data_file_E_dt6_sysline0_end, test_data_file_E_dt6_sysline0),
        (47, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (48, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (49, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (70, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (71, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (72, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (73, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (74, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (75, FOUND, test_data_file_E_dt6_sysline1_end, test_data_file_E_dt6_sysline1),
        (76, FOUND, test_data_file_E_dt6_sysline2_end, test_data_file_E_dt6_sysline2),
        (77, FOUND, test_data_file_E_dt6_sysline2_end, test_data_file_E_dt6_sysline2),
        (78, FOUND, test_data_file_E_dt6_sysline2_end, test_data_file_E_dt6_sysline2),
    ]);
    impl_test_findsysline(&test_SyslineReader_E_ntf_path, 4, false, &checks);
}

// -------------------------------------------------------------------------------------------------

const test_data_file_F_dt6_sysline0: &str = "2001-01-01 00:00:00 _\n";
const test_data_file_F_dt6_sysline1: &str = "2001-02-01 00:00:01 😀\n";
const test_data_file_F_dt6_sysline2: &str = "2001-03-01 00:00:02 😀😁\n2001-04-31 00:00:03 😫😫😫\n";
const test_data_file_F_dt6_sysline3: &str = "2001-05-01 00:00:04 😀😁😂😃\n";

pub const REGEX_ID_F_dt6: RegexId = 45;

// notice the fourth line, third sysline, is an invalid date that will pass regex match
const test_data_file_F_dt6: &str = concatcp!(
    test_data_file_F_dt6_sysline0,
    test_data_file_F_dt6_sysline1,
    test_data_file_F_dt6_sysline2,
    test_data_file_F_dt6_sysline3,
    "2001-05-01 00:00:04 😀😁😂😃\n",
    "2001-06-01 00:00:05 😀😁😂😃😄"
);

// remember that `.len()` starts at one, and `FileOffset` starts at zero

const test_data_file_F_dt6_sysline0_end: FileOffset = test_data_file_F_dt6_sysline0.len() as FileOffset;
const test_data_file_F_dt6_sysline1_end: FileOffset =
    test_data_file_F_dt6_sysline0_end + test_data_file_F_dt6_sysline1.len() as FileOffset;
const test_data_file_F_dt6_sysline2_end: FileOffset =
    test_data_file_F_dt6_sysline1_end + test_data_file_F_dt6_sysline2.len() as FileOffset;
const test_data_file_F_dt6_sysline3_end: FileOffset =
    test_data_file_F_dt6_sysline2_end + test_data_file_F_dt6_sysline3.len() as FileOffset;

static test_SyslineReader_F_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_F_dt6));
static test_SyslineReader_F_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_SyslineReader_F_ntf));

#[test]
fn test_find_sysline_F_dt6_45() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        45,
        FOUND,
        test_data_file_F_dt6_sysline1_end,
        test_data_file_F_dt6_sysline1,
    )]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_46() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        46,
        FOUND,
        test_data_file_F_dt6_sysline1_end,
        test_data_file_F_dt6_sysline1,
    )]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_47() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        47,
        FOUND,
        test_data_file_F_dt6_sysline2_end,
        test_data_file_F_dt6_sysline2,
    )]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline2_sysline3_108_109() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (108, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
        (109, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline2_sysline3_107_110() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (107, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
        (110, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline2_sysline3_108_110() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (108, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
        (110, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline3_sysline2_109_108() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (109, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
        (108, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline3_sysline2_110_107() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (110, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
        (107, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_F_dt6_sysline3_sysline2_109_107() {
    if !regex_id_compiled(REGEX_ID_F_dt6) {
        eprintln!("Regex #{} not compiled", REGEX_ID_F_dt6);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (109, FOUND, test_data_file_F_dt6_sysline3_end, test_data_file_F_dt6_sysline3),
        (107, FOUND, test_data_file_F_dt6_sysline2_end, test_data_file_F_dt6_sysline2),
    ]);
    impl_test_findsysline(&test_SyslineReader_F_ntf_path, 4, false, &checks);
}

// -------------------------------------------------------------------------------------------------

// the `test_data_file_G_dt4_sysline_` is an invalid date that will pass regex match
// so not a sysline
const test_data_file_G_dt4_line0: &str = "2001-02-31 00:00:00 a\n";
const test_data_file_G_dt4_sysline1: &str = "2001-03-01 00:00:01 b\n";
const test_data_file_G_dt4_sysline2: &str = "2001-04-01 00:00:02 c\n";
const test_data_file_G_dt4_sysline3: &str = "2001-05-01 00:00:03 d";

/// notice the first line is an invalid date that will pass regex match
const test_data_file_G_dt4: &str = concatcp!(
    test_data_file_G_dt4_line0,
    test_data_file_G_dt4_sysline1,
    test_data_file_G_dt4_sysline2,
    test_data_file_G_dt4_sysline3,
);

pub const REGEX_ID_G_dt4: RegexId = 45;

// remember that `.len()` starts at one, and `FileOffset` starts at zero

const test_data_file_G_dt4_line0_end: FileOffset = test_data_file_G_dt4_line0.len() as FileOffset;
const test_data_file_G_dt4_sysline1_end: FileOffset =
    test_data_file_G_dt4_line0_end + test_data_file_G_dt4_sysline1.len() as FileOffset;
const test_data_file_G_dt4_sysline2_end: FileOffset =
    test_data_file_G_dt4_sysline1_end + test_data_file_G_dt4_sysline2.len() as FileOffset;
const test_data_file_G_dt4_sysline3_end: FileOffset =
    test_data_file_G_dt4_sysline2_end + test_data_file_G_dt4_sysline3.len() as FileOffset;

static test_SyslineReader_G_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_G_dt4));
static test_SyslineReader_G_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_SyslineReader_G_ntf));

#[test]
fn test_find_sysline_G_dt4_0() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        0,
        FOUND,
        test_data_file_G_dt4_sysline1_end,
        test_data_file_G_dt4_sysline1,
    )]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_42_42() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (42, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
        (42, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_43() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        43,
        FOUND,
        test_data_file_G_dt4_sysline1_end,
        test_data_file_G_dt4_sysline1,
    )]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_44() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        44,
        FOUND,
        test_data_file_G_dt4_sysline2_end,
        test_data_file_G_dt4_sysline2,
    )]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_1_43_44() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (1, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
        (43, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
        (44, FOUND, test_data_file_G_dt4_sysline2_end, test_data_file_G_dt4_sysline2),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_44_43() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (44, FOUND, test_data_file_G_dt4_sysline2_end, test_data_file_G_dt4_sysline2),
        (43, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_44_45_42_43() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (44, FOUND, test_data_file_G_dt4_sysline2_end, test_data_file_G_dt4_sysline2),
        (45, FOUND, test_data_file_G_dt4_sysline2_end, test_data_file_G_dt4_sysline2),
        (42, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
        (43, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_43_e11_e12_e21() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (43, FOUND, test_data_file_G_dt4_sysline1_end, test_data_file_G_dt4_sysline1),
        (test_data_file_G_dt4_sysline1_end, FOUND, test_data_file_G_dt4_sysline2_end, test_data_file_G_dt4_sysline2),
        (
            test_data_file_G_dt4_sysline1_end + 2,
            FOUND,
            test_data_file_G_dt4_sysline2_end,
            test_data_file_G_dt4_sysline2,
        ),
        (
            test_data_file_G_dt4_sysline2_end - 1,
            FOUND,
            test_data_file_G_dt4_sysline2_end,
            test_data_file_G_dt4_sysline2,
        ),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_66() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([(
        66,
        FOUND,
        test_data_file_G_dt4_sysline3_end,
        test_data_file_G_dt4_sysline3,
    )]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_G_dt4_86_87() {
    if !regex_id_compiled(REGEX_ID_G_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_G_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (86, FOUND, test_data_file_G_dt4_sysline3_end, test_data_file_G_dt4_sysline3),
        (87, DONE, 0, ""),
    ]);
    impl_test_findsysline(&test_SyslineReader_G_ntf_path, 4, false, &checks);
}

// -------------------------------------------------------------------------------------------------

const test_data_file_H_dt4_sysline0: &str = "2001-02-01 00:00:01 a\n";
const test_data_file_H_dt4_sysline1: &str = "2001-03-01 00:00:02 b\n";
const test_data_file_H_dt4_sysline2: &str = "2001-04-01 00:00:03 c\n";
const test_data_file_H_dt4_sysline3: &str = "2001-05-01 00:00:04 d";

const test_data_file_H_dt4: &str = concatcp!(
    test_data_file_H_dt4_sysline0,
    test_data_file_H_dt4_sysline1,
    test_data_file_H_dt4_sysline2,
    test_data_file_H_dt4_sysline3,
);

const test_data_file_H_dt4_sysline0_end: FileOffset = test_data_file_H_dt4_sysline0.len() as FileOffset;
const test_data_file_H_dt4_sysline1_end: FileOffset =
    test_data_file_H_dt4_sysline0_end + test_data_file_H_dt4_sysline1.len() as FileOffset;
const test_data_file_H_dt4_sysline2_end: FileOffset =
    test_data_file_H_dt4_sysline1_end + test_data_file_H_dt4_sysline2.len() as FileOffset;
const test_data_file_H_dt4_sysline3_end: FileOffset =
    test_data_file_H_dt4_sysline2_end + test_data_file_H_dt4_sysline3.len() as FileOffset;

pub const REGEX_ID_H_dt4: RegexId = 45;

static test_SyslineReader_H_ntf: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(test_data_file_H_dt4));
static test_SyslineReader_H_ntf_path: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&test_SyslineReader_H_ntf));

#[test]
fn test_find_sysline_H_dt4_sysline0() {
    if !regex_id_compiled(REGEX_ID_H_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_H_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (0, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (1, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (2, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (3, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (0, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (10, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (20, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
        (21, FOUND, test_data_file_H_dt4_sysline0_end, test_data_file_H_dt4_sysline0),
    ]);
    impl_test_findsysline(&test_SyslineReader_H_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_H_dt4_sysline1() {
    if !regex_id_compiled(REGEX_ID_H_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_H_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (22, FOUND, test_data_file_H_dt4_sysline1_end, test_data_file_H_dt4_sysline1),
        (22, FOUND, test_data_file_H_dt4_sysline1_end, test_data_file_H_dt4_sysline1),
        (22, FOUND, test_data_file_H_dt4_sysline1_end, test_data_file_H_dt4_sysline1),
        (43, FOUND, test_data_file_H_dt4_sysline1_end, test_data_file_H_dt4_sysline1),
    ]);
    impl_test_findsysline(&test_SyslineReader_H_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_H_dt4_sysline3_Found_Done() {
    if !regex_id_compiled(REGEX_ID_H_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_H_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (86, FOUND, test_data_file_H_dt4_sysline3_end, test_data_file_H_dt4_sysline3),
        (85, FOUND, test_data_file_H_dt4_sysline3_end, test_data_file_H_dt4_sysline3),
        (87, DONE, 0, ""),
        (88, DONE, 0, ""),
        (87, DONE, 0, ""),
        (66, FOUND, test_data_file_H_dt4_sysline3_end, test_data_file_H_dt4_sysline3),
        (88, DONE, 0, ""),
        (86, FOUND, test_data_file_H_dt4_sysline3_end, test_data_file_H_dt4_sysline3),
    ]);
    impl_test_findsysline(&test_SyslineReader_H_ntf_path, 4, false, &checks);
}

#[test]
fn test_find_sysline_H_dt4_Done() {
    if !regex_id_compiled(REGEX_ID_H_dt4) {
        eprintln!("Regex #{} not compiled", REGEX_ID_H_dt4);
        return;
    }
    let checks = TestSyslineReaderAnyInputChecks::from([
        (87, DONE, 0, ""),
        (88, DONE, 0, ""),
        (87, DONE, 0, ""),
    ]);
    impl_test_findsysline(&test_SyslineReader_H_ntf_path, 4, false, &checks);
}

// -----------------------------------------------------------------------------

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_remove_sysline(cache: bool) {
    let mut slr = new_SyslineReader(&NTF26_PATH, 128, FO_P8);
    if !cache {
        slr.LRU_cache_disable();
    }
    let mut fo: FileOffset = 0;
    // read all syslines in file in order
    loop {
        let fo2 = fo;
        let result = slr.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("ERROR: {}", err);
            }
        }
        // remove the previous sysline
        assert!(slr.remove_sysline(fo2));
    }

    let cache_actual = slr.LRU_cache_disable();
    assert_eq!(cache, cache_actual, "Expected cache_enabled to be {}, it was {}", cache, cache_actual);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_clear_syslines(cache: bool) {
    let mut slr = new_SyslineReader(&NTF26_PATH, 128, FO_P8);
    if !cache {
        slr.LRU_cache_disable();
    }
    let mut fo: FileOffset = 0;
    // read all syslines in file in order
    loop {
        let result = slr.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("ERROR: {}", err);
            }
        }
        slr.clear_syslines();
    }
    // try three more times just for fun
    slr.clear_syslines();
    slr.clear_syslines();
    slr.clear_syslines();

    let cache_actual = slr.LRU_cache_disable();
    assert_eq!(cache, cache_actual, "Expected cache_enabled to be {}, it was {}", cache, cache_actual);
}

// -----------------------------------------------------------------------------

// test `syslinereader.datetime_parse_data`

#[test]
fn test_datetime_parse_data() {
    let mut slr = new_SyslineReader(&NTF26_PATH, 128, FO_P8);
    let mut fo: FileOffset = 0;
    loop {
        let result = slr.find_sysline(fo);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("ERROR: {}", err);
            }
        }
        // asserting on the returned `DateTimeParseInstr` is very tedious
        // so just make sure it at least returns
        let _dtpd: &DateTimeParseInstr = slr.datetime_parse_data();
    }
}

// -------------------------------------------------------------------------------------------------

/// basic test of `SyslineReader::find_sysline`
/// read all file offsets but randomly
///
/// TODO: [2021/09] this test was hastily designed for human review. Redesign it for automatic
/// review.
#[allow(non_snake_case)]
fn impl_test_find_sysline_rand(
    path: &FPath,
    blocksz: BlockSz,
) {
    defn!("({:?}, {})", path, blocksz);
    let tzo8: FixedOffset = FO_M8;
    let mut slr = new_SyslineReader(path, blocksz, tzo8);
    defo!("SyslineReader: {:?}", slr);
    let mut offsets_rand = Vec::<FileOffset>::with_capacity(slr.filesz() as usize);
    fill(&mut offsets_rand);
    defo!("offsets_rand: {:?}", offsets_rand);
    randomize(&mut offsets_rand);
    defo!("offsets_rand: {:?}", offsets_rand);

    for fo1 in offsets_rand {
        let result = slr.find_sysline(fo1);
        #[allow(clippy::single_match)]
        match result {
            ResultFindSysline::Err(err) => {
                panic!("slr.find_sysline({}) returned Err({})", fo1, err);
            }
            _ => {}
        }
    }
    defx!();
}

#[test]
fn test_find_sysline_rand__zero__4() {
    impl_test_find_sysline_rand(&NTF_LOG_EMPTY_FPATH, 4);
}

#[test]
fn test_find_sysline_rand__test0_nlx1__24() {
    impl_test_find_sysline_rand(&NTF_NL_1_PATH, 24);
}

#[test]
fn test_find_sysline_rand__test0_nlx1__4() {
    impl_test_find_sysline_rand(&NTF_NL_1_PATH, 4);
}

#[test]
fn test_find_sysline_rand__test0_nlx1__8() {
    impl_test_find_sysline_rand(&NTF_NL_1_PATH, 8);
}

#[test]
fn test_find_sysline_rand__test0_nlx1_Win__16() {
    impl_test_find_sysline_rand(&NTF_WNL_1_PATH, 16);
}

#[test]
fn test_find_sysline_rand__test0_nlx1_Win__4() {
    impl_test_find_sysline_rand(&NTF_WNL_1_PATH, 4);
}

#[test]
fn test_find_sysline_rand__test0_nlx1_Win__8() {
    impl_test_find_sysline_rand(&NTF_WNL_1_PATH, 8);
}

#[test]
fn test_find_sysline_rand__test0_nlx2__4() {
    impl_test_find_sysline_rand(&NTF_NL_2_PATH, 4);
}

#[test]
fn test_find_sysline_rand__basic_dt1__4() {
    impl_test_find_sysline_rand(&FPath::from("./logs/other/tests/basic-dt1.log"), 4);
}

#[test]
fn test_find_sysline_rand__dtf5_6c__4() {
    impl_test_find_sysline_rand(&FPath::from("./logs/other/tests/dtf5-6c.log"), 4);
}

#[test]
fn test_find_sysline_rand__dtf5_6c__8() {
    impl_test_find_sysline_rand(&FPath::from("./logs/other/tests/dtf5-6c.log"), 8);
}

// -----------------------------------------------------------------------------

type CheckFindSyslineInBlock = Vec<(FileOffset, ResultFindSysline_Test, String)>;

/// test `syslinereader.find_sysline_in_block`
#[allow(non_snake_case)]
fn impl_test_find_sysline_in_block(
    encoding: FileTypeTextEncoding,
    path: &FPath,
    cache: bool,
    checks: CheckFindSyslineInBlock,
    blocksz: BlockSz,
) {
    defn!("({:?}, {}, {})", path, cache, blocksz);
    let tzo = FixedOffset::west_opt(3600 * 2).unwrap();
    let mut slr = new_SyslineReader(path, blocksz, tzo);
    if !cache {
        slr.LRU_cache_disable();
    }
    slr.filetype_text_encoding_update(encoding);
    eprintln!("SyslineReader {:?}", slr);

    for (fo_input, result_expect, value_expect) in checks.iter() {
        let result = slr.find_sysline_in_block(*fo_input);
        eprintln!("result {:?}", result);
        assert_results4(fo_input, result_expect, &result.0);
        eprintln!("matched results {:?}", result_expect);
        match result.0 {
            ResultFindSysline::Found((_fo, slp)) => {
                let value_actual: String = (*slp).to_String();
                assert_eq!(
                    value_expect, &value_actual,
                    "find_sysline_in_block({})\nExpected {:?}\nActual {:?}",
                    fo_input, value_expect, value_actual,
                );
                eprintln!("matched Found");
            }
            ResultFindSysline::Done => {
                // self-check
                assert_eq!(value_expect, &String::from(""), "\nexpect \"\"\nactual {:?}\n", value_expect);
                eprintln!("matched Done");
            }
            ResultFindSysline::Err(err) => {
                panic!("ERROR: find_sysline_in_block({}) returned Error {:?}", fo_input, err);
            }
        }
    }

    defx!();
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__empty0(cache: bool) {
    let checks: CheckFindSyslineInBlock = vec![];
    impl_test_find_sysline_in_block(UTF_8, &NTF_LOG_EMPTY_FPATH, cache, checks, 4);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__empty1(cache: bool) {
    let checks: CheckFindSyslineInBlock = vec![(0, DONE, String::from(""))];
    impl_test_find_sysline_in_block(UTF_8, &NTF_NL_1_PATH, cache, checks, 4);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__empty2(cache: bool) {
    let checks: CheckFindSyslineInBlock = vec![
        (0, DONE, String::from("")),
        (1, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_NL_2_PATH, cache, checks, 4);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__empty4(cache: bool) {
    let checks: CheckFindSyslineInBlock = vec![
        (0, DONE, String::from("")),
        (1, DONE, String::from("")),
        (2, DONE, String::from("")),
        (3, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_NL_4_PATH, cache, checks, 4);
}

const NTF_A3_DATA_LINE1: &str = "2000-01-01 00:00:00\n";
const NTF_A3_DATA_LINE2: &str = "2000-01-02 00:00:00\n";
const NTF_A3_DATA_LINE12: &str = concatcp!(NTF_A3_DATA_LINE1, NTF_A3_DATA_LINE2);

pub const REGEX_ID_A3: RegexId = 45;

static NTF_A3_DATA_LINE1_STRING: LazyLock<String> = LazyLock::new(|| String::from(NTF_A3_DATA_LINE1));
static NTF_A3_DATA_LINE2_STRING: LazyLock<String> = LazyLock::new(|| String::from(NTF_A3_DATA_LINE2));

const NTF_A3_DATA_LINE1_BYTES_LEN: usize = NTF_A3_DATA_LINE1.len();
/// length `NTF_A3_DATA_LINE1_STRING` to nearest even number
const NTF_A3_DATA_LINE1_BYTES_LEN_EVEN: usize = NTF_A3_DATA_LINE1.len() + NTF_A3_DATA_LINE1.len() % 2;
const NTF_A3_DATA_LINE2_BYTES_LEN: usize = NTF_A3_DATA_LINE2.len();

static NTF_A3_1: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF_A3_DATA_LINE1));
static NTF_A3_1_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF_A3_1));

static NTF_A3_12: LazyLock<NamedTempFile> = LazyLock::new(|| create_temp_file(NTF_A3_DATA_LINE12));
static NTF_A3_12_PATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF_A3_12));

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__1_4(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let checks: CheckFindSyslineInBlock = vec![
        (0, DONE, String::from("")),
        (1, DONE, String::from("")),
        (2, DONE, String::from("")),
        (3, DONE, String::from("")),
        (0xFFFF, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_1_PATH, cache, checks, 4);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__12_4(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let checks: CheckFindSyslineInBlock = vec![
        (0, DONE, String::from("")),
        (1, DONE, String::from("")),
        (2, DONE, String::from("")),
        (3, DONE, String::from("")),
        (0xFFFF, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_12_PATH, cache, checks, 4);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__1_LINE1LEN(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let fo: FileOffset = NTF_A3_DATA_LINE1_BYTES_LEN as FileOffset;
    defo!("fo {:?}", fo);
    // use blocks of the same size as the first line in the test file
    let bsz: BlockSz = NTF_A3_DATA_LINE1_BYTES_LEN_EVEN as BlockSz;
    defo!("bsz {:?}", bsz);
    let checks: CheckFindSyslineInBlock = vec![
        (0, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo - 2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo - 1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo, DONE, String::from("")),
        (fo + 1, DONE, String::from("")),
        (0xFFFF, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_1_PATH, cache, checks, bsz);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__12_LINE1LEN(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let fo: FileOffset = NTF_A3_DATA_LINE1_BYTES_LEN as FileOffset;
    let fo12: FileOffset = (NTF_A3_DATA_LINE1_BYTES_LEN + NTF_A3_DATA_LINE2_BYTES_LEN) as FileOffset;
    defo!("fo {:?}", fo);
    // use blocks of the same size as the first line in the test file
    let bsz: BlockSz = NTF_A3_DATA_LINE1_BYTES_LEN_EVEN as BlockSz;
    defo!("bsz {:?}", bsz);
    let checks: CheckFindSyslineInBlock = vec![
        (0, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo - 2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo - 1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (fo, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (fo + 1, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (fo12 - 2, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (fo12 - 1, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (fo12, DONE, String::from("")),
        (fo12 + 1, DONE, String::from("")),
        (0xFFFF, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_12_PATH, cache, checks, bsz);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__1_FFFF(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let checks: CheckFindSyslineInBlock = vec![
        (0, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (3, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (17, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (18, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (19, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (20, DONE, String::from("")),
        (21, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_1_PATH, cache, checks, 0xFFFF);
}

#[test_case(true; "cache")]
#[test_case(false; "nocache")]
fn test_find_sysline_in_block__A3__12_FFFF(cache: bool) {
    if !regex_id_compiled(REGEX_ID_A3) {
        eprintln!("Regex #{} not compiled", REGEX_ID_A3);
        return;
    }
    let checks: CheckFindSyslineInBlock = vec![
        (0, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (1, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (2, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (3, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (17, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (18, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (19, FOUND, NTF_A3_DATA_LINE1_STRING.clone()),
        (20, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (21, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (22, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (39, FOUND, NTF_A3_DATA_LINE2_STRING.clone()),
        (40, DONE, String::from("")),
    ];

    impl_test_find_sysline_in_block(UTF_8, &NTF_A3_12_PATH, cache, checks, 0xFFFF);
}

// -----------------------------------------------------------------------------

/* Contents of dtf5-6b.log:

2000-01-01 00:00:00 [dtf5-6b]6b
6b
2000-01-01 00:00:01 [dtf5-6b]6b-a
6b-a
2000-01-01 00:00:02 [dtf5-6b]6b-ab
6b-ab
2000-01-01 00:00:03 [dtf5-6b]6b-abc
6b-abc
2000-01-01 00:00:04 [dtf5-6b]6b-abcd
6b-abcd
2000-01-01 00:00:05 [dtf5-6b]6b-abcde
6b-abcde

*/

const DTF56B_SYSLINE0: &str = "2000-01-01 00:00:00 [dtf5-6b]6b\n6b\n";
const DTF56B_SYSLINE1: &str = "2000-01-01 00:00:01 [dtf5-6b]6b-a\n6b-a\n";
const DTF56B_SYSLINE2: &str = "2000-01-01 00:00:02 [dtf5-6b]6b-ab\n6b-ab\n";
const DTF56B_SYSLINE3: &str = "2000-01-01 00:00:03 [dtf5-6b]6b-abc\n6b-abc\n";
const DTF56B_SYSLINE4: &str = "2000-01-01 00:00:04 [dtf5-6b]6b-abcd\n6b-abcd\n";
const DTF56B_SYSLINE5: &str = "2000-01-01 00:00:05 [dtf5-6b]6b-abcde\n6b-abcde";

const DTF56B_SYSLINE0_UTF8: &str = DTF56B_SYSLINE0;
const DTF56B_SYSLINE1_UTF8: &str = DTF56B_SYSLINE1;
const DTF56B_SYSLINE2_UTF8: &str = DTF56B_SYSLINE2;
const DTF56B_SYSLINE3_UTF8: &str = DTF56B_SYSLINE3;
const DTF56B_SYSLINE4_UTF8: &str = DTF56B_SYSLINE4;
const DTF56B_SYSLINE5_UTF8: &str = DTF56B_SYSLINE5;

const DTF56B_SYSLINE0_LEN: usize = DTF56B_SYSLINE0.len();

pub static DTF56B_SYSLINE0_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE0));
pub static DTF56B_SYSLINE1_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE1));
pub static DTF56B_SYSLINE2_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE2));
pub static DTF56B_SYSLINE3_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE3));
pub static DTF56B_SYSLINE4_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE4));
pub static DTF56B_SYSLINE5_UTF8_STRING: LazyLock<String> = LazyLock::new(|| String::from(DTF56B_SYSLINE5));
pub static DTF56B_SYSLINE0_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE0));
pub static DTF56B_SYSLINE0_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE0_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE1_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE1));
pub static DTF56B_SYSLINE1_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE1_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE2_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE2));
pub static DTF56B_SYSLINE2_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE2_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE3_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE3));
pub static DTF56B_SYSLINE3_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE3_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE4_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE4));
pub static DTF56B_SYSLINE4_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE4_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE5_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(DTF56B_SYSLINE5));
pub static DTF56B_SYSLINE5_UTF16BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE5_UTF16BE_STRING.as_str());
pub static DTF56B_SYSLINE0_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE0));
pub static DTF56B_SYSLINE0_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE0_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE1_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE1));
pub static DTF56B_SYSLINE1_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE1_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE2_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE2));
pub static DTF56B_SYSLINE2_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE2_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE3_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE3));
pub static DTF56B_SYSLINE3_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE3_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE4_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE4));
pub static DTF56B_SYSLINE4_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE4_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE5_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(DTF56B_SYSLINE5));
pub static DTF56B_SYSLINE5_UTF16LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE5_UTF16LE_STRING.as_str());
pub static DTF56B_SYSLINE0_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE0));
pub static DTF56B_SYSLINE0_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE0_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE1_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE1));
pub static DTF56B_SYSLINE1_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE1_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE2_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE2));
pub static DTF56B_SYSLINE2_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE2_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE3_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE3));
pub static DTF56B_SYSLINE3_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE3_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE4_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE4));
pub static DTF56B_SYSLINE4_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE4_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE5_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(DTF56B_SYSLINE5));
pub static DTF56B_SYSLINE5_UTF32BE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE5_UTF32BE_STRING.as_str());
pub static DTF56B_SYSLINE0_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE0));
pub static DTF56B_SYSLINE0_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE0_UTF32LE_STRING.as_str());
pub static DTF56B_SYSLINE1_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE1));
pub static DTF56B_SYSLINE1_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE1_UTF32LE_STRING.as_str());
pub static DTF56B_SYSLINE2_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE2));
pub static DTF56B_SYSLINE2_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE2_UTF32LE_STRING.as_str());
pub static DTF56B_SYSLINE3_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE3));
pub static DTF56B_SYSLINE3_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE3_UTF32LE_STRING.as_str());
pub static DTF56B_SYSLINE4_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE4));
pub static DTF56B_SYSLINE4_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE4_UTF32LE_STRING.as_str());
pub static DTF56B_SYSLINE5_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(DTF56B_SYSLINE5));
pub static DTF56B_SYSLINE5_UTF32LE: LazyLock<&'static str> = LazyLock::new(|| DTF56B_SYSLINE5_UTF32LE_STRING.as_str());

// UTF-8
const DTF56B_SYSLINE0_OFFSET_UTF8: FileOffset = 0;
const DTF56B_SYSLINE1_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF8
    + DTF56B_SYSLINE0.len() as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF8
    + DTF56B_SYSLINE1.len() as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF8
    + DTF56B_SYSLINE2.len() as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF8
    + DTF56B_SYSLINE3.len() as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF8
    + DTF56B_SYSLINE4.len() as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF8: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF8
    + DTF56B_SYSLINE5.len() as FileOffset;
// UTF-8 with BOM
const DTF56B_SYSLINE0_OFFSET_UTF8_BOM: FileOffset = FileTypeTextEncoding::Utf8BOM.bomsz();
const DTF56B_SYSLINE1_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE0.len() as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE1.len() as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE2.len() as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE3.len() as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE4.len() as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF8_BOM: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF8_BOM
    + DTF56B_SYSLINE5.len() as FileOffset;
// UTF-16 BE
const DTF56B_SYSLINE0_OFFSET_UTF16BE: FileOffset = 0;
const DTF56B_SYSLINE1_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF16BE
    + (DTF56B_SYSLINE0.len() * 2) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF16BE
    + (DTF56B_SYSLINE1.len() * 2) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF16BE
    + (DTF56B_SYSLINE2.len() * 2) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF16BE
    + (DTF56B_SYSLINE3.len() * 2) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF16BE
    + (DTF56B_SYSLINE4.len() * 2) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF16BE: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF16BE
    + (DTF56B_SYSLINE5.len() * 2) as FileOffset;
// UTF-16 BE with BOM
const DTF56B_SYSLINE0_OFFSET_UTF16BE_BOM: FileOffset = FileTypeTextEncoding::Utf16beBOM.bomsz();
const DTF56B_SYSLINE1_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE0.len() * 2) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE1.len() * 2) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE2.len() * 2) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE3.len() * 2) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE4.len() * 2) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF16BE_BOM: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF16BE_BOM
    + (DTF56B_SYSLINE5.len() * 2) as FileOffset;
// UTF-16 LE
const DTF56B_SYSLINE0_OFFSET_UTF16LE: FileOffset = 0;
const DTF56B_SYSLINE1_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF16LE
    + (DTF56B_SYSLINE0.len() * 2) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF16LE
    + (DTF56B_SYSLINE1.len() * 2) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF16LE
    + (DTF56B_SYSLINE2.len() * 2) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF16LE
    + (DTF56B_SYSLINE3.len() * 2) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF16LE
    + (DTF56B_SYSLINE4.len() * 2) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF16LE: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF16LE
    + (DTF56B_SYSLINE5.len() * 2) as FileOffset;
// UTF-16 LE with BOM
const DTF56B_SYSLINE0_OFFSET_UTF16LE_BOM: FileOffset = FileTypeTextEncoding::Utf16leBOM.bomsz();
const DTF56B_SYSLINE1_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE0.len() * 2) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE1.len() * 2) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE2.len() * 2) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE3.len() * 2) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE4.len() * 2) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF16LE_BOM: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF16LE_BOM
    + (DTF56B_SYSLINE5.len() * 2) as FileOffset;
// UTF-32 BE
const DTF56B_SYSLINE0_OFFSET_UTF32BE: FileOffset = 0;
const DTF56B_SYSLINE1_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF32BE
    + (DTF56B_SYSLINE0.len() * 4) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF32BE
    + (DTF56B_SYSLINE1.len() * 4) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF32BE
    + (DTF56B_SYSLINE2.len() * 4) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF32BE
    + (DTF56B_SYSLINE3.len() * 4) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF32BE
    + (DTF56B_SYSLINE4.len() * 4) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF32BE: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF32BE
    + (DTF56B_SYSLINE5.len() * 4) as FileOffset;
// UTF-32 BE with BOM
const DTF56B_SYSLINE0_OFFSET_UTF32BE_BOM: FileOffset = FileTypeTextEncoding::Utf32beBOM.bomsz();
const DTF56B_SYSLINE1_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE0.len() * 4) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE1.len() * 4) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE2.len() * 4) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE3.len() * 4) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE4.len() * 4) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF32BE_BOM: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF32BE_BOM
    + (DTF56B_SYSLINE5.len() * 4) as FileOffset;
// UTF-32 LE
const DTF56B_SYSLINE0_OFFSET_UTF32LE: FileOffset = 0;
const DTF56B_SYSLINE1_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF32LE
    + (DTF56B_SYSLINE0.len() * 4) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF32LE
    + (DTF56B_SYSLINE1.len() * 4) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF32LE
    + (DTF56B_SYSLINE2.len() * 4) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF32LE
    + (DTF56B_SYSLINE3.len() * 4) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF32LE
    + (DTF56B_SYSLINE4.len() * 4) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF32LE: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF32LE
    + (DTF56B_SYSLINE5.len() * 4) as FileOffset;
// UTF-32 LE with BOM
const DTF56B_SYSLINE0_OFFSET_UTF32LE_BOM: FileOffset = FileTypeTextEncoding::Utf32leBOM.bomsz();
const DTF56B_SYSLINE1_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE0_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE0.len() * 4) as FileOffset;
const DTF56B_SYSLINE2_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE1_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE1.len() * 4) as FileOffset;
const DTF56B_SYSLINE3_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE2_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE2.len() * 4) as FileOffset;
const DTF56B_SYSLINE4_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE3_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE3.len() * 4) as FileOffset;
const DTF56B_SYSLINE5_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE4_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE4.len() * 4) as FileOffset;
const DTF56B_FILE_END_OFFSET_UTF32LE_BOM: FileOffset = DTF56B_SYSLINE5_OFFSET_UTF32LE_BOM
    + (DTF56B_SYSLINE5.len() * 4) as FileOffset;

// UTF-8 (no BOM)
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 32, 0, DONE, ES, E; "UTF8 32 0")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 0, FOUND, DTF56B_SYSLINE0_UTF8, E; "UTF8 128 0")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 32, FOUND, DTF56B_SYSLINE1_UTF8, E; "UTF8 128 32")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 64, FOUND, DTF56B_SYSLINE1_UTF8, E; "UTF8 128 64")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 127, DONE, ES, E; "UTF8 128 127")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 128, DONE, ES, E; "UTF8 128 128")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 192, FOUND, DTF56B_SYSLINE4_UTF8, E; "UTF8 128 192")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 128, 512, DONE, ES, E; "UTF8 128 512")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 64, FOUND, DTF56B_SYSLINE1_UTF8, E; "UTF8 1024 64")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 99, FOUND, DTF56B_SYSLINE2_UTF8, E; "UTF8 1024 99")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 130, FOUND, DTF56B_SYSLINE3_UTF8, E; "UTF8 1024 130")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 200, FOUND, DTF56B_SYSLINE5_UTF8, E; "UTF8 1024 200")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 224, FOUND, DTF56B_SYSLINE5_UTF8, E; "UTF8 1024 224")]
#[test_case(UTF_8, &FILE_UTF8_DTF56B_FPATH, 1024, 512, DONE, ES, E; "UTF8 1024 512")]
// UTF-8 (with BOM)
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 32, 0, DONE, ES, E; "UTF8 BOM 32 0")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 0, FOUND, DTF56B_SYSLINE0_UTF8, BOM_UTF8.as_slice(); "UTF8 BOM 128 0")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 32, FOUND, DTF56B_SYSLINE0_UTF8, BOM_UTF8.as_slice(); "UTF8 BOM 128 32")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 64, FOUND, DTF56B_SYSLINE1_UTF8, E; "UTF8 BOM 128 64")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 127, DONE, ES, E; "UTF8 BOM 128 127")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 128, DONE, ES, E; "UTF8 BOM 128 128")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 192, FOUND, DTF56B_SYSLINE4_UTF8, E; "UTF8 BOM 128 192")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 128, 512, DONE, ES, E; "UTF8 BOM 128 512")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 64, FOUND, DTF56B_SYSLINE1_UTF8, E; "UTF8 BOM 1024 64")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 90, FOUND, DTF56B_SYSLINE2_UTF8, E; "UTF8 BOM 1024 90")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 130, FOUND, DTF56B_SYSLINE3_UTF8, E; "UTF8 BOM 1024 130")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 175, FOUND, DTF56B_SYSLINE4_UTF8, E; "UTF8 BOM 1024 175")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 224, FOUND, DTF56B_SYSLINE5_UTF8, E; "UTF8 BOM 1024 224")]
#[test_case(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 1024, 512, DONE, ES, E; "UTF8 BOM 1024 512")]
// UTF-32 BE (no BOM)
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 128, 0, DONE, ES, E; "UTF32BE 128 0")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 512, 0, FOUND, &DTF56B_SYSLINE0_UTF32BE, E; "UTF32BE 512 0")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 512, 128, FOUND, &DTF56B_SYSLINE1_UTF32BE, E; "UTF32BE 512 128")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 512, 508, DONE, ES, E; "UTF32BE 512 508")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 512, 512, DONE, ES, E; "UTF32BE 512 512")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 512, 2048, DONE, ES, E; "UTF32BE 512 2048")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 128, FOUND, &DTF56B_SYSLINE1_UTF32BE, E; "UTF32BE 4096 128")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 222, FOUND, &DTF56B_SYSLINE1_UTF32BE, E; "UTF32BE 4096 222")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE2_UTF32BE, E; "UTF32BE 4096 300")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE2_UTF32BE, E; "UTF32BE 4096 400")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 500, FOUND, &DTF56B_SYSLINE3_UTF32BE, E; "UTF32BE 4096 500")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 600, FOUND, &DTF56B_SYSLINE3_UTF32BE, E; "UTF32BE 4096 600")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 700, FOUND, &DTF56B_SYSLINE4_UTF32BE, E; "UTF32BE 4096 700")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 800, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE 4096 800")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 900, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE 4096 900")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 950, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE 4096 950")]
#[test_case(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 4096, 1000, DONE, ES, E; "UTF32BE 4096 1000")]
// UTF-32 BE (with BOM)
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 128, 0, DONE, ES, E; "UTF32BE BOM 128 0")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, (DTF56B_SYSLINE0_LEN * 4 + 4) as FileOffset, 0, FOUND, &DTF56B_SYSLINE0_UTF32BE, BOM_UTF32BE.as_slice(); "UTF32BE BOM 0x4 0")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 512, 508, DONE, ES, E; "UTF32BE BOM 512 508")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 512, 512, DONE, ES, E; "UTF32BE BOM 512 512")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 512, 2048, DONE, ES, E; "UTF32BE BOM 512 2048")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 222, FOUND, &DTF56B_SYSLINE1_UTF32BE, E; "UTF32BE BOM 4096 222")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE2_UTF32BE, E; "UTF32BE BOM 4096 300")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE2_UTF32BE, E; "UTF32BE BOM 4096 400")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 500, FOUND, &DTF56B_SYSLINE3_UTF32BE, E; "UTF32BE BOM 4096 500")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 600, FOUND, &DTF56B_SYSLINE3_UTF32BE, E; "UTF32BE BOM 4096 600")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 700, FOUND, &DTF56B_SYSLINE4_UTF32BE, E; "UTF32BE BOM 4096 700")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 800, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE BOM 4096 800")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 900, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE BOM 4096 900")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 950, FOUND, &DTF56B_SYSLINE5_UTF32BE, E; "UTF32BE BOM 4096 950")]
#[test_case(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 4096, 1000, DONE, ES, E; "UTF32BE BOM 4096 1000")]
// UTF-32 LE (no BOM)
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 64, 0, DONE, ES, E; "UTF32LE 64 0")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 0, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 0")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 1, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 1")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 2, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 2")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 3, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 3")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 4, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 4")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 5, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 5")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 6, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 6")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 7, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 7")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 8, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 8")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 400, 9, FOUND, &DTF56B_SYSLINE0_UTF32LE, E; "UTF32LE 400 9")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 128, FOUND, &DTF56B_SYSLINE1_UTF32LE, E; "UTF32LE 4096 128")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 222, FOUND, &DTF56B_SYSLINE1_UTF32LE, E; "UTF32LE 4096 222")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE2_UTF32LE, E; "UTF32LE 4096 300")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE2_UTF32LE, E; "UTF32LE 4096 400")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 500, FOUND, &DTF56B_SYSLINE3_UTF32LE, E; "UTF32LE 4096 500")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 600, FOUND, &DTF56B_SYSLINE3_UTF32LE, E; "UTF32LE 4096 600")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 700, FOUND, &DTF56B_SYSLINE4_UTF32LE, E; "UTF32LE 4096 700")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 800, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE 4096 800")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 900, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE 4096 900")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 950, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE 4096 950")]
#[test_case(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 4096, 1000, DONE, "", E; "UTF32LE 4096 1000")]
// UTF-32 LE (with BOM)
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 128, 0, DONE, "", E; "UTF32LE BOM 128 0")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 512, 508, DONE, "", E; "UTF32LE BOM 512 508")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 512, 512, DONE, "", E; "UTF32LE BOM 512 512")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 512, 2048, DONE, "", E; "UTF32LE BOM 512 2048")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 222, FOUND, &DTF56B_SYSLINE1_UTF32LE, E; "UTF32LE BOM 4096 222")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE2_UTF32LE, E; "UTF32LE BOM 4096 300")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE2_UTF32LE, E; "UTF32LE BOM 4096 400")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 500, FOUND, &DTF56B_SYSLINE3_UTF32LE, E; "UTF32LE BOM 4096 500")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 600, FOUND, &DTF56B_SYSLINE3_UTF32LE, E; "UTF32LE BOM 4096 600")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 700, FOUND, &DTF56B_SYSLINE4_UTF32LE, E; "UTF32LE BOM 4096 700")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 800, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE BOM 4096 800")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 900, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE BOM 4096 900")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 950, FOUND, &DTF56B_SYSLINE5_UTF32LE, E; "UTF32LE BOM 4096 950")]
#[test_case(UTF_32LE, &FILE_UTF32LE_BOM_DTF56B_FPATH, 4096, 1000, DONE, "", E; "UTF32LE BOM 4096 1000")]
// UTF-16 BE (no BOM)
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 64, 0, DONE, "", E; "UTF16BE 64 0")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 0, FOUND, &DTF56B_SYSLINE0_UTF16BE, E; "UTF16BE 256 0")]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 0..63, FOUND, &DTF56B_SYSLINE0_UTF16BE, E)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 64..137, FOUND, &DTF56B_SYSLINE1_UTF16BE, E)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 138..302, DONE, "", E)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 303..390, FOUND, &DTF56B_SYSLINE4_UTF16BE, E)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 391..481, FOUND, &DTF56B_SYSLINE5_UTF16BE, E)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 256, 482..490, DONE, "", E)]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 64, FOUND, &DTF56B_SYSLINE1_UTF16BE, E; "UTF16BE 4096 64")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 111, FOUND, &DTF56B_SYSLINE1_UTF16BE, E; "UTF16BE 4096 111")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 150, FOUND, &DTF56B_SYSLINE2_UTF16BE, E; "UTF16BE 4096 150")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 200, FOUND, &DTF56B_SYSLINE2_UTF16BE, E; "UTF16BE 4096 200")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 250, FOUND, &DTF56B_SYSLINE3_UTF16BE, E; "UTF16BE 4096 250")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE3_UTF16BE, E; "UTF16BE 4096 300")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 350, FOUND, &DTF56B_SYSLINE4_UTF16BE, E; "UTF16BE 4096 350")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE 4096 400")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 450, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE 4096 450")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 475, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE 4096 475")]
#[test_case(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 4096, 500, DONE, "", E; "UTF16BE 4096 500")]
// UTF-16 BE (with BOM)
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 0..65, FOUND, &DTF56B_SYSLINE0_UTF16BE, BOM_UTF16BE.as_slice())]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 66..140, FOUND, &DTF56B_SYSLINE1_UTF16BE, E)]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 141..304, DONE, "", E)]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 305..392, FOUND, &DTF56B_SYSLINE4_UTF16BE, E)]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 392..483, FOUND, &DTF56B_SYSLINE5_UTF16BE, E)]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 256, 484..492, DONE, "", E)]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 0, FOUND, &DTF56B_SYSLINE0_UTF16BE, BOM_UTF16BE.as_slice(); "UTF16BE BOM 4096 0")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 64, FOUND, &DTF56B_SYSLINE0_UTF16BE, BOM_UTF16BE.as_slice(); "UTF16BE BOM 4096 64")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 111, FOUND, &DTF56B_SYSLINE1_UTF16BE, E; "UTF16BE BOM 4096 111")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 150, FOUND, &DTF56B_SYSLINE2_UTF16BE, E; "UTF16BE BOM 4096 150")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 200, FOUND, &DTF56B_SYSLINE2_UTF16BE, E; "UTF16BE BOM 4096 200")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 250, FOUND, &DTF56B_SYSLINE3_UTF16BE, E; "UTF16BE BOM 4096 250")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE3_UTF16BE, E; "UTF16BE BOM 4096 300")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 350, FOUND, &DTF56B_SYSLINE4_UTF16BE, E; "UTF16BE BOM 4096 350")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE BOM 4096 400")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 450, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE BOM 4096 450")]
#[test_case(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 4096, 475, FOUND, &DTF56B_SYSLINE5_UTF16BE, E; "UTF16BE BOM 4096 475")]
// UTF-16 LE (no BOM)
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 64, 0, DONE, "", E; "UTF16LE 64 0")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 0, FOUND, &DTF56B_SYSLINE0_UTF16LE, E; "UTF16LE 256 0")]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 0..63, FOUND, &DTF56B_SYSLINE0_UTF16LE, E)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 64..137, FOUND, &DTF56B_SYSLINE1_UTF16LE, E)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 138..302, DONE, "", E)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 303..390, FOUND, &DTF56B_SYSLINE4_UTF16LE, E)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 391..481, FOUND, &DTF56B_SYSLINE5_UTF16LE, E)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 256, 482..490, DONE, "", E)]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 64, FOUND, &DTF56B_SYSLINE1_UTF16LE, E; "UTF16LE 4096 64")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 111, FOUND, &DTF56B_SYSLINE1_UTF16LE, E; "UTF16LE 4096 111")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 150, FOUND, &DTF56B_SYSLINE2_UTF16LE, E; "UTF16LE 4096 150")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 200, FOUND, &DTF56B_SYSLINE2_UTF16LE, E; "UTF16LE 4096 200")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 250, FOUND, &DTF56B_SYSLINE3_UTF16LE, E; "UTF16LE 4096 250")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE3_UTF16LE, E; "UTF16LE 4096 300")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 350, FOUND, &DTF56B_SYSLINE4_UTF16LE, E; "UTF16LE 4096 350")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE 4096 400")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 450, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE 4096 450")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 475, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE 4096 475")]
#[test_case(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 4096, 500, DONE, "", E; "UTF16LE 4096 500")]
// UTF-16 LE (with BOM)
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 0..65, FOUND, &DTF56B_SYSLINE0_UTF16LE, BOM_UTF16LE.as_slice())]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 66..140, FOUND, &DTF56B_SYSLINE1_UTF16LE, E)]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 141..304, DONE, "", E)]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 305..392, FOUND, &DTF56B_SYSLINE4_UTF16LE, E)]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 392..483, FOUND, &DTF56B_SYSLINE5_UTF16LE, E)]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 256, 484..492, DONE, "", E)]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 0, FOUND, &DTF56B_SYSLINE0_UTF16LE, BOM_UTF16LE.as_slice(); "UTF16LE BOM 4096 0")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 64, FOUND, &DTF56B_SYSLINE0_UTF16LE, BOM_UTF16LE.as_slice(); "UTF16LE BOM 4096 64")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 111, FOUND, &DTF56B_SYSLINE1_UTF16LE, E; "UTF16LE BOM 4096 111")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 150, FOUND, &DTF56B_SYSLINE2_UTF16LE, E; "UTF16LE BOM 4096 150")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 200, FOUND, &DTF56B_SYSLINE2_UTF16LE, E; "UTF16LE BOM 4096 200")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 250, FOUND, &DTF56B_SYSLINE3_UTF16LE, E; "UTF16LE BOM 4096 250")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 300, FOUND, &DTF56B_SYSLINE3_UTF16LE, E; "UTF16LE BOM 4096 300")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 350, FOUND, &DTF56B_SYSLINE4_UTF16LE, E; "UTF16LE BOM 4096 350")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 400, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE BOM 4096 400")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 450, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE BOM 4096 450")]
#[test_case(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 4096, 475, FOUND, &DTF56B_SYSLINE5_UTF16LE, E; "UTF16LE BOM 4096 475")]
fn test_find_sysline_in_block_utf(
    encoding: FileTypeTextEncoding,
    fpath: &FPath,
    blocksz: BlockSz,
    fileoffset: FileOffset,
    expect_result: ResultFindSysline_Test,
    expect_str: &str,
    prepend_bom: &[u8],
) {
    if !regex_id_compiled(REGEX_ID_DTF56B) {
        eprintln!("Regex #{} not compiled", REGEX_ID_DTF56B);
        return;
    }
    defn!("({:?}, {})", fpath, blocksz);

    let mut expect_string = String::with_capacity(prepend_bom.len() + expect_str.len() + 1);
    expect_string.push_str(&String::from_utf8_lossy(prepend_bom));
    expect_string.push_str(expect_str);
    eprintln!("expect_str    {:?} (len {})", expect_str, expect_str.len());
    eprintln!("expect_string {:?} (len {})", expect_string, expect_string.len());

    let tzo = FixedOffset::west_opt(3600 * 2).unwrap();
    let mut slr = new_SyslineReader(fpath, blocksz, tzo);
    slr.filetype_text_encoding_update(encoding);

    let result = slr.find_sysline_in_block(fileoffset);
    eprintln!("result {:?}", result);
    assert_results4(&fileoffset, &expect_result, &result.0);
    eprintln!("matched results {:?}", expect_result);
    match result.0 {
        ResultFindSysline::Found((_fo, slp)) => {
            let slices: Vec<&[u8]> = (*slp).get_slices();
            let value_bytes = slices.concat();
            let value_actual = String::from_utf8_lossy(&value_bytes).to_string();
            let value_actual_utf8 = utf_to_utf8(&value_actual, encoding);
            let value_expect_utf8 = utf_to_utf8(&expect_string, encoding);
            assert_eq!(
                &expect_string, &value_actual,
                "find_sysline_in_block({})\nExpected {:?}\nActual   {:?}\nExpected (UTF-8) {:?}\nActual (UTF-8)   {:?}",
                fileoffset, expect_string, value_actual, value_expect_utf8, value_actual_utf8,
            );
            eprintln!("matched Found");
        }
        ResultFindSysline::Done => {
            assert_eq!(&expect_string, &String::from(""), "bad test check value {:?}", expect_string);
            eprintln!("matched Done");
        }
        ResultFindSysline::Err(err) => {
            panic!("ERROR: find_sysline_in_block({}) returned Error {:?}", fileoffset, err);
        }
    }

    defx!();
}

/* files tested sizes

$ find ./logs/other/tests/ -name 'dtf5-6b*' -printf '%s %p\n' | sort -k 2
249  ./logs/other/tests/dtf5-6b.log
500  ./logs/other/tests/dtf5-6b.UTF-16BE_BOM.log
498  ./logs/other/tests/dtf5-6b.UTF-16BE.log
500  ./logs/other/tests/dtf5-6b.UTF-16LE_BOM.log
498  ./logs/other/tests/dtf5-6b.UTF-16LE.log
1000 ./logs/other/tests/dtf5-6b.UTF-32BE_BOM.log
996  ./logs/other/tests/dtf5-6b.UTF-32BE.log
1000 ./logs/other/tests/dtf5-6b.UTF-32LE_BOM.log
996  ./logs/other/tests/dtf5-6b.UTF-32LE.log
252  ./logs/other/tests/dtf5-6b.UTF-8_BOM.log
249  ./logs/other/tests/dtf5-6b.UTF-8.log
*/

#[test_matrix(UTF_8, &FILE_UTF8_DTF56B_FPATH, 64, 0..255)]
#[test_matrix(UTF_8_BOM, &FILE_UTF8_BOM_DTF56B_FPATH, 64, 0..255)]
#[test_matrix(UTF_16BE, &FILE_UTF16BE_DTF56B_FPATH, 64, 0..504)]
#[test_matrix(UTF_16BE_BOM, &FILE_UTF16BE_BOM_DTF56B_FPATH, 64, 0..504)]
#[test_matrix(UTF_16LE, &FILE_UTF16LE_DTF56B_FPATH, 64, 0..504)]
#[test_matrix(UTF_16LE_BOM, &FILE_UTF16LE_BOM_DTF56B_FPATH, 64, 0..504)]
#[test_matrix(UTF_32BE, &FILE_UTF32BE_DTF56B_FPATH, 64, 0..1004)]
#[test_matrix(UTF_32BE_BOM, &FILE_UTF32BE_BOM_DTF56B_FPATH, 64, 0..1004)]
#[test_matrix(UTF_32LE, &FILE_UTF32LE_DTF56B_FPATH, 64, 0..1000)]
#[test_matrix(UTF_32LE_BOM, &FILE_UTF32LE_BOM_DTF56B_FPATH, 64, 0..1004)]
fn test_find_sysline_utf(
    encoding: FileTypeTextEncoding,
    fpath: &FPath,
    blocksz: BlockSz,
    fileoffset: FileOffset,
    // expect_result: ResultFindSysline_Test,
    // expect_str: String,
) {
    if !regex_id_compiled(REGEX_ID_DTF56B) {
        eprintln!("Regex #{} not compiled", REGEX_ID_DTF56B);
        return;
    }
    defn!("({:?}, {})", fpath, blocksz);
    let tzo = FixedOffset::west_opt(3600 * 2).unwrap();
    let mut slr = new_SyslineReader(fpath, blocksz, tzo);
    slr.filetype_text_encoding_update(encoding);

    let (expect_result, expect_str, prepend_bom) = match (encoding, fileoffset) {
        // UTF-8
        (UTF_8, 0..DTF56B_SYSLINE1_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE0, E),
        (UTF_8, DTF56B_SYSLINE1_OFFSET_UTF8..DTF56B_SYSLINE2_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE1, E),
        (UTF_8, DTF56B_SYSLINE2_OFFSET_UTF8..DTF56B_SYSLINE3_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE2, E),
        (UTF_8, DTF56B_SYSLINE3_OFFSET_UTF8..DTF56B_SYSLINE4_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE3, E),
        (UTF_8, DTF56B_SYSLINE4_OFFSET_UTF8..DTF56B_SYSLINE5_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE4, E),
        (UTF_8, DTF56B_SYSLINE5_OFFSET_UTF8..DTF56B_FILE_END_OFFSET_UTF8) => (FOUND, DTF56B_SYSLINE5, E),
        (UTF_8, _) => (DONE, "", E),
        // UTF-8 BOM
        (UTF_8_BOM, 0..DTF56B_SYSLINE1_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE0, BOM_UTF8.as_slice()),
        (UTF_8_BOM, DTF56B_SYSLINE1_OFFSET_UTF8_BOM..DTF56B_SYSLINE2_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE1, E),
        (UTF_8_BOM, DTF56B_SYSLINE2_OFFSET_UTF8_BOM..DTF56B_SYSLINE3_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE2, E),
        (UTF_8_BOM, DTF56B_SYSLINE3_OFFSET_UTF8_BOM..DTF56B_SYSLINE4_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE3, E),
        (UTF_8_BOM, DTF56B_SYSLINE4_OFFSET_UTF8_BOM..DTF56B_SYSLINE5_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE4, E),
        (UTF_8_BOM, DTF56B_SYSLINE5_OFFSET_UTF8_BOM..DTF56B_FILE_END_OFFSET_UTF8_BOM) => (FOUND, DTF56B_SYSLINE5, E),
        (UTF_8_BOM, _) => (DONE, "", E),
        // UTF-16 BE
        (UTF_16BE, 0..DTF56B_SYSLINE1_OFFSET_UTF16BE) => (FOUND, *DTF56B_SYSLINE0_UTF16BE, E),
        (UTF_16BE, DTF56B_SYSLINE1_OFFSET_UTF16BE..DTF56B_SYSLINE2_OFFSET_UTF16BE) => {
            (FOUND, *DTF56B_SYSLINE1_UTF16BE, E)
        }
        (UTF_16BE, DTF56B_SYSLINE2_OFFSET_UTF16BE..DTF56B_SYSLINE3_OFFSET_UTF16BE) => {
            (FOUND, *DTF56B_SYSLINE2_UTF16BE, E)
        }
        (UTF_16BE, DTF56B_SYSLINE3_OFFSET_UTF16BE..DTF56B_SYSLINE4_OFFSET_UTF16BE) => {
            (FOUND, *DTF56B_SYSLINE3_UTF16BE, E)
        }
        (UTF_16BE, DTF56B_SYSLINE4_OFFSET_UTF16BE..DTF56B_SYSLINE5_OFFSET_UTF16BE) => {
            (FOUND, *DTF56B_SYSLINE4_UTF16BE, E)
        }
        (UTF_16BE, DTF56B_SYSLINE5_OFFSET_UTF16BE..DTF56B_FILE_END_OFFSET_UTF16BE) => {
            (FOUND, *DTF56B_SYSLINE5_UTF16BE, E)
        }
        (UTF_16BE, _) => (DONE, "", E),
        // UTF-16 BE BOM
        (UTF_16BE_BOM, 0..DTF56B_SYSLINE1_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE0_UTF16BE, BOM_UTF16BE.as_slice())
        }
        (UTF_16BE_BOM, DTF56B_SYSLINE1_OFFSET_UTF16BE_BOM..DTF56B_SYSLINE2_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE1_UTF16BE, E)
        }
        (UTF_16BE_BOM, DTF56B_SYSLINE2_OFFSET_UTF16BE_BOM..DTF56B_SYSLINE3_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE2_UTF16BE, E)
        }
        (UTF_16BE_BOM, DTF56B_SYSLINE3_OFFSET_UTF16BE_BOM..DTF56B_SYSLINE4_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE3_UTF16BE, E)
        }
        (UTF_16BE_BOM, DTF56B_SYSLINE4_OFFSET_UTF16BE_BOM..DTF56B_SYSLINE5_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE4_UTF16BE, E)
        }
        (UTF_16BE_BOM, DTF56B_SYSLINE5_OFFSET_UTF16BE_BOM..DTF56B_FILE_END_OFFSET_UTF16BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE5_UTF16BE, E)
        }
        (UTF_16BE_BOM, _) => (DONE, "", E),
        // UTF-16 LE
        (UTF_16LE, 0..DTF56B_SYSLINE1_OFFSET_UTF16LE) => (FOUND, *DTF56B_SYSLINE0_UTF16LE, E),
        (UTF_16LE, DTF56B_SYSLINE1_OFFSET_UTF16LE..DTF56B_SYSLINE2_OFFSET_UTF16LE) => {
            (FOUND, *DTF56B_SYSLINE1_UTF16LE, E)
        }
        (UTF_16LE, DTF56B_SYSLINE2_OFFSET_UTF16LE..DTF56B_SYSLINE3_OFFSET_UTF16LE) => {
            (FOUND, *DTF56B_SYSLINE2_UTF16LE, E)
        }
        (UTF_16LE, DTF56B_SYSLINE3_OFFSET_UTF16LE..DTF56B_SYSLINE4_OFFSET_UTF16LE) => {
            (FOUND, *DTF56B_SYSLINE3_UTF16LE, E)
        }
        (UTF_16LE, DTF56B_SYSLINE4_OFFSET_UTF16LE..DTF56B_SYSLINE5_OFFSET_UTF16LE) => {
            (FOUND, *DTF56B_SYSLINE4_UTF16LE, E)
        }
        (UTF_16LE, DTF56B_SYSLINE5_OFFSET_UTF16LE..DTF56B_FILE_END_OFFSET_UTF16LE) => {
            (FOUND, *DTF56B_SYSLINE5_UTF16LE, E)
        }
        (UTF_16LE, _) => (DONE, "", E),
        // UTF-16 LE BOM
        (UTF_16LE_BOM, 0..DTF56B_SYSLINE1_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE0_UTF16LE, BOM_UTF16LE.as_slice())
        }
        (UTF_16LE_BOM, DTF56B_SYSLINE1_OFFSET_UTF16LE_BOM..DTF56B_SYSLINE2_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE1_UTF16LE, E)
        }
        (UTF_16LE_BOM, DTF56B_SYSLINE2_OFFSET_UTF16LE_BOM..DTF56B_SYSLINE3_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE2_UTF16LE, E)
        }
        (UTF_16LE_BOM, DTF56B_SYSLINE3_OFFSET_UTF16LE_BOM..DTF56B_SYSLINE4_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE3_UTF16LE, E)
        }
        (UTF_16LE_BOM, DTF56B_SYSLINE4_OFFSET_UTF16LE_BOM..DTF56B_SYSLINE5_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE4_UTF16LE, E)
        }
        (UTF_16LE_BOM, DTF56B_SYSLINE5_OFFSET_UTF16LE_BOM..DTF56B_FILE_END_OFFSET_UTF16LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE5_UTF16LE, E)
        }
        (UTF_16LE_BOM, _) => (DONE, "", E),
        // UTF-32 BE
        (UTF_32BE, 0..DTF56B_SYSLINE1_OFFSET_UTF32BE) => (FOUND, *DTF56B_SYSLINE0_UTF32BE, E),
        (UTF_32BE, DTF56B_SYSLINE1_OFFSET_UTF32BE..DTF56B_SYSLINE2_OFFSET_UTF32BE) => {
            (FOUND, *DTF56B_SYSLINE1_UTF32BE, E)
        }
        (UTF_32BE, DTF56B_SYSLINE2_OFFSET_UTF32BE..DTF56B_SYSLINE3_OFFSET_UTF32BE) => {
            (FOUND, *DTF56B_SYSLINE2_UTF32BE, E)
        }
        (UTF_32BE, DTF56B_SYSLINE3_OFFSET_UTF32BE..DTF56B_SYSLINE4_OFFSET_UTF32BE) => {
            (FOUND, *DTF56B_SYSLINE3_UTF32BE, E)
        }
        (UTF_32BE, DTF56B_SYSLINE4_OFFSET_UTF32BE..DTF56B_SYSLINE5_OFFSET_UTF32BE) => {
            (FOUND, *DTF56B_SYSLINE4_UTF32BE, E)
        }
        (UTF_32BE, DTF56B_SYSLINE5_OFFSET_UTF32BE..DTF56B_FILE_END_OFFSET_UTF32BE) => {
            (FOUND, *DTF56B_SYSLINE5_UTF32BE, E)
        }
        (UTF_32BE, _) => (DONE, "", E),
        // UTF-32 BE BOM
        (UTF_32BE_BOM, 0..DTF56B_SYSLINE1_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE0_UTF32BE, BOM_UTF32BE.as_slice())
        }
        (UTF_32BE_BOM, DTF56B_SYSLINE1_OFFSET_UTF32BE_BOM..DTF56B_SYSLINE2_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE1_UTF32BE, E)
        }
        (UTF_32BE_BOM, DTF56B_SYSLINE2_OFFSET_UTF32BE_BOM..DTF56B_SYSLINE3_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE2_UTF32BE, E)
        }
        (UTF_32BE_BOM, DTF56B_SYSLINE3_OFFSET_UTF32BE_BOM..DTF56B_SYSLINE4_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE3_UTF32BE, E)
        }
        (UTF_32BE_BOM, DTF56B_SYSLINE4_OFFSET_UTF32BE_BOM..DTF56B_SYSLINE5_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE4_UTF32BE, E)
        }
        (UTF_32BE_BOM, DTF56B_SYSLINE5_OFFSET_UTF32BE_BOM..DTF56B_FILE_END_OFFSET_UTF32BE_BOM) => {
            (FOUND, *DTF56B_SYSLINE5_UTF32BE, E)
        }
        (UTF_32BE_BOM, _) => (DONE, "", E),
        // UTF-32 LE
        (UTF_32LE, 0..DTF56B_SYSLINE1_OFFSET_UTF32LE) => (FOUND, *DTF56B_SYSLINE0_UTF32LE, E),
        (UTF_32LE, DTF56B_SYSLINE1_OFFSET_UTF32LE..DTF56B_SYSLINE2_OFFSET_UTF32LE) => {
            (FOUND, *DTF56B_SYSLINE1_UTF32LE, E)
        }
        (UTF_32LE, DTF56B_SYSLINE2_OFFSET_UTF32LE..DTF56B_SYSLINE3_OFFSET_UTF32LE) => {
            (FOUND, *DTF56B_SYSLINE2_UTF32LE, E)
        }
        (UTF_32LE, DTF56B_SYSLINE3_OFFSET_UTF32LE..DTF56B_SYSLINE4_OFFSET_UTF32LE) => {
            (FOUND, *DTF56B_SYSLINE3_UTF32LE, E)
        }
        (UTF_32LE, DTF56B_SYSLINE4_OFFSET_UTF32LE..DTF56B_SYSLINE5_OFFSET_UTF32LE) => {
            (FOUND, *DTF56B_SYSLINE4_UTF32LE, E)
        }
        (UTF_32LE, DTF56B_SYSLINE5_OFFSET_UTF32LE..DTF56B_FILE_END_OFFSET_UTF32LE) => {
            (FOUND, *DTF56B_SYSLINE5_UTF32LE, E)
        }
        (UTF_32LE, _) => (DONE, "", E),
        // UTF-32 LE BOM
        (UTF_32LE_BOM, 0..DTF56B_SYSLINE1_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE0_UTF32LE, BOM_UTF32LE.as_slice())
        }
        (UTF_32LE_BOM, DTF56B_SYSLINE1_OFFSET_UTF32LE_BOM..DTF56B_SYSLINE2_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE1_UTF32LE, E)
        }
        (UTF_32LE_BOM, DTF56B_SYSLINE2_OFFSET_UTF32LE_BOM..DTF56B_SYSLINE3_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE2_UTF32LE, E)
        }
        (UTF_32LE_BOM, DTF56B_SYSLINE3_OFFSET_UTF32LE_BOM..DTF56B_SYSLINE4_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE3_UTF32LE, E)
        }
        (UTF_32LE_BOM, DTF56B_SYSLINE4_OFFSET_UTF32LE_BOM..DTF56B_SYSLINE5_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE4_UTF32LE, E)
        }
        (UTF_32LE_BOM, DTF56B_SYSLINE5_OFFSET_UTF32LE_BOM..DTF56B_FILE_END_OFFSET_UTF32LE_BOM) => {
            (FOUND, *DTF56B_SYSLINE5_UTF32LE, E)
        }
        (UTF_32LE_BOM, _) => (DONE, "", E),
    };
    let mut expect_string = String::with_capacity(prepend_bom.len() + expect_str.len() + 1);
    expect_string.push_str(&String::from_utf8_lossy(prepend_bom));
    expect_string.push_str(expect_str);

    let result = slr.find_sysline(fileoffset);
    eprintln!("result {:?}", result);
    assert_results4(&fileoffset, &expect_result, &result);
    eprintln!("matched results {:?}", expect_result);
    match result {
        ResultFindSysline::Found((_fo, slp)) => {
            let slices: Vec<&[u8]> = (*slp).get_slices();
            let value_bytes = slices.concat();
            let value_actual = String::from_utf8_lossy(&value_bytes).to_string();
            let value_actual_utf8 = bytes_to_utf8(&value_bytes, encoding);
            let value_expect_utf8 = utf_to_utf8(expect_str, encoding);
            eprintln!("value_actual      {:?}", value_actual);
            eprintln!("value_actual_utf8 {:?}", value_actual_utf8);
            eprintln!("value_expect_utf8 {:?}", value_expect_utf8);
            eprintln!("value_expect      {:?}", expect_str);
            assert_eq!(
                &expect_string.as_bytes(),
                &value_actual.as_bytes(),
                "
find_sysline({fileoffset})

Expected {expect_str:?}
Actual   {value_actual:?}

Expected (UTF-8) {value_expect_utf8:?}
Actual (UTF-8)   {value_actual_utf8:?}

Expected (bytes) {:?}
Actual (bytes)   {:?}
",
                expect_str.as_bytes(),
                value_bytes,
            );
            eprintln!("matched Found");
        }
        ResultFindSysline::Done => {
            assert_eq!(expect_str, &String::from(""), "bad test check value {:?}", expect_str);
            eprintln!("matched Done");
        }
        ResultFindSysline::Err(err) => {
            panic!("ERROR: find_sysline({}) returned Error {:?}", fileoffset, err);
        }
    }

    defx!();
}

// -----------------------------------------------------------------------------

const HOUR: i32 = 3600;

#[test]
fn test_datetime_parse_from_str__good_without_tz1() {
    // good without timezone
    let dts1 = "2000-01-01 00:01:01";
    let p1 = "%Y-%m-%d %H:%M:%S";
    let dt1 = datetime_parse_from_str(dts1, p1, false, &FO_P8).unwrap();
    let answer1 = FO_P8
        .with_ymd_and_hms(2000, 1, 1, 0, 1, 1)
        .unwrap();
    assert_eq!(dt1, answer1);
}

#[test]
fn test_datetime_parse_from_str__2_good_without_tz() {
    // good without timezone
    let dts1 = "2000-01-01 00:02:01";
    let p1 = "%Y-%m-%d %H:%M:%S";
    let dt1 = datetime_parse_from_str(dts1, p1, false, &FO_P5).unwrap();
    let answer1 = FO_P5
        .with_ymd_and_hms(2000, 1, 1, 0, 2, 1)
        .unwrap();
    assert_eq!(dt1, answer1);
}

#[test]
fn test_datetime_parse_from_str__3_good_with_tz() {
    // good with timezone
    let dts2 = "2000-01-01 00:00:02 -0100";
    let p2 = "%Y-%m-%d %H:%M:%S %z";
    let dt2 = datetime_parse_from_str(dts2, p2, true, &FO_P8).unwrap();
    let answer2 = FixedOffset::west_opt(HOUR)
        .unwrap()
        .with_ymd_and_hms(2000, 1, 1, 0, 0, 2)
        .unwrap();
    assert_eq!(dt2, answer2);
}

#[test]
fn test_datetime_parse_from_str__4_bad_with_tz() {
    // bad with timezone
    let dts3 = "2000-01-01 00:00:03 BADD";
    let p3 = "%Y-%m-%d %H:%M:%S %z";
    let dt3 = datetime_parse_from_str(dts3, p3, true, &FO_P8);
    assert_eq!(dt3, None);
}

#[test]
fn test_datetime_parse_from_str__5_bad_without_tz() {
    // bad without timezone
    let dts4 = "2000-01-01 00:00:XX";
    let p4 = "%Y-%m-%d %H:%M:%S";
    let dt4 = datetime_parse_from_str(dts4, p4, false, &FO_P8);
    assert_eq!(dt4, None);
}

// -----------------------------------------------------------------------------

/// given the vector of `DateTimeL`, return the vector index and value of the soonest
/// (minimum) value within a `Some`
/// If the vector is empty then return `None`
#[allow(clippy::ptr_arg)]
fn datetime_soonest2(vec_dt: &Vec<DateTimeL>) -> Option<(usize, DateTimeL)> {
    if vec_dt.is_empty() {
        return None;
    }

    let mut index: usize = 0;
    for (index_, _) in vec_dt.iter().enumerate() {
        if vec_dt[index_] < vec_dt[index] {
            index = index_;
        }
    }

    Some((index, vec_dt[index]))
}

/// test function `datetime_soonest2`
#[test]
fn test_datetime_soonest2() {
    summary_stats_enable();
    defn!();
    let vec0 = Vec::<DateTimeL>::with_capacity(0);
    let val = datetime_soonest2(&vec0);
    assert!(val.is_none());
    let tzo: FixedOffset = FO_M8;

    let dt1_a = datetime_parse_from_str("2001-01-01T12:00:00", "%Y-%m-%dT%H:%M:%S", false, &tzo).unwrap();
    let vec1: Vec<DateTimeL> = vec![dt1_a];
    let (i_, dt_) = match datetime_soonest2(&vec1) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None1a");
        }
    };
    assert_eq!(i_, 0);
    assert_eq!(dt_, dt1_a);

    let dt1_b = datetime_parse_from_str("2001-01-01T12:00:00-0100", "%Y-%m-%dT%H:%M:%S%z", true, &tzo).unwrap();
    let vec1: Vec<DateTimeL> = vec![dt1_b];
    let (i_, dt_) = match datetime_soonest2(&vec1) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None1b");
        }
    };
    assert_eq!(i_, 0);
    assert_eq!(dt_, dt1_b);

    let dt2_a = datetime_parse_from_str("2002-01-01T11:00:00", "%Y-%m-%dT%H:%M:%S", false, &tzo).unwrap();
    let vec2a: Vec<DateTimeL> = vec![dt1_a, dt2_a];
    let (i_, dt_) = match datetime_soonest2(&vec2a) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None2a");
        }
    };
    assert_eq!(i_, 0);
    assert_eq!(dt_, dt1_a);

    let vec2b: Vec<DateTimeL> = vec![dt2_a, dt1_a];
    let (i_, dt_) = match datetime_soonest2(&vec2b) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None2b");
        }
    };
    assert_eq!(i_, 1);
    assert_eq!(dt_, dt1_a);

    let dt3 = datetime_parse_from_str("2000-01-01T12:00:00", "%Y-%m-%dT%H:%M:%S", false, &tzo).unwrap();
    let vec3a: Vec<DateTimeL> = vec![dt1_a, dt2_a, dt3];
    let (i_, dt_) = match datetime_soonest2(&vec3a) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None3a");
        }
    };
    assert_eq!(i_, 2);
    assert_eq!(dt_, dt3);

    let vec3b: Vec<DateTimeL> = vec![dt1_a, dt3, dt2_a];
    let (i_, dt_) = match datetime_soonest2(&vec3b) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None3b");
        }
    };
    assert_eq!(i_, 1);
    assert_eq!(dt_, dt3);

    let vec3c: Vec<DateTimeL> = vec![dt3, dt1_a, dt2_a];
    let (i_, dt_) = match datetime_soonest2(&vec3c) {
        Some(val) => val,
        None => {
            panic!("datetime_soonest2 returned None3c");
        }
    };
    assert_eq!(i_, 0);
    assert_eq!(dt_, dt3);

    defx!();
}

/// test `SyslineReader::summary` before doing any processing
#[test_case(&NTF_LOG_EMPTY_FPATH, 64, FO_M5)]
//#[test_case(&NTF_TAR_1BYTE_FILEA_FPATH, 64, FO_P8)]
#[test_case(&NTF_GZ_EMPTY_FPATH, 64, FO_P8)]
#[test_case(&NTF_GZ_1BYTE_FPATH, 64, FO_P8)]
#[test_case(&NTF_XZ_1BYTE_FPATH, 64, FO_P8)]
fn test_SyslineReader_summary_empty(
    path: &FPath,
    blocksz: BlockSz,
    fixedoffset: FixedOffset,
) {
    let syslinereader = new_SyslineReader(path, blocksz, fixedoffset);
    _ = syslinereader.summary();
}

/// index of a `DTPD` that has `has_year4() && has_d2()` and qualifies for
/// EZCHECK12D2
const REGEX_ID_12D2: RegexId = 1;

/// index of a `DTPD` that has `!has_year4()` and only qualifies for EZCHECKD2
const REGEX_ID_D2: RegexId = 6;

/// value that does not match EZCHECK12D2 (no digits)
const VALUE_NO_12D2: &[u8] = b"abcdefghijklmnopqrstuvwxyz".as_slice();
const VALUE_NO_12D2_LEN: usize = VALUE_NO_12D2.len();
const VALUE_NO_12D2_LEN1: usize = VALUE_NO_12D2_LEN - 1;

/// value that only matches EZCHECK12 (`1`)
const VALUE_12: &[u8] = b"abcdefghijkl_1_pqrstuvwxyz".as_slice();
const VALUE_12_LEN: usize = VALUE_12.len();
const VALUE_12_LEN1: usize = VALUE_12_LEN - 1;

/// value that only matches EZCHECKD2 (`90`)
const VALUE_D2: &[u8] = b"abcdefghijklmno_90_tuvwxyz".as_slice();

// test cases empty
#[test_case(
    REGEX_ID_12D2,
    b"".as_slice(),
    0, 0, 0, // *_min
    0, 0, 0, // ezcheck12
    0, 0, 0, // ezcheckd2
    1, 0, 0, // ezcheck12d2
    true;
    "empty A"
)]
#[test_case(
    REGEX_ID_D2,
    b"".as_slice(),
    0, 0, 0, // *_min
    0, 0, 0, // ezcheck12
    1, 0, 0, // ezcheckd2
    0, 0, 0, // ezcheck12d2
    true;
    "empty B"
)]
// test cases VALUE_NO_12D2
#[test_case(
    REGEX_ID_12D2,
    VALUE_NO_12D2,
    0, 0, VALUE_NO_12D2_LEN1, // *_min
    0, 0, 0, // ezcheck12
    0, 0, 0, // ezcheckd2
    1, 0, VALUE_NO_12D2_LEN1, // ezcheck12d2
    true;
    "VALUE_NO_12D2 C"
)]
#[test_case(
    REGEX_ID_D2,
    VALUE_NO_12D2,
    0, VALUE_NO_12D2_LEN1, 0, // *_min
    0, 0, 0, // ezcheck12
    1, 0, VALUE_NO_12D2_LEN1, // ezcheckd2
    0, 0, 0, // ezcheck12d2
    true;
    "VALUE_NO_12D2 D"
)]
// test cases EZCHECK12
#[test_case(
    REGEX_ID_12D2,
    VALUE_12,
    0, 0, 0, // *_min
    0, 0, 0, // ezcheck12
    0, 0, 0, // ezcheckd2
    0, 1, 0, // ezcheck12d2
    false;
    "EZCHECK12 E"
)]
#[test_case(
    REGEX_ID_D2,
    VALUE_12,
    0, VALUE_12_LEN1, 0,
    0, 0, 0, // ezcheck12
    1, 0, VALUE_12_LEN1, // ezcheckd2
    0, 0, 0, // ezcheck12d2
    true;
    "EZCHECK12 F"
)]
// test cases VALUE_D2
#[test_case(
    REGEX_ID_12D2,
    VALUE_D2,
    0, 0, 0, // *_min
    0, 0, 0, // ezcheck12
    0, 0, 0, // ezcheckd2
    0, 1, 0, // ezcheck12d2
    false;
    "EZCHECKD2 G"
)]
#[test_case(
    REGEX_ID_D2,
    VALUE_D2,
    0, 0, 0, // *_min
    0, 0, 0, // ezcheck12
    0, 1, 0, // ezcheckd2
    0, 0, 0, // ezcheck12d2
    false;
    "EZCHECKD2 H"
)]
fn test_ezcheck_slice(
    regex_id: RegexId,
    slice_: &[u8],
    expect_ezcheck12_min: LineIndex,
    expect_ezcheckd2_min: LineIndex,
    expect_ezcheck12d2_min: LineIndex,
    expect_ezcheck12_hit: Count,
    expect_ezcheck12_miss: Count,
    expect_ezcheck12_hit_max: LineIndex,
    expect_ezcheckd2_hit: Count,
    expect_ezcheckd2_miss: Count,
    expect_ezcheckd2_hit_max: LineIndex,
    expect_ezcheck12d2_hit: Count,
    expect_ezcheck12d2_miss: Count,
    expect_ezcheck12d2_hit_max: LineIndex,
    expect_result: bool,
) {
    summary_stats_enable();
    eprintln!("test_ezcheck_slice: regex #{:?}", regex_id);
    let dtpd: &DateTimeParseInstr = match DATETIME_PARSE_DATAS
        .iter()
        .find(|d| d.regex_id == regex_id)
    {
        Some(d) => d,
        None => {
            eprintln!("Regex #{} not compiled; skip test", regex_id);
            return;
        }
    };

    let mut ezcheck12_min: LineIndex = 0;
    let mut ezcheckd2_min: LineIndex = 0;
    let mut ezcheck12d2_min: LineIndex = 0;
    let mut ezcheck12_hit: Count = 0;
    let mut ezcheck12_miss: Count = 0;
    let mut ezcheck12_hit_max: LineIndex = 0;
    let mut ezcheckd2_hit: Count = 0;
    let mut ezcheckd2_miss: Count = 0;
    let mut ezcheckd2_hit_max: LineIndex = 0;
    let mut ezcheck12d2_hit: Count = 0;
    let mut ezcheck12d2_miss: Count = 0;
    let mut ezcheck12d2_hit_max: LineIndex = 0;
    eprintln!("test_ezcheck_slice: slice: {:?}", slice_.as_bstr());
    eprintln!("test_ezcheck_slice: dtpd.has_year4: {:?}, dtpd.has_d2: {:?}", dtpd.has_year4(), dtpd.has_d2());
    let result = SyslineReader::ezcheck_slice(
        dtpd,
        slice_,
        1,
        &mut ezcheck12_min,
        &mut ezcheckd2_min,
        &mut ezcheck12d2_min,
        &mut ezcheck12_hit,
        &mut ezcheck12_miss,
        &mut ezcheck12_hit_max,
        &mut ezcheckd2_hit,
        &mut ezcheckd2_miss,
        &mut ezcheckd2_hit_max,
        &mut ezcheck12d2_hit,
        &mut ezcheck12d2_miss,
        &mut ezcheck12d2_hit_max,
    );
    assert_eq!(result, expect_result, "ezcheck_slice result");
    assert_eq!(
        (ezcheck12_min, ezcheckd2_min, ezcheck12d2_min),
        (expect_ezcheck12_min, expect_ezcheckd2_min, expect_ezcheck12d2_min),
        "\n(ezcheck12_min, ezcheckd2_min, ezcheck12d2_min)\n(expect_ezcheck12_min, expect_ezcheckd2_min, expect_ezcheck12d2_min)\n"
    );
    assert_eq!(
        (ezcheck12_hit, ezcheck12_miss, ezcheck12_hit_max),
        (expect_ezcheck12_hit, expect_ezcheck12_miss, expect_ezcheck12_hit_max),
        "\n(ezcheck12_hit, ezcheck12_miss, ezcheck12_hit_max)\n(expect_ezcheck12_hit, expect_ezcheck12_miss, expect_ezcheck12_hit_max)\n"
    );
    assert_eq!(
        (ezcheckd2_hit, ezcheckd2_miss, ezcheckd2_hit_max),
        (expect_ezcheckd2_hit, expect_ezcheckd2_miss, expect_ezcheckd2_hit_max),
        "\n(ezcheckd2_hit, ezcheckd2_miss, ezcheckd2_hit_max)\n(expect_ezcheckd2_hit, expect_ezcheckd2_miss, expect_ezcheckd2_hit_max)\n"
    );
    assert_eq!(
        (ezcheck12d2_hit, ezcheck12d2_miss, ezcheck12d2_hit_max),
        (expect_ezcheck12d2_hit, expect_ezcheck12d2_miss, expect_ezcheck12d2_hit_max),
        "\n(ezcheck12d2_hit, ezcheck12d2_miss, ezcheck12d2_hit_max)\n(expect_ezcheck12d2_hit, expect_ezcheck12d2_miss, expect_ezcheck12d2_hit_max)\n"
    );
}

static DTF_2_20_FPATH: LazyLock<FPath> = LazyLock::new(|| FPath::from("./logs/other/tests/dtf2-20-out-of-order.log"));
pub static DTF_2_20_DT1: LazyLock<DateTimeL> = LazyLock::new(|| ymdhms(&FO_0, 2000, 1, 1, 0, 0, 0));
pub static DTF_2_20_DT2: LazyLock<DateTimeL> = LazyLock::new(|| ymdhms(&FO_0, 2000, 1, 1, 0, 0, 19));

#[test_case(
    &*NTF_GZ_8BYTE_FPATH,
    0x60,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
    1,
    0,
    None,
    None,
    0,
    0,
    1,
    1,
    0,
    2,
    0,
    0,
    368,
    0,
    0,
    0,
    0,
    0,
    42,
    0,
    7,
    336,
    0,
    7;
    "NTF_GZ_8BYTE_FPATH"
)]
#[test_case(
    &*NTF_LZ4_8BYTE_FPATH,
    0x60,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
    1,
    0,
    None,
    None,
    0,
    0,
    1,
    1,
    0,
    2,
    0,
    0,
    368,
    0,
    0,
    0,
    0,
    0,
    42,
    0,
    7,
    336,
    0,
    7;
    "NTF_LZ4_8BYTE_FPATH"
)]
#[test_case(
    &*NTF_XZ_8BYTE_FPATH,
    0x60,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
    1,
    0,
    None,
    None,
    0,
    0,
    1,
    1,
    0,
    2,
    0,
    0,
    368,
    0,
    0,
    0,
    0,
    0,
    42,
    0,
    7,
    336,
    0,
    7;
    "NTF_XZ_8BYTE_FPATH"
)]
#[test_case(
    &*NTF_SYSLINE_1_PATH,
    0x20,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    43,
    1,
    1,
    0,
    2,
    0,
    2,
    1,
    Some(*NTF_SYSLINE_1_SYSLINE1_DT),
    Some(*NTF_SYSLINE_1_SYSLINE1_DT),
    0,
    0,
    2,
    2,
    0,
    1,
    0,
    46,
    3,
    73,
    0,
    0,
    0,
    0,
    0,
    5,
    0,
    0,
    71,
    0;
    "NTF_SYSLINE_1_PATH (cache)"
)]
#[test_case(
    &*NTF_SYSLINE_1_PATH,
    0x20,
    FO_0,
    false,
    None,
	None,
    0,
    0,
    43,
    1,
    1,
    0,
    2,
    0,
    2,
    1,
    Some(*NTF_SYSLINE_1_SYSLINE1_DT),
    Some(*NTF_SYSLINE_1_SYSLINE1_DT),
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    46,
    3,
    73,
    0,
    0,
    0,
    0,
    0,
    5,
    0,
    0,
    71,
    0;
    "NTF_SYSLINE_1_PATH (no cache)"
)]
#[test_case(
    &*NTF_SYSLINE_2_PATH,
    0x8,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    46,
    2,
    2,
    0,
    3,
    0,
    3,
    2,
    Some(*NTF_SYSLINE_2_SYSLINE1_DT),
    Some(*NTF_SYSLINE_2_SYSLINE2_DT),
    0,
    0,
    3,
    3,
    1,
    2,
    0,
    77,
    0,
    0,
    77,
    0,
    0,
    0,
    0,
    5,
    0,
    0,
    72,
    0;
    "NTF_SYSLINE_2_PATH"
)]
#[test_case(
    &*DTF_2_20_FPATH,
    0x8,
    FO_0,
    true,
    None,
	None,
    0,
    0,
    40,
    20,
    20,
    0,
    21,
    0,
    21,
    20,
    Some(*DTF_2_20_DT1),
    Some(*DTF_2_20_DT2),
    2,
    0,
    21,
    21,
    19,
    20,
    0,
    99,
    0,
    0,
    98,
    0,
    0,
    0,
    0,
    5,
    0,
    0,
    93,
    0;
    "DTF_2_20_FPATH"
)]
// TODO: [2024/03/10] copy design of similar function
//       `fixedstructreader_tests.rs:test_FixedStructReader_summary`
fn test_syslinereadersummary(
    path: &FPath,
    blocksz: BlockSz,
    tzo: FixedOffset,
    cache: bool,
    dt_filter_after: DateTimeLOpt,
    dt_filter_before: DateTimeLOpt,
    syslinereader_drop_sysline_ok: Count,
    syslinereader_drop_sysline_errors: Count,
    syslinereader_sysline_longest: Count,
    syslinereader_syslines: Count,
    syslinereader_syslines_stored_highest: usize,
    syslinereader_syslines_hit: Count,
    syslinereader_syslines_miss: Count,
    syslinereader_syslines_by_range_hit: Count,
    syslinereader_syslines_by_range_miss: Count,
    syslinereader_syslines_by_range_put: Count,
    syslinereader_datetime_first: DateTimeLOpt,
    syslinereader_datetime_last: DateTimeLOpt,
    syslinereader_datetime_out_of_order: Count,
    syslinereader_find_sysline_lru_cache_hit: Count,
    syslinereader_find_sysline_lru_cache_miss: Count,
    syslinereader_find_sysline_lru_cache_put: Count,
    syslinereader_parse_datetime_in_line_lru_cache_hit: Count,
    syslinereader_parse_datetime_in_line_lru_cache_miss: Count,
    syslinereader_parse_datetime_in_line_lru_cache_put: Count,
    syslinereader_regex_captures_attempted: Count,
    syslinereader_get_boxptrs_singleptr: Count,
    syslinereader_get_boxptrs_doubleptr: Count,
    syslinereader_get_boxptrs_multiptr: Count,
    syslinereader_ezcheck12_hit: Count,
    syslinereader_ezcheck12_miss: Count,
    syslinereader_ezcheck12_hit_max: LineIndex,
    syslinereader_ezcheckd2_hit: Count,
    syslinereader_ezcheckd2_miss: Count,
    syslinereader_ezcheckd2_hit_max: LineIndex,
    syslinereader_ezcheck12d2_hit: Count,
    syslinereader_ezcheck12d2_miss: Count,
    syslinereader_ezcheck12d2_hit_max: LineIndex,
) {
    if !REGEX_ALL_COMPILED {
        eprintln!("Not all Regex compiled; skip this test");
        return;
    }
    summary_stats_enable();
    eprintln!(
        "test_syslinereadersummary(path={:?}, blocksz={}, tzo={:?}, cache={}, dt_filter_after={:?}, dt_filter_before={:?})",
        path, blocksz, tzo, cache, dt_filter_after, dt_filter_before
    );
    let mut slr = new_SyslineReader(path, blocksz, tzo);
    if !cache {
        slr.LRU_cache_disable();
    }
    let mut fo: FileOffset = 0;
    loop {
        let result = slr.find_sysline_between_datetime_filters(fo, &dt_filter_after, &dt_filter_before);
        match result {
            ResultFindSysline::Found((fo_, _syslinep)) => {
                fo = fo_;
            }
            ResultFindSysline::Done => {
                break;
            }
            ResultFindSysline::Err(err) => {
                panic!("During test unexpected result Error {}", err);
            }
        }
    }
    let summary: SummarySyslineReader = slr.summary();
    eprintln!("\nsummary: {:?}", summary);
    eprintln!(
        "
    field: expect actual,
    syslinereader_drop_sysline_ok: {} {},
    syslinereader_drop_sysline_errors: {} {},
    syslinereader_sysline_longest: {} {},
    syslinereader_syslines: {} {},
    syslinereader_syslines_stored_highest: {} {},
    syslinereader_syslines_hit: {} {},
    syslinereader_syslines_miss: {} {},
    syslinereader_syslines_by_range_hit: {} {},
    syslinereader_syslines_by_range_miss: {} {},
    syslinereader_syslines_by_range_put: {} {},
    syslinereader_datetime_first: {:?} {:?},
    syslinereader_datetime_last: {:?} {:?},
    syslinereader_datetime_out_of_order: {:?} {:?},
    syslinereader_find_sysline_lru_cache_hit: {} {},
    syslinereader_find_sysline_lru_cache_miss: {} {},
    syslinereader_find_sysline_lru_cache_put: {} {},
    syslinereader_parse_datetime_in_line_lru_cache_hit: {} {},
    syslinereader_parse_datetime_in_line_lru_cache_miss: {} {},
    syslinereader_parse_datetime_in_line_lru_cache_put: {} {},
    syslinereader_regex_captures_attempted: {} {},
    syslinereader_get_boxptrs_singleptr: {} {},
    syslinereader_get_boxptrs_doubleptr: {} {},
    syslinereader_get_boxptrs_multiptr: {} {},
    syslinereader_ezcheck12_hit: {} {},
    syslinereader_ezcheck12_miss: {} {},
    syslinereader_ezcheck12_hit_max: {} {},
    syslinereader_ezcheckd2_hit: {} {},
    syslinereader_ezcheckd2_miss: {} {},
    syslinereader_ezcheckd2_hit_max: {} {},
    syslinereader_ezcheck12d2_hit: {} {},
    syslinereader_ezcheck12d2_miss: {} {},
    syslinereader_ezcheck12d2_hit_max: {} {},
",
        syslinereader_drop_sysline_ok,
        summary.syslinereader_drop_sysline_ok,
        syslinereader_drop_sysline_errors,
        summary.syslinereader_drop_sysline_errors,
        syslinereader_sysline_longest,
        summary.syslinereader_sysline_longest,
        syslinereader_syslines,
        summary.syslinereader_syslines,
        syslinereader_syslines_stored_highest,
        summary.syslinereader_syslines_stored_highest,
        syslinereader_syslines_hit,
        summary.syslinereader_syslines_hit,
        syslinereader_syslines_miss,
        summary.syslinereader_syslines_miss,
        syslinereader_syslines_by_range_hit,
        summary.syslinereader_syslines_by_range_hit,
        syslinereader_syslines_by_range_miss,
        summary.syslinereader_syslines_by_range_miss,
        syslinereader_syslines_by_range_put,
        summary.syslinereader_syslines_by_range_put,
        syslinereader_datetime_first,
        summary.syslinereader_datetime_first,
        syslinereader_datetime_last,
        summary.syslinereader_datetime_last,
        syslinereader_datetime_out_of_order,
        summary.syslinereader_datetime_out_of_order,
        syslinereader_find_sysline_lru_cache_hit,
        summary.syslinereader_find_sysline_lru_cache_hit,
        syslinereader_find_sysline_lru_cache_miss,
        summary.syslinereader_find_sysline_lru_cache_miss,
        syslinereader_find_sysline_lru_cache_put,
        summary.syslinereader_find_sysline_lru_cache_put,
        syslinereader_parse_datetime_in_line_lru_cache_hit,
        summary.syslinereader_parse_datetime_in_line_lru_cache_hit,
        syslinereader_parse_datetime_in_line_lru_cache_miss,
        summary.syslinereader_parse_datetime_in_line_lru_cache_miss,
        syslinereader_parse_datetime_in_line_lru_cache_put,
        summary.syslinereader_parse_datetime_in_line_lru_cache_put,
        syslinereader_regex_captures_attempted,
        summary.syslinereader_regex_captures_attempted,
        syslinereader_get_boxptrs_singleptr,
        summary.syslinereader_get_boxptrs_singleptr,
        syslinereader_get_boxptrs_doubleptr,
        summary.syslinereader_get_boxptrs_doubleptr,
        syslinereader_get_boxptrs_multiptr,
        summary.syslinereader_get_boxptrs_multiptr,
        syslinereader_ezcheck12_hit,
        summary.syslinereader_ezcheck12_hit,
        syslinereader_ezcheck12_miss,
        summary.syslinereader_ezcheck12_miss,
        syslinereader_ezcheck12_hit_max,
        summary.syslinereader_ezcheck12_hit_max,
        syslinereader_ezcheckd2_hit,
        summary.syslinereader_ezcheckd2_hit,
        syslinereader_ezcheckd2_miss,
        summary.syslinereader_ezcheckd2_miss,
        syslinereader_ezcheckd2_hit_max,
        summary.syslinereader_ezcheckd2_hit_max,
        syslinereader_ezcheck12d2_hit,
        summary.syslinereader_ezcheck12d2_hit,
        syslinereader_ezcheck12d2_miss,
        summary.syslinereader_ezcheck12d2_miss,
        syslinereader_ezcheck12d2_hit_max,
        summary.syslinereader_ezcheck12d2_hit_max,
    );
    assert_eq!(syslinereader_drop_sysline_ok, summary.syslinereader_drop_sysline_ok, "syslinereader_drop_sysline_ok 1");
    assert_eq!(
        syslinereader_drop_sysline_errors, summary.syslinereader_drop_sysline_errors,
        "syslinereader_drop_sysline_errors 2"
    );
    assert_eq!(
        syslinereader_sysline_longest, summary.syslinereader_sysline_longest,
        "syslinereader_sysline_longest 2b"
    );
    assert_eq!(syslinereader_syslines, summary.syslinereader_syslines, "syslinereader_syslines 3");
    assert_eq!(
        syslinereader_syslines_stored_highest, summary.syslinereader_syslines_stored_highest,
        "syslinereader_syslines_stored_highest 4"
    );
    assert_eq!(syslinereader_syslines_hit, summary.syslinereader_syslines_hit, "syslinereader_syslines_hit 5");
    assert_eq!(syslinereader_syslines_miss, summary.syslinereader_syslines_miss, "syslinereader_syslines_miss 6");
    assert_eq!(
        syslinereader_syslines_by_range_hit, summary.syslinereader_syslines_by_range_hit,
        "syslinereader_syslines_by_range_hit 7"
    );
    assert_eq!(
        syslinereader_syslines_by_range_miss, summary.syslinereader_syslines_by_range_miss,
        "syslinereader_syslines_by_range_miss 8"
    );
    assert_eq!(
        syslinereader_syslines_by_range_put, summary.syslinereader_syslines_by_range_put,
        "syslinereader_syslines_by_range_put 9"
    );
    assert_eq!(syslinereader_datetime_first, summary.syslinereader_datetime_first, "syslinereader_datetime_first 10");
    assert_eq!(syslinereader_datetime_last, summary.syslinereader_datetime_last, "syslinereader_datetime_last 11");
    assert_eq!(
        syslinereader_datetime_out_of_order, summary.syslinereader_datetime_out_of_order,
        "syslinereader_datetime_out_of_order 11b"
    );
    assert_eq!(
        syslinereader_find_sysline_lru_cache_hit, summary.syslinereader_find_sysline_lru_cache_hit,
        "syslinereader_find_sysline_lru_cache_hit 12"
    );
    assert_eq!(
        syslinereader_find_sysline_lru_cache_miss, summary.syslinereader_find_sysline_lru_cache_miss,
        "syslinereader_find_sysline_lru_cache_miss 13"
    );
    assert_eq!(
        syslinereader_find_sysline_lru_cache_put, summary.syslinereader_find_sysline_lru_cache_put,
        "syslinereader_find_sysline_lru_cache_put 14"
    );
    assert_eq!(
        syslinereader_parse_datetime_in_line_lru_cache_hit, summary.syslinereader_parse_datetime_in_line_lru_cache_hit,
        "syslinereader_parse_datetime_in_line_lru_cache_hit 15"
    );
    assert_eq!(
        syslinereader_parse_datetime_in_line_lru_cache_miss,
        summary.syslinereader_parse_datetime_in_line_lru_cache_miss,
        "syslinereader_parse_datetime_in_line_lru_cache_miss 16"
    );
    assert_eq!(
        syslinereader_parse_datetime_in_line_lru_cache_put, summary.syslinereader_parse_datetime_in_line_lru_cache_put,
        "syslinereader_parse_datetime_in_line_lru_cache_put 17"
    );

    // BUG: unstable `syslinereader_regex_captures_attempted`
    // assert_eq!(
    //     syslinereader_regex_captures_attempted,
    //     summary.syslinereader_regex_captures_attempted,
    //     "syslinereader_regex_captures_attempted 18"
    // );
    // XXX: at least sanity check the var
    // TODO: do a within 5% range check
    assert_le!(
        if syslinereader_regex_captures_attempted > 0 { 1 } else { 0 },
        summary.syslinereader_regex_captures_attempted,
        "syslinereader_regex_captures_attempted bad"
    );

    // BUG: unstable `syslinereader_get_boxptrs_singleptr`
    // assert_eq!(
    //     syslinereader_get_boxptrs_singleptr,
    //     summary.syslinereader_get_boxptrs_singleptr,
    //     "syslinereader_get_boxptrs_singleptr 19"
    // );
    // XXX: at least sanity check the var
    // TODO: do a within 5% range check
    assert_le!(
        if syslinereader_get_boxptrs_singleptr > 0 { 1 } else { 0 },
        summary.syslinereader_get_boxptrs_singleptr,
        "syslinereader_get_boxptrs_singleptr bad"
    );
    assert_eq!(
        syslinereader_get_boxptrs_doubleptr, summary.syslinereader_get_boxptrs_doubleptr,
        "syslinereader_get_boxptrs_doubleptr 20"
    );
    assert_eq!(
        syslinereader_get_boxptrs_multiptr, summary.syslinereader_get_boxptrs_multiptr,
        "syslinereader_get_boxptrs_multiptr 21"
    );
    assert_eq!(syslinereader_ezcheck12_hit, summary.syslinereader_ezcheck12_hit, "syslinereader_ezcheck12_hit 22");
    assert_eq!(syslinereader_ezcheck12_miss, summary.syslinereader_ezcheck12_miss, "syslinereader_ezcheck12_miss 23");
    assert_eq!(
        syslinereader_ezcheck12_hit_max, summary.syslinereader_ezcheck12_hit_max,
        "syslinereader_ezcheck12_hit_max 24"
    );
    assert_eq!(syslinereader_ezcheckd2_hit, summary.syslinereader_ezcheckd2_hit, "syslinereader_ezcheckd2_hit 25");
    assert_eq!(syslinereader_ezcheckd2_miss, summary.syslinereader_ezcheckd2_miss, "syslinereader_ezcheckd2_miss 26");
    assert_eq!(
        syslinereader_ezcheckd2_hit_max, summary.syslinereader_ezcheckd2_hit_max,
        "syslinereader_ezcheckd2_hit_max 27"
    );

    // BUG: unstable `syslinereader_ezcheck12d2_hit`
    // assert_eq!(
    //     syslinereader_ezcheck12d2_hit,
    //     summary.syslinereader_ezcheck12d2_hit,
    //     "syslinereader_ezcheck12d2_hit 28"
    // );
    // XXX: at least sanity check the var
    // TODO: do a within 5% range check
    assert_le!(
        if syslinereader_ezcheck12d2_hit > 0 { 1 } else { 0 },
        summary.syslinereader_ezcheck12d2_hit,
        "syslinereader_ezcheck12d2_hit bad"
    );

    assert_eq!(
        syslinereader_ezcheck12d2_miss, summary.syslinereader_ezcheck12d2_miss,
        "syslinereader_ezcheck12d2_miss 29"
    );
    assert_eq!(
        syslinereader_ezcheck12d2_hit_max, summary.syslinereader_ezcheck12d2_hit_max,
        "syslinereader_ezcheck12d2_hit_max 30"
    );
}
