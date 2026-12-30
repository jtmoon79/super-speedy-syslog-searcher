// src/tests/fixedstructreader_tests.rs

//! tests for `fixedstructreader.rs`

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::any::Any;
use std::collections::HashSet;

use ::chrono::{
    Duration,
    TimeZone,
};
#[allow(unused_imports)]
use ::si_trace_print::printers::{
    defn,
    defo,
    defx,
    defñ,
};
use ::si_trace_print::stack::stack_offset_set;
use ::test_case::test_case;

use crate::common::{
    Count,
    DurOutOfOrderMax,
    FPath,
    FileOffset,
    FileType,
    FileTypeArchive,
    FileTypeFixedStruct,
    summary_stats_enable,
};
use crate::data::datetime::{
    DateTimeLOpt,
    FixedOffset,
};
use crate::data::fixedstruct::{
    ENTRY_SZ_MAX,
    FixedStructType,
    freebsd,
    linux_x86,
    openbsd_x8664,
    tv_pair_type,
};
#[cfg(target_family = "unix")]
use crate::debug::helpers::create_temp_file_no_permissions;
use crate::debug::helpers::{
    create_temp_file_data,
    ntf_fpath,
};
use crate::readers::blockreader::{
    BlockOffset,
    BlockSz,
    SummaryBlockReader,
};
use crate::readers::fixedstructreader::{
    FixedStructReader,
    ResultFindFixedStruct,
    ResultFixedStructReaderNewError,
    SummaryFixedStructReader,
};
#[cfg(target_family = "unix")]
use crate::readers::helpers::path_to_fpath;
use crate::readers::summary::SummaryReaderData;
use crate::tests::common::{
    FO_0,
    FO_P8,
    FREEBSD_FUTX_2ENTRY_DATA,
    FREEBSD_FUTX_FPATH,
    FREEBSD_FUTX_TV,
    LINUX_X86_LASTLOG_BUFFER1_DTO,
    LINUX_X86_UTMPX_2ENTRY_FILESZ,
    LINUX_X86_UTMPX_BUFFER1_DT,
    LINUX_X86_UTMPX_BUFFER1_DTO,
    LINUX_X86_UTMPX_BUFFER2_DTO,
    LINUX_X86_UTMPX_BUFFER3_DTO,
    NTF_FREEBSD_FUTX_2ENTRY_FPATH,
    NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_00_ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_1ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH,
    NTF_LINUX_X86_UTMPX_55_ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_AA_ENTRY_FPATH,
    NTF_LINUX_X86_UTMPX_FF_ENTRY_FPATH,
    NTF_LOG_EMPTY_FPATH,
    NTF_NL_1_PATH,
    OPENBSD_BADLOGIN_FO,
    OPENBSD_BADLOGIN_FPATH,
    OPENBSD_BADLOGIN_SPARSE_DATA,
    OPENBSD_BADLOGIN_TV,
    PFSENSE_FUTX_FPATH,
    PFSENSE_FUTX_TV,
    path_id_generator,
};

// short alias
const U1SZ: FileOffset = linux_x86::UTMPX_SZ_FO;
const L1SZ: FileOffset = linux_x86::LASTLOG_SZ_FO;
const F1SZ: FileOffset = freebsd::FUTX_SZ_FO;
const B1SZ: FileOffset = openbsd_x8664::BADLOGIN_SZ_FO;
// short alias
const UFS: FileTypeFixedStruct = FileTypeFixedStruct::Utmpx;
const LFS: FileTypeFixedStruct = FileTypeFixedStruct::Lastlog;
const FFS: FileTypeFixedStruct = FileTypeFixedStruct::UtxLastLogin;
const BFS: FileTypeFixedStruct = FileTypeFixedStruct::FailedLogin;

const FT_UTMPX: FileType = FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Utmpx,
};

/// Open an unfiltered UTMPX fixture expected to contain valid entries.
fn new_FixedStructReader(
    path: &FPath,
    blocksz: BlockSz,
    tzo: FixedOffset,
) -> FixedStructReader {
    stack_offset_set(Some(2));
    check_reader_new(path, UFS, blocksz, tzo, None, None, None).unwrap()
}

#[test]
fn test_new_FixedStructReader_1_empty() {
    match FixedStructReader::new(path_id_generator(), NTF_LOG_EMPTY_FPATH.clone(), FT_UTMPX, 1024, FO_P8, None, None) {
        //ResultFixedStructReaderNew::FileOk(_) => {},
        ResultFixedStructReaderNewError::FileErrEmpty => {}
        result => {
            panic!("expected FileOk for empty file NTF_LOG_EMPTY_FPATH, got {:?}", result);
        }
    }
}

#[test]
fn test_new_FixedStructReader_2_bad_noerr() {
    match FixedStructReader::new(path_id_generator(), NTF_NL_1_PATH.clone(), FT_UTMPX, 1024, FO_P8, None, None) {
        ResultFixedStructReaderNewError::FileErrTooSmall(_) => {}
        result => {
            panic!("expected FileErrTooSmall for empty file NTF_NL_1_PATH, got {:?}", result);
        }
    }
}

/// Return `None` only when the constructor reports the exact expected error.
fn check_reader_new(
    path: &FPath,
    fixedstruct_type: FileTypeFixedStruct,
    blocksz: BlockSz,
    tzo: FixedOffset,
    after: DateTimeLOpt,
    before: DateTimeLOpt,
    expected_error: Option<ResultFixedStructReaderNewError>,
) -> Option<FixedStructReader> {
    use ResultFixedStructReaderNewError as New;

    let filetype = FileType::FixedStruct {
        archival_type: FileTypeArchive::Normal,
        fixedstruct_type,
    };
    let result = FixedStructReader::new(path_id_generator(), path.clone(), filetype, blocksz, tzo, after, before);
    match (result, expected_error) {
        (New::FileOk(reader), None) => Some(reader),
        (New::FileErrEmpty, Some(New::FileErrEmpty)) |
        (New::FileErrNoValidFixedStruct, Some(New::FileErrNoValidFixedStruct)) |
        (New::FileErrNoFixedStructWithinDtFilters, Some(New::FileErrNoFixedStructWithinDtFilters)) => None,
        (actual, expected) => panic!(
            "FixedStructReader::new({path:?}, {filetype:?}, {blocksz}, {tzo}, {after:?}, {before:?}) \
             returned {actual:?}, expected error: {expected:?}",
        ),
    }
}

/// A direct read can succeed even for an unscheduled offset. Follow the reader's
/// first and next offsets to check the filtered sequence through EOF.
fn check_scheduled_entries(
    reader: &mut FixedStructReader,
    expected_offsets: &[FileOffset],
    expected_time: tv_pair_type,
) {
    let mut buffer = [0; ENTRY_SZ_MAX];
    let mut offset = reader.fileoffset_first().expect("expected a scheduled entry");
    for &expected in expected_offsets {
        assert_eq!(offset, expected);
        match reader.process_entry_at(offset, &mut buffer) {
            ResultFindFixedStruct::Found((next, entry)) => {
                assert_eq!(entry.fileoffset_begin(), expected);
                assert_eq!(*entry.tv_pair(), expected_time);
                offset = next;
            }
            result => panic!("expected an entry at {offset}, got {result:?}"),
        }
    }
    assert_eq!(offset, reader.filesz());
    assert!(matches!(reader.process_entry_at(offset, &mut buffer), ResultFindFixedStruct::Done));
}

#[test]
fn test_freebsd_futx_non_ascii_username() {
    const TV_SEC: i64 = 1_700_000_000;
    let mut bytes = [0u8; freebsd::FUTX_SZ];
    bytes[0] = 4; // FreeBSD USER_PROCESS
    bytes[1..9].copy_from_slice(&(TV_SEC * 1_000_000).to_be_bytes());
    let user_at = std::mem::offset_of!(freebsd::futx, fu_user);
    let user = "\u{e9}".repeat(15);
    bytes[user_at..user_at + user.len()].copy_from_slice(user.as_bytes());
    let line_at = std::mem::offset_of!(freebsd::futx, fu_line);
    bytes[line_at..line_at + 5].copy_from_slice(b"pts/0");

    let file = create_temp_file_data(&bytes);
    let mut reader = check_reader_new(&ntf_fpath(&file), FFS, 256, FO_0, None, None, None).unwrap();
    check_scheduled_entries(&mut reader, &[0], tv_pair_type(TV_SEC, 0));
}

#[derive(Debug)]
enum BsdSlots {
    Sparse,
    Truncated,
    Tied,
    InvalidBadlogin,
    InvalidFutx,
}

#[test_case(BsdSlots::Sparse, &[3 * B1SZ], None; "retains timestamped slot after count reset")]
#[test_case(BsdSlots::Truncated, &[], NEWERRNOVALID; "rejects a partial slot")]
#[test_case(BsdSlots::Tied, &[B1SZ, 3 * B1SZ], None; "orders equal timestamps by file offset")]
#[test_case(BsdSlots::InvalidBadlogin, &[3 * B1SZ], None; "skips two unrepresentable badlogin timestamps")]
#[test_case(BsdSlots::InvalidFutx, &[F1SZ * 2], None; "skips two unrepresentable futx timestamps")]
fn test_bsd_sparse_slots(
    layout: BsdSlots,
    expected_offsets: &[FileOffset],
    expected_error: Option<ResultFixedStructReaderNewError>,
) {
    defn!("layout {:?}", layout);
    let (bytes, fixedstruct_type, expected_time) = match layout {
        BsdSlots::InvalidFutx => {
            let fixture = FREEBSD_FUTX_2ENTRY_DATA.as_slice();
            let mut bytes = Vec::with_capacity(3 * freebsd::FUTX_SZ);
            bytes.extend_from_slice(&fixture[..freebsd::FUTX_SZ]);
            bytes.extend_from_slice(&fixture[..freebsd::FUTX_SZ]);
            bytes.extend_from_slice(&fixture[freebsd::FUTX_SZ..]);
            let user_at = std::mem::offset_of!(freebsd::futx, fu_user);
            for slot in 0..2 {
                let start = slot * freebsd::FUTX_SZ + user_at;
                bytes[start..start + 8].fill(0xFF);
            }
            let time = tv_pair_type(chrono::DateTime::<chrono::Utc>::MAX_UTC.timestamp(), 999_999);
            (bytes, FFS, time)
        }
        _ => {
            let mut bytes = OPENBSD_BADLOGIN_SPARSE_DATA.clone();
            let mut set_time = |slot: usize, seconds: i64| {
                let start = slot * openbsd_x8664::BADLOGIN_SZ + openbsd_x8664::BADLOGIN_TIMEVALUE_OFFSET;
                bytes[start..start + openbsd_x8664::BADLOGIN_TIMEVALUE_SZ].copy_from_slice(&seconds.to_le_bytes());
            };
            match layout {
                BsdSlots::Tied => set_time(1, OPENBSD_BADLOGIN_TV.0),
                BsdSlots::InvalidBadlogin => {
                    set_time(0, i64::MAX);
                    set_time(1, i64::MAX);
                }
                BsdSlots::Truncated => { bytes.pop(); }
                _ => {}
            }
            (bytes, BFS, OPENBSD_BADLOGIN_TV)
        }
    };
    let file = create_temp_file_data(&bytes);
    assert_eq!(expected_offsets.is_empty(), expected_error.is_some());
    if let Some(mut reader) = check_reader_new(&ntf_fpath(&file), fixedstruct_type, 256, FO_0, None, None, expected_error) {
        check_scheduled_entries(&mut reader, expected_offsets, expected_time);
    }
    defx!();
}

#[cfg(target_family = "unix")]
#[test]
fn test_new_FixedStructReader_no_file_permissions() {
    let ntf = create_temp_file_no_permissions(".utmp");
    let path = ntf.path();
    let fpath = path_to_fpath(path);
    match FixedStructReader::new(path_id_generator(), fpath.clone(), FT_UTMPX, 1024, FO_P8, None, None) {
        ResultFixedStructReaderNewError::FileErrIo(err) => {
            defo!("no permissions to read {:?}", path);
            defo!("error (expected): {}", err);
        }
        result => {
            panic!("expected FileErrIo for no permissions to read {:?}, got {:?}", path, result);
        }
    }
}

#[test]
fn test_FixedStructReader_helpers() {
    const BSZ: BlockSz = 64;
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    let mut fsr = new_FixedStructReader(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, BSZ, FO_P8);

    assert_eq!(fsr.block_index_at_file_offset(0), 0);
    assert_eq!(fsr.block_offset_at_file_offset(0), 0);
    assert_eq!(fsr.blockoffset_last(), LINUX_X86_UTMPX_2ENTRY_FILESZ / BSZ - 1);
    assert_eq!(fsr.blocksz(), BSZ);
    assert_eq!(fsr.count_blocks(), LINUX_X86_UTMPX_2ENTRY_FILESZ / BSZ);
    assert_eq!(fsr.count_entries_processed(), 2);
    assert_eq!(fsr.file_offset_at_block_offset(0), 0);
    assert_eq!(fsr.file_offset_at_block_offset_index(0, 1), 1);
    assert_eq!(fsr.fileoffset_last() + 1, LINUX_X86_UTMPX_2ENTRY_FILESZ as FileOffset);
    assert_eq!(fsr.fileoffset_to_fixedstructoffset(0), 0);
    assert_eq!(fsr.filesz(), LINUX_X86_UTMPX_2ENTRY_FILESZ);
    assert_eq!(fsr.fixedstruct_size(), linux_x86::UTMPX_SZ);
    assert_eq!(fsr.fixedstruct_size_fo(), linux_x86::UTMPX_SZ_FO);
    let fo_last = fsr.fileoffset_last();
    eprintln!("fo_last: {}", fo_last);
    eprintln!("linux_x86::UTMPX_SZ_FO: {}", linux_x86::UTMPX_SZ_FO);
    assert!(!fsr.is_fileoffset_last(0));
    assert!(!fsr.is_fileoffset_last(linux_x86::UTMPX_SZ_FO));
    assert!(!fsr.is_fileoffset_last(linux_x86::UTMPX_SZ_FO * 2));
    assert!(fsr.is_fileoffset_last(linux_x86::UTMPX_SZ_FO * 2 - 1));
    // entry 1
    let fo_next: FileOffset = 0;
    let (fo_next, fs) = match fsr.process_entry_at(fo_next, &mut buffer) {
        ResultFindFixedStruct::Found((fo, fs)) => (fo, fs),
        _ => panic!("process_entry_at({}) failed", fo_next),
    };
    assert!(!fsr.is_fileoffset_last(fo_next));
    assert!(!fsr.is_last(&fs));
    // entry 2
    let (fo_next, fs) = match fsr.process_entry_at(fo_next, &mut buffer) {
        ResultFindFixedStruct::Found((fo, fs)) => (fo, fs),
        _ => panic!("process_entry_at({}) failed", fo_next),
    };
    assert!(!fsr.is_fileoffset_last(fo_next));
    assert!(fsr.is_last(&fs));
    // entry 3
    match fsr.process_entry_at(fo_next, &mut buffer) {
        ResultFindFixedStruct::Done => {}
        _ => panic!("process_entry_at({}) unexpected return", fo_next),
    };

    fsr.type_id();

    _ = fsr.get_fileoffsets();
}

#[derive(Debug, Eq, PartialEq)]
enum ResultFindFixedStruct_Test {
    Found,
    Done,
}

const FOUND: ResultFindFixedStruct_Test = ResultFindFixedStruct_Test::Found;
const DONE: ResultFindFixedStruct_Test = ResultFindFixedStruct_Test::Done;

const NEWNODT: Option<ResultFixedStructReaderNewError> =
    Some(ResultFixedStructReaderNewError::FileErrNoFixedStructWithinDtFilters);
const NEWERRNOVALID: Option<ResultFixedStructReaderNewError> =
    Some(ResultFixedStructReaderNewError::FileErrNoValidFixedStruct);

const BSZ: BlockSz = 400;

/// Test direct reads and the next offset returned by `process_entry_at`.
// FUTX_2ENTRY
#[test_case(
    &NTF_FREEBSD_FUTX_2ENTRY_FPATH,
    FFS,
    BSZ,
    F1SZ,
    FOUND,
    F1SZ * 2,
    None;
    "FREEBSD_FUTX rejects unrepresentable timestamp"
)]
// UTMPX_1ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, 4, 0, FOUND, U1SZ, None; "UTMPX_1ENTRY a")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, 16, 0, FOUND, U1SZ, None; "UTMPX_1ENTRY b")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, 0, FOUND, U1SZ, None; "UTMPX_1ENTRY c")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, U1SZ, DONE, 0, None; "UTMPX_1ENTRY d")]
// UTMPX_2ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 4, 0, FOUND, U1SZ, None; "UTMPX_2ENTRY a")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 16, 0, FOUND, U1SZ, None; "UTMPX_2ENTRY b")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, 0, FOUND, U1SZ, None; "UTMPX_2ENTRY c")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, 0, FOUND, U1SZ, None; "UTMPX_2ENTRY d")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 4, U1SZ, FOUND, U1SZ * 2, None; "UTMPX_2ENTRY e")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 16, U1SZ, FOUND, U1SZ * 2, None; "UTMPX_2ENTRY f")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 1024, U1SZ, FOUND, U1SZ * 2, None; "UTMPX_2ENTRY g")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, U1SZ * 2, DONE, 0, None; "UTMPX_2ENTRY h")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, U1SZ * 2, DONE, 0, None; "UTMPX_2ENTRY i")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, U1SZ * 50, DONE, 0, None; "UTMPX_2ENTRY j")]
// UTMPX_3ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, 0, FOUND, U1SZ, None; "UTMPX_3ENTRY a")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, U1SZ, FOUND, U1SZ * 2, None; "UTMPX_3ENTRY b")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, U1SZ * 2, FOUND, U1SZ * 3, None; "UTMPX_3ENTRY c")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, U1SZ * 3, DONE, 0, None; "UTMPX_3ENTRY d")]
// LINUX_X86_UTMPX_3ENTRY_OOO
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, BSZ, 0, FOUND, U1SZ * 3, None; "LINUX_X86_UTMPX_3ENTRY_OOO a")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, BSZ, U1SZ, FOUND, 0, None; "LINUX_X86_UTMPX_3ENTRY_OOO b")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, BSZ, U1SZ * 2, FOUND, U1SZ, None; "LINUX_X86_UTMPX_3ENTRY_OOO c")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, BSZ, U1SZ * 4, DONE, 0, None; "LINUX_X86_UTMPX_3ENTRY_OOO d")]
// UTMPX_00
#[test_case(&NTF_LINUX_X86_UTMPX_00_ENTRY_FPATH, UFS, 4, 0, DONE, 0, NEWERRNOVALID; "UTMPX_00 a")]
#[test_case(&NTF_LINUX_X86_UTMPX_00_ENTRY_FPATH, UFS, BSZ, 0, DONE, 0, NEWERRNOVALID; "UTMPX_00 b")]
// UTMPX_55
#[test_case(&NTF_LINUX_X86_UTMPX_55_ENTRY_FPATH, UFS, 4, 0, FOUND, U1SZ, None; "UTMPX_55 a")]
#[test_case(&NTF_LINUX_X86_UTMPX_55_ENTRY_FPATH, UFS, BSZ, 0, FOUND, U1SZ, None; "UTMPX_55 b")]
// UTMPX_AA
#[test_case(&NTF_LINUX_X86_UTMPX_AA_ENTRY_FPATH, UFS, 4, 0, DONE, 0, NEWERRNOVALID; "UTMPX_AA a")]
#[test_case(&NTF_LINUX_X86_UTMPX_AA_ENTRY_FPATH, UFS, BSZ, 0, DONE, 0, NEWERRNOVALID; "UTMPX_AA b")]
// UTMPX_FF
#[test_case(&NTF_LINUX_X86_UTMPX_FF_ENTRY_FPATH, UFS, 4, 0, DONE, 0, NEWERRNOVALID; "UTMPX_FF a")]
#[test_case(&NTF_LINUX_X86_UTMPX_FF_ENTRY_FPATH, UFS, BSZ, 0, DONE, 0, NEWERRNOVALID; "UTMPX_FF b")]
// LASTLOG1
#[test_case(&NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH, LFS, 4, 0, FOUND, L1SZ, None; "LASTLOG1 a")]
#[test_case(&NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH, LFS, BSZ, 0, FOUND, L1SZ, None; "LASTLOG1 b")]
fn test_FixedStructReader_process_entry_at(
    path: &FPath,
    filetypefixedstruct: FileTypeFixedStruct,
    blocksz: BlockSz,
    fo: FileOffset,
    expect_result: ResultFindFixedStruct_Test,
    expect_fo_index: FileOffset,
    expect_new: Option<ResultFixedStructReaderNewError>,
) {
    defn!("path {:?}, fo {}", path, fo);
    match check_reader_new(path, filetypefixedstruct, blocksz, FO_0, None, None, expect_new) {
        Some(mut reader) => check_next_offset(&mut reader, fo, expect_result, expect_fo_index),
        None => {
            assert_eq!(expect_result, DONE);
            assert_eq!(expect_fo_index, 0);
        }
    }
    defx!();
}

fn check_next_offset(
    reader: &mut FixedStructReader,
    fo: FileOffset,
    expected: ResultFindFixedStruct_Test,
    expected_next: FileOffset,
) {
    let mut buffer = [0; ENTRY_SZ_MAX];
    match (reader.process_entry_at(fo, &mut buffer), expected) {
        (ResultFindFixedStruct::Found((next, _)), FOUND) => assert_eq!(next, expected_next),
        (ResultFindFixedStruct::Done, DONE) => assert_eq!(expected_next, 0),
        (actual, expected) => panic!("process_entry_at({fo}) returned {actual:?}, expected {expected:?}"),
    }
}

/// test `FixedStructReader::process_entry_at` and `FixedStructReader::summary`
/// and `FixedStructReader::summary_complete`
#[test]
fn test_FixedStructReader_process_entry_at_2_summary() {
    summary_stats_enable();

    defn!();
    let mut fixedstructreader = new_FixedStructReader(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, BSZ, FO_P8);
    fixedstructreader
        .blockreader
        .disable_drop_data();

    let mut fo: FileOffset = 0;
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    loop {
        let result: ResultFindFixedStruct = fixedstructreader.process_entry_at(fo, &mut buffer);
        match result {
            ResultFindFixedStruct::Found((fo_, _utmpx)) => {
                fo = fo_;
            }
            ResultFindFixedStruct::Done => {
                break;
            }
            ResultFindFixedStruct::Err(err) => {
                panic!("Error {:?}", err);
            }
        }
    }
    // do one extra redundant search to make it little more interesting
    defo!("redundant search");
    match fixedstructreader.process_entry_at(0, &mut buffer) {
        ResultFindFixedStruct::Found(_) => {}
        _ => panic!(),
    }

    let summaryfixedstructreader = fixedstructreader.summary();
    assert_eq!(summaryfixedstructreader.fixedstructreader_utmp_entries, 3);
    assert_eq!(summaryfixedstructreader.fixedstructreader_utmp_entries_max, 2);
    assert_eq!(summaryfixedstructreader.fixedstructreader_utmp_entries_hit, 2);
    assert_eq!(summaryfixedstructreader.fixedstructreader_utmp_entries_miss, 1);
    assert_eq!(
        &summaryfixedstructreader
            .fixedstructreader_datetime_first
            .unwrap(),
        &*LINUX_X86_UTMPX_BUFFER1_DT,
    );
    assert_eq!(
        &summaryfixedstructreader
            .fixedstructreader_datetime_last
            .unwrap(),
        &*LINUX_X86_UTMPX_BUFFER2_DTO,
    );

    let summary = fixedstructreader.summary_complete();
    match summary.readerdata {
        SummaryReaderData::FixedStruct((_summaryblockreader, summaryfixedstructreader_)) => {
            assert_eq!(summaryfixedstructreader_, summaryfixedstructreader)
        }
        _ => panic!(),
    }
    defx!();
}

fn utmpx_dt(seconds: i64) -> DateTimeLOpt {
    Some(*LINUX_X86_UTMPX_BUFFER1_DT + Duration::try_seconds(seconds).unwrap())
}

/// Probe a supplied offset with a lower bound and check the next offset.
// UTMPX_1ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, 0, utmpx_dt(0), Some(FOUND), U1SZ, None; "a UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, 0, utmpx_dt(1), None, 0, NEWNODT; "b UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, U1SZ, utmpx_dt(1), None, 0, NEWNODT; "c UTMPX_1ENTRY")]
// UTMPX_2ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 0, utmpx_dt(0), Some(FOUND), U1SZ, None; "a UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, 0, utmpx_dt(1), Some(FOUND), U1SZ * 2, None; "b UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, U1SZ, utmpx_dt(1), Some(FOUND), U1SZ * 2, None; "c UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, U1SZ, utmpx_dt(4), None, 0, NEWNODT; "d UTMPX_2ENTRY")]
// UTMPX_3ENTRY
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(0), Some(FOUND), U1SZ * 3, None; "a UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ, utmpx_dt(1), Some(FOUND), U1SZ * 2, None; "b UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ, utmpx_dt(1), Some(FOUND), U1SZ * 2, None; "c UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(0), Some(FOUND), U1SZ * 3, None; "d UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(1), Some(FOUND), U1SZ * 3, None; "e UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(2), Some(FOUND), U1SZ * 3, None; "f UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(4), Some(FOUND), U1SZ * 3, None; "g UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 2, utmpx_dt(5), None, 0, NEWNODT; "h UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, U1SZ * 3, utmpx_dt(1), Some(DONE), 0, None; "i UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, 0, utmpx_dt(5000), None, 0, NEWNODT; "j UTMPX_3ENTRY")]
// LINUX_X86_UTMPX_3ENTRY_OOO
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(0), Some(FOUND), U1SZ * 3, None; "a LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, U1SZ, utmpx_dt(0), Some(FOUND), 0, None; "b LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, U1SZ * 2, utmpx_dt(0), Some(FOUND), U1SZ, None; "c LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(1), Some(FOUND), U1SZ * 3, None; "d LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(2), Some(FOUND), U1SZ * 3, None; "e LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(3), Some(FOUND), U1SZ * 3, None; "f LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(4), Some(FOUND), U1SZ * 3, None; "g LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(5), None, 0, NEWNODT; "h LINUX_X86_UTMPX_3ENTRY_OOO")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, 0, utmpx_dt(-99), Some(FOUND), U1SZ * 3, None; "i LINUX_X86_UTMPX_3ENTRY_OOO")]
// UTMPX_00
#[test_case(&NTF_LINUX_X86_UTMPX_00_ENTRY_FPATH, UFS, 0, utmpx_dt(0), None, 0, NEWERRNOVALID; "a UTMPX_00")]
// UTMPX_FF
#[test_case(&NTF_LINUX_X86_UTMPX_FF_ENTRY_FPATH, UFS, 0, utmpx_dt(0), None, 0, NEWERRNOVALID; "a UTMPX_FF")]
fn test_FixedStructReader_read_find_entry_at_datetime_filter(
    path: &FPath,
    filetypefixedstruct: FileTypeFixedStruct,
    fo: FileOffset,
    after: DateTimeLOpt,
    expect_opt: Option<ResultFindFixedStruct_Test>,
    expect_next: FileOffset,
    expected_error: Option<ResultFixedStructReaderNewError>,
) {
    defn!("path {:?}, fo {}, after {:?}", path, fo, after);
    assert_eq!(expect_opt.is_none(), expected_error.is_some(), "bad test inputs");
    if let Some(mut reader) = check_reader_new(path, filetypefixedstruct, 256, FO_P8, after, None, expected_error) {
        check_next_offset(&mut reader, fo, expect_opt.unwrap(), expect_next);
    }
    defx!();
}

// short alias
const TYU: FixedStructType = FixedStructType::Fs_Linux_x86_Utmpx;

// short alias
const FTU: FileTypeFixedStruct = FileTypeFixedStruct::Utmpx;

/// helper to `test_FixedStructReader_summary`
const fn SummaryBlockReader_new(
    dropped_blocks_ok: Count,
    dropped_blocks_err: Count,
) -> SummaryBlockReader {
    SummaryBlockReader {
        blockreader_bytes: 0,
        blockreader_bytes_total: 0,
        blockreader_blocks: 0,
        blockreader_blocks_total: 0,
        blockreader_blocksz: 0,
        blockreader_filesz: 0,
        blockreader_filesz_actual: 0,
        blockreader_read_block_lru_cache_hit: 0,
        blockreader_read_block_lru_cache_miss: 0,
        blockreader_read_block_lru_cache_put: 0,
        blockreader_read_blocks_hit: 0,
        blockreader_read_blocks_miss: 0,
        blockreader_read_blocks_put: 0,
        blockreader_read_blocks_reread_error: 0,
        blockreader_blocks_highest: 0,
        blockreader_blocks_dropped_ok: dropped_blocks_ok,
        blockreader_blocks_dropped_err: dropped_blocks_err,
    }
}

// UTMPX_2ENTRY
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), 4,
    SummaryBlockReader_new(192, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY 2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), U1SZ - 2,
    SummaryBlockReader_new(3, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY Um1"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), U1SZ,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY U*1"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), U1SZ + 2,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY Up2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), U1SZ * 2,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY U*2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_2ENTRY_FPATH.clone(), U1SZ * 3,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 2,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER2_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 2,
    };
    "2ENTRY U*3"
)]
// UTMPX_3ENTRY
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), 4,
    SummaryBlockReader_new(288, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY 2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), U1SZ - 2,
    SummaryBlockReader_new(4, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY Um2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), U1SZ,
    SummaryBlockReader_new(3, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY U*1"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), U1SZ + 2,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY Up2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), U1SZ * 2,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY U*2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_FPATH.clone(), U1SZ * 3,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 134,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY U*3"
)]
// LINUX_X86_UTMPX_3ENTRY_OOO
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), 4,
    SummaryBlockReader_new(288, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO 2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), U1SZ - 2,
    SummaryBlockReader_new(4, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO Um2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), U1SZ,
    SummaryBlockReader_new(3, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 3,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO U*1"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), U1SZ + 2,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO Up2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), U1SZ * 2,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO U*2"
)]
#[test_case(
    NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH.clone(), U1SZ * 3,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(TYU),
        fixedstructreader_filetypefixedstruct_opt: Some(FTU),
        fixedstructreader_fixedstruct_size: U1SZ as usize,
        fixedstructreader_high_score: 132,
        fixedstructreader_utmp_entries: 3,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 2,
        fixedstructreader_out_of_order_max: Some(DurOutOfOrderMax::new(2, 123_636_000)),
        fixedstructreader_utmp_entries_max: 2,
        fixedstructreader_utmp_entries_hit: 2,
        fixedstructreader_utmp_entries_miss: 1,
        fixedstructreader_drop_entry_ok: 2,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_UTMPX_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_UTMPX_BUFFER3_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 3,
    };
    "3ENTRY_OOO U*3"
)]
// LINUX_X86_LASTLOG_1ENTRY
#[test_case(
    NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH.clone(), 4,
    SummaryBlockReader_new(73, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(FixedStructType::Fs_Linux_x86_Lastlog),
        fixedstructreader_filetypefixedstruct_opt: Some(FileTypeFixedStruct::Lastlog),
        fixedstructreader_fixedstruct_size: L1SZ as usize,
        fixedstructreader_high_score: 60,
        fixedstructreader_utmp_entries: 1,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 1,
        fixedstructreader_utmp_entries_hit: 1,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 1,
    };
    "LINUX_X86_LASTLOG_1ENTRY 2"
)]
#[test_case(
    NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH.clone(), L1SZ - 2,
    SummaryBlockReader_new(2, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(FixedStructType::Fs_Linux_x86_Lastlog),
        fixedstructreader_filetypefixedstruct_opt: Some(FileTypeFixedStruct::Lastlog),
        fixedstructreader_fixedstruct_size: L1SZ as usize,
        fixedstructreader_high_score: 60,
        fixedstructreader_utmp_entries: 1,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 1,
        fixedstructreader_utmp_entries_hit: 1,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 1,
    };
    "LINUX_X86_LASTLOG_1ENTRY L1SZm2"
)]
#[test_case(
    NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH.clone(), L1SZ,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(FixedStructType::Fs_Linux_x86_Lastlog),
        fixedstructreader_filetypefixedstruct_opt: Some(FileTypeFixedStruct::Lastlog),
        fixedstructreader_fixedstruct_size: L1SZ as usize,
        fixedstructreader_high_score: 60,
        fixedstructreader_utmp_entries: 1,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 1,
        fixedstructreader_utmp_entries_hit: 1,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 1,
    };
    "LINUX_X86_LASTLOG_1ENTRY L1SZ"
)]
#[test_case(
    NTF_LINUX_X86_LASTLOG_1ENTRY_FPATH.clone(), L1SZ + 2,
    SummaryBlockReader_new(1, 0),
    SummaryFixedStructReader {
        fixedstructreader_fixedstructtype_opt: Some(FixedStructType::Fs_Linux_x86_Lastlog),
        fixedstructreader_filetypefixedstruct_opt: Some(FileTypeFixedStruct::Lastlog),
        fixedstructreader_fixedstruct_size: L1SZ as usize,
        fixedstructreader_high_score: 60,
        fixedstructreader_utmp_entries: 1,
        fixedstructreader_first_entry_fileoffset: 0,
        fixedstructreader_entries_out_of_order: 0,
        fixedstructreader_out_of_order_max: None,
        fixedstructreader_utmp_entries_max: 1,
        fixedstructreader_utmp_entries_hit: 1,
        fixedstructreader_utmp_entries_miss: 0,
        fixedstructreader_drop_entry_ok: 1,
        fixedstructreader_drop_entry_errors: 0,
        fixedstructreader_datetime_first: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_datetime_last: Some(*LINUX_X86_LASTLOG_BUFFER1_DTO),
        fixedstructreader_map_tvpair_fo_max_len: 1,
    };
    "LINUX_X86_LASTLOG_1ENTRY L1SZp2"
)]
fn test_FixedStructReader_summary(
    path: FPath,
    blocksz: BlockSz,
    expect_summaryblockreader: SummaryBlockReader,
    expect_fixedstructreadersummary: SummaryFixedStructReader,
) {
    summary_stats_enable();

    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    let mut fixedstructreader = new_FixedStructReader(&path, blocksz, FO_P8);

    let mut fo: FileOffset = match fixedstructreader.fileoffset_first() {
        Some(fo) => fo,
        None => {
            panic!("fileoffset_first failed");
        }
    };
    let mut _fo_last: FileOffset;

    // find all the entries
    loop {
        let result: ResultFindFixedStruct = fixedstructreader.process_entry_at(fo, &mut buffer);
        match result {
            ResultFindFixedStruct::Found((fo_, _utmpx)) => {
                _fo_last = fo;
                fo = fo_;
            }
            ResultFindFixedStruct::Done => {
                break;
            }
            ResultFindFixedStruct::Err(err) => {
                panic!("Error {:?}", err);
            }
        }
    }

    // get the summaries
    let summary = fixedstructreader.summary_complete();
    let (summaryfixedstructreader, summaryblockreader) = match summary.readerdata {
        SummaryReaderData::FixedStruct((summaryblockreader, summaryfixedstructreader)) => {
            (summaryfixedstructreader, summaryblockreader)
        }
        _ => panic!(),
    };
    eprintln!("\nsummaryblockreader:\n{:?}\n", summaryblockreader);
    eprintln!("\nsummaryfixedstructreader:\n{:?}\n", summaryfixedstructreader);

    // compare summaryblockreader
    assert_eq!(
        summaryblockreader.blockreader_blocks_dropped_ok, expect_summaryblockreader.blockreader_blocks_dropped_ok,
        "blockreader_blocks_dropped_ok differs\nexpected {:?}\nactual   {:?}",
        expect_summaryblockreader.blockreader_blocks_dropped_ok, summaryblockreader.blockreader_blocks_dropped_ok,
    );
    assert_eq!(
        summaryblockreader.blockreader_blocks_dropped_err, expect_summaryblockreader.blockreader_blocks_dropped_err,
        "blockreader_blocks_dropped_err differs\nexpected {:?}\nactual   {:?}",
        expect_summaryblockreader.blockreader_blocks_dropped_err, summaryblockreader.blockreader_blocks_dropped_err,
    );
    // compare summaryfixedstructreader
    let _ft = summaryfixedstructreader.fixedstructreader_fixedstructtype_opt;
    assert!(
        matches!(expect_fixedstructreadersummary.fixedstructreader_fixedstructtype_opt, _ft,),
        "fixedstructreader_fixedstructtype_opt differs\nexpected {:?}\nactual   {:?}",
        expect_fixedstructreadersummary.fixedstructreader_fixedstructtype_opt,
        summaryfixedstructreader.fixedstructreader_fixedstructtype_opt,
    );
    let _ft = summaryfixedstructreader.fixedstructreader_filetypefixedstruct_opt;
    assert!(
        matches!(expect_fixedstructreadersummary.fixedstructreader_filetypefixedstruct_opt, _ft,),
        "fixedstructreader_filetypefixedstruct_opt differs\nexpected {:?}\nactual   {:?}",
        expect_fixedstructreadersummary.fixedstructreader_filetypefixedstruct_opt,
        summaryfixedstructreader.fixedstructreader_filetypefixedstruct_opt,
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_fixedstruct_size,
        expect_fixedstructreadersummary.fixedstructreader_fixedstruct_size,
        "fixedstructreader_fixedstruct_size differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_high_score,
        expect_fixedstructreadersummary.fixedstructreader_high_score,
        "fixedstructreader_high_score differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_utmp_entries,
        expect_fixedstructreadersummary.fixedstructreader_utmp_entries,
        "fixedstructreader_utmp_entries differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_first_entry_fileoffset,
        expect_fixedstructreadersummary.fixedstructreader_first_entry_fileoffset,
        "fixedstructreader_first_entry_fileoffset differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_entries_out_of_order,
        expect_fixedstructreadersummary.fixedstructreader_entries_out_of_order,
        "fixedstructreader_entries_out_of_order differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_out_of_order_max,
        expect_fixedstructreadersummary.fixedstructreader_out_of_order_max,
        "fixedstructreader_out_of_order_max differs",
    );
    assert_eq!(
        fixedstructreader.out_of_order_max,
        expect_fixedstructreadersummary.fixedstructreader_out_of_order_max,
        "reader.out_of_order_max differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_utmp_entries_max,
        expect_fixedstructreadersummary.fixedstructreader_utmp_entries_max,
        "fixedstructreader_utmp_entries_max differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_utmp_entries_hit,
        expect_fixedstructreadersummary.fixedstructreader_utmp_entries_hit,
        "fixedstructreader_utmp_entries_hit differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_utmp_entries_miss,
        expect_fixedstructreadersummary.fixedstructreader_utmp_entries_miss,
        "fixedstructreader_utmp_entries_miss differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_drop_entry_ok,
        expect_fixedstructreadersummary.fixedstructreader_drop_entry_ok,
        "fixedstructreader_drop_entry_ok differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_drop_entry_errors,
        expect_fixedstructreadersummary.fixedstructreader_drop_entry_errors,
        "fixedstructreader_drop_entry_errors differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_datetime_first,
        expect_fixedstructreadersummary.fixedstructreader_datetime_first,
        "fixedstructreader_datetime_first differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_datetime_last,
        expect_fixedstructreadersummary.fixedstructreader_datetime_last,
        "fixedstructreader_datetime_last differs",
    );
    assert_eq!(
        summaryfixedstructreader.fixedstructreader_map_tvpair_fo_max_len,
        expect_fixedstructreadersummary.fixedstructreader_map_tvpair_fo_max_len,
        "fixedstructreader_map_tvpair_fo_max_len differs",
    );

    // test for no duplicate dropped blocks
    // duplicated dropped blocks means the dropping algorithm is too aggressive
    // and causing blocks to be retrieved more than once
    let mut set: HashSet<BlockOffset> = HashSet::new();
    for bo in fixedstructreader
        .dropped_blocks
        .iter()
    {
        defo!("dropped block at BlockOffset {:?}", bo);
        set.insert(*bo);
    }
    assert_eq!(
        set.len(),
        fixedstructreader
            .dropped_blocks
            .len(),
        "duplicate entries in fixedstructreader.dropped_blocks; a block was dropped, then retrieved, then dropped again"
    );
}

fn fixture_dt(tv: tv_pair_type, extra_micros: i64) -> DateTimeLOpt {
    let nanos = u32::try_from(tv.1).unwrap().checked_mul(1_000).unwrap();
    Some(FO_0.timestamp_opt(tv.0, nanos).unwrap() + Duration::microseconds(extra_micros))
}

#[derive(Debug)]
enum RangeRead {
    EntryAt(FileOffset),
    DoneAt(FileOffset),
    Scheduled(FileOffset, tv_pair_type),
    NoMatch,
}

use RangeRead::{
    DoneAt,
    EntryAt,
    NoMatch,
    Scheduled,
};

/// Check the returned record's own offset for direct probes, or follow the
/// scheduled record through EOF for exact timestamp matches.
#[test_case(
    &PFSENSE_FUTX_FPATH, FFS, 256, fixture_dt(PFSENSE_FUTX_TV, 0), fixture_dt(PFSENSE_FUTX_TV, 0),
    Scheduled(0, PFSENSE_FUTX_TV); "pfsense exact timestamp"
)]
#[test_case(
    &PFSENSE_FUTX_FPATH, FFS, 256, fixture_dt(PFSENSE_FUTX_TV, 1), None, NoMatch; "pfsense one microsecond later"
)]
#[test_case(
    &FREEBSD_FUTX_FPATH, FFS, 256, fixture_dt(FREEBSD_FUTX_TV, 0), fixture_dt(FREEBSD_FUTX_TV, 0),
    Scheduled(0, FREEBSD_FUTX_TV); "freebsd exact timestamp"
)]
#[test_case(
    &FREEBSD_FUTX_FPATH, FFS, 256, fixture_dt(FREEBSD_FUTX_TV, 1), None, NoMatch; "freebsd one microsecond later"
)]
#[test_case(
    &OPENBSD_BADLOGIN_FPATH, BFS, 256, fixture_dt(OPENBSD_BADLOGIN_TV, 0), fixture_dt(OPENBSD_BADLOGIN_TV, 0),
    Scheduled(OPENBSD_BADLOGIN_FO, OPENBSD_BADLOGIN_TV); "openbsd exact timestamp"
)]
#[test_case(
    &OPENBSD_BADLOGIN_FPATH, BFS, 256, fixture_dt(OPENBSD_BADLOGIN_TV, 1), None, NoMatch; "openbsd one microsecond later"
)]
// NTF_LINUX_X86_UTMPX_1ENTRY_FPATH
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, utmpx_dt(-5), utmpx_dt(-4), NoMatch; "a UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(2), EntryAt(0); "b UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(2), DoneAt(U1SZ); "c UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, utmpx_dt(8), utmpx_dt(9), NoMatch; "d UTMPX_1ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_1ENTRY_FPATH, UFS, BSZ, utmpx_dt(8), utmpx_dt(9), NoMatch; "e UTMPX_1ENTRY")]
// NTF_LINUX_X86_UTMPX_2ENTRY_FPATH
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(-5), utmpx_dt(-7), NoMatch; "a UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(1), utmpx_dt(2), NoMatch; "b UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(-1), utmpx_dt(3), EntryAt(0); "c UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(1), utmpx_dt(3), EntryAt(0); "d UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(1), utmpx_dt(2), NoMatch; "e UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(2), EntryAt(0); "f UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(-1), utmpx_dt(1), EntryAt(0); "g UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(3), EntryAt(0); "h UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(3), EntryAt(U1SZ); "i UTMPX_2ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_2ENTRY_FPATH, UFS, BSZ, utmpx_dt(8), utmpx_dt(9), NoMatch; "j UTMPX_2ENTRY")]
// NTF_LINUX_X86_UTMPX_3ENTRY_FPATH
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(-5), utmpx_dt(-4), NoMatch; "a UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(3), EntryAt(0); "b UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(1), utmpx_dt(3), EntryAt(0); "c UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(2), utmpx_dt(3), EntryAt(0); "d UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(3), utmpx_dt(3), NoMatch; "e UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(4), utmpx_dt(6), EntryAt(0); "f UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(5), utmpx_dt(6), NoMatch; "g UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(3), EntryAt(U1SZ); "h UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(0), utmpx_dt(3), EntryAt(U1SZ); "i UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(2), utmpx_dt(4), EntryAt(U1SZ); "j UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(2), utmpx_dt(3), EntryAt(U1SZ); "k UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(2), utmpx_dt(2), NoMatch; "l UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(4), utmpx_dt(5), EntryAt(U1SZ); "m UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(2), utmpx_dt(3), EntryAt(U1SZ * 2); "n UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(3), utmpx_dt(4), NoMatch; "o UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(4), utmpx_dt(5), EntryAt(U1SZ * 2); "p UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(5), utmpx_dt(5), NoMatch; "q UTMPX_3ENTRY")]
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_FPATH, UFS, BSZ, utmpx_dt(4), utmpx_dt(5), DoneAt(U1SZ * 3); "r UTMPX_3ENTRY")]
// NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH
#[test_case(&NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH, UFS, BSZ, utmpx_dt(4), utmpx_dt(5), DoneAt(U1SZ * 3); "a LINUX_X86_UTMPX_3ENTRY_OOO")]
fn test_FixedStructReader_process_entry_at_between_datetime_filters(
    path: &FPath,
    filetypefixedstruct: FileTypeFixedStruct,
    blocksz: BlockSz,
    after: DateTimeLOpt,
    before: DateTimeLOpt,
    expected: RangeRead,
) {
    summary_stats_enable();
    defn!("path {:?}, after {:?}, before {:?}, expected {:?}", path, after, before, expected);

    let expected_error = if matches!(expected, NoMatch) { NEWNODT } else { None };
    let mut reader = match check_reader_new(path, filetypefixedstruct, blocksz, FO_0, after, before, expected_error) {
        Some(reader) => reader,
        None => {
            defx!("no entries within datetime filters");
            return;
        }
    };

    if path == &*NTF_LINUX_X86_UTMPX_3ENTRY_OOO_FPATH {
        assert_eq!(reader.entries_out_of_order, 0);
        assert_eq!(
            reader.summary().fixedstructreader_out_of_order_max,
            None,
            "out-of-order stats ignore entries excluded by datetime filters",
        );
    }
    match expected {
        EntryAt(fo) => match reader.process_entry_at(fo, &mut [0; ENTRY_SZ_MAX]) {
            ResultFindFixedStruct::Found((_, entry)) => assert_eq!(entry.fileoffset_begin(), fo),
            result => panic!("expected an entry at {fo}, got {result:?}"),
        },
        DoneAt(fo) => check_next_offset(&mut reader, fo, DONE, 0),
        Scheduled(fo, time) => check_scheduled_entries(&mut reader, &[fo], time),
        NoMatch => unreachable!("expected constructor rejection"),
    }
    defx!();
}
