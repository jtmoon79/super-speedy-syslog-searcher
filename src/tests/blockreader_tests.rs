// src/tests/blockreader_tests.rs

//! tests for `BlockReader`

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::io::{
    Cursor,
    Seek,
    SeekFrom,
    Write,
};
use std::time::{
    Duration,
    SystemTime,
};

use ::chrono::{
    Datelike,
    Local,
    TimeZone,
};
use std::sync::LazyLock;
use ::si_trace_print::stack::stack_offset_set;
use ::si_trace_print::{
    defn,
    defo,
    defx,
    defñ,
};
use ::test_case::test_case;
use ::zip::{
    CompressionMethod,
    ExtraField,
    ZipArchive,
    ZipWriter,
    write::SimpleFileOptions,
};

use crate::common::{
    Bytes,
    Count,
    FPath,
    FileOffset,
    FileSz,
    FileType,
    FileTypeArchive,
    FileTypeTextEncoding,
    ResultFind,
    SUBPATH_SEP,
    parse_string_to_number,
    summary_stats_enable,
};
use crate::data::datetime::systemtime_year;
#[cfg(target_family = "unix")]
use crate::debug::helpers::create_temp_file_no_permissions;
use crate::debug::helpers::{
    NamedTempFile,
    create_temp_file,
    create_temp_file_bytes_with_suffix,
    ntf_fpath,
};
use crate::debug::printers::byte_to_char_noraw;
use crate::readers::blockreader::{
    BLOCKSZ_DEF,
    BLOCKSZ_MIN,
    BlockOffset,
    BlockReader,
    BlockSz,
    ReadData,
    ReadDataParts,
    ResultFindReadBlock,
    ResultReadData,
    ResultReadDataToBuffer,
    SummaryBlockReader,
    blocksz_def,
};
#[cfg(target_family = "unix")]
use crate::readers::helpers::path_to_fpath;
use crate::subprojects::lzma_rs;
#[allow(unused_imports)]
use crate::tests::common::{
    BYTES_A,
    BYTES_AB,
    BYTES_ABC,
    BYTES_ABCD,
    BYTES_ABCDEFGH,
    BYTES_C,
    BYTES_CD,
    BYTES_EFGH,
    FILETYPE_UTF8,
    FILETYPE_UTF8_BZ2,
    FILETYPE_UTF8_GZ,
    FILETYPE_UTF8_LZ4,
    FILETYPE_UTF8_TAR,
    FILETYPE_UTF8_XZ,
    LOCAL_NOW,
    NTF_1BYTE_FPATH,
    NTF_3BYTE_FPATH,
    NTF_5BYTE_FPATH,
    NTF_8BYTE_FPATH,
    NTF_9BYTE_FPATH,
    NTF_BZ2_1BYTE_FPATH,
    NTF_BZ2_1BYTE_SYSTEMTIME,
    NTF_BZ2_8BYTE_FPATH,
    NTF_BZ2_8BYTE_SYSTEMTIME,
    NTF_BZ2_EMPTY_FPATH,
    NTF_BZ2_EMPTY_SYSTEMTIME,
    NTF_GZ_1BYTE_FPATH,
    NTF_GZ_1BYTE_SYSTEMTIME,
    NTF_GZ_8BYTE_FPATH,
    NTF_GZ_8BYTE_SYSTEMTIME,
    NTF_GZ_EMPTY_FPATH,
    NTF_GZ_EMPTY_SYSTEMTIME,
    NTF_LOG_EMPTY_FPATH,
    NTF_LZ4_8BYTE_FPATH,
    NTF_LZ4_EMPTY_FPATH,
    NTF_SYSLINE_2_PATH,
    NTF_SYSLINE_2_SZ,
    NTF_TAR_0BYTE_FILEA_FPATH,
    NTF_TAR_1BYTE_FILEA_FPATH,
    NTF_TAR_1BYTE_FILEA_SYSTEMTIME,
    NTF_TAR_1BYTE_FPATH,
    NTF_TAR_3BYTE_OLDGNU_FILEA_FPATH,
    NTF_TAR_3BYTE_PAX_FILEA_FPATH,
    NTF_TAR_3BYTE_USTAR_FILEA_FPATH,
    NTF_TAR_8BYTE_FILEA_FPATH,
    NTF_TAR_8BYTE_FILEA_SYSTEMTIME,
    NTF_UNKNOWN_EMPTY_FPATH,
    NTF_XZ_1BYTE_FPATH,
    NTF_XZ_8BYTE_FPATH,
    NTF_XZ_EMPTY_FPATH,
    UTC_NOW,
    XZ_8BYTE_DATA,
    path_id_generator,
};

#[test_case(
    "0b10101010101",
    Some(0b10101010101)
)]
#[test_case("0o44", Some(0o44))]
#[test_case("0d77", Some(77))]
#[test_case("00500", Some(500))]
#[test_case("503", Some(503))]
#[test_case("0x4", Some(0x4))]
#[test_case("0xFFFFFF", Some(0xFFFFFF))]
#[test_case("BAD_BLOCKSZ_VALUE", None)]
#[test_case("", None)]
fn test_parse_string_to_number(
    blocksz_str: &str,
    expect_: Option<BlockSz>,
) {
    match parse_string_to_number::<BlockSz>(&String::from(blocksz_str)) {
        Ok(val) => {
            assert_eq!(expect_, Some(val), "parse_string_to_number({:?})", blocksz_str);
        }
        Err(err) => {
            assert_eq!(expect_, None, "parse_string_to_number({:?}) error {}", blocksz_str, err);
        }
    }
}

#[test]
fn test_blocksz_def() {
    match blocksz_def() {
        Ok(blocksz) => {
            assert_eq!(blocksz, BLOCKSZ_DEF);
        }
        Err(err) => {
            panic!("blocksz_def failed: {err}");
        }
    }
}

/// Helper wrapper to create a new BlockReader
fn new_BlockReader(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
) -> BlockReader {
    stack_offset_set(Some(2));
    eprintln!("new_BlockReader({:?}, {}, {})", path, filetype, blocksz);
    match BlockReader::new(path_id_generator(), path.clone(), filetype, blocksz) {
        Ok(br) => {
            defo!("opened {:?}", path);
            defo!("new {:?}", &br);
            br
        }
        Err(err) => {
            panic!("ERROR: BlockReader.open({:?}, {}) {}", path, blocksz, err);
        }
    }
}

#[test]
fn test_new_BlockReader_1() {
    new_BlockReader(&NTF_LOG_EMPTY_FPATH, FILETYPE_UTF8, 1024);
}

#[test_case(
    FPath::from("THIS/PATH_DOES/NOT/EXIST!!!"),
    FILETYPE_UTF8
)]
#[test_case(
    FPath::from("THIS/PATH_DOES/NOT/EXIST!!!.lz4"),
    FILETYPE_UTF8_LZ4
)]
#[test_case(
    FPath::from("THIS/PATH_DOES/NOT/EXIST!!!.gz"),
    FILETYPE_UTF8_GZ
)]
#[test_case(
    FPath::from("THIS/PATH_DOES/NOT/EXIST!!!.tar"),
    FILETYPE_UTF8_TAR
)]
#[test_case(
    FPath::from("THIS/PATH_DOES/NOT/EXIST!!!.xz"),
    FILETYPE_UTF8_XZ
)]
fn test_new_BlockReader_2_bad_path(
    path: FPath,
    filetype: FileType,
) {
    match BlockReader::new(path_id_generator(), path.clone(), filetype, 1024) {
        Ok(_) => {
            panic!("expected Err for {:?}", path);
        }
        Err(err) => {
            defo!("error (expected): {}", err);
        }
    };
}

#[cfg(target_family = "unix")]
#[test]
fn test_new_BlockReader_no_file_permissions() {
    let ntf = create_temp_file_no_permissions(".txt");
    let path = ntf.path();
    let fpath = path_to_fpath(path);
    match BlockReader::new(path_id_generator(), fpath.clone(), FILETYPE_UTF8, 1024) {
        Ok(_) => {
            panic!("no permissions to read {:?}", path);
        }
        Err(err) => {
            defo!("no permissions to read {:?}", path);
            defo!("error (expected): {}", err);
        }
    }
}

const BSZ: BlockSz = 64;

/// XXX: assumes files are not more than two blocks in size `BSZ`
#[test_case(&NTF_SYSLINE_2_PATH, FILETYPE_UTF8, BSZ, Some(*NTF_SYSLINE_2_SZ - BSZ), 1, *NTF_SYSLINE_2_SZ; "sysline_2")]
#[test_case(&NTF_1BYTE_FPATH, FILETYPE_UTF8, 1, None, 0, 1; "1byte")]
#[test_case(&NTF_8BYTE_FPATH, FILETYPE_UTF8, 8, None, 0, 8; "8byte")]
#[test_case(&NTF_BZ2_1BYTE_FPATH, FILETYPE_UTF8_BZ2, 1, None, 0, 1; "bz2_1byte")]
#[test_case(&NTF_GZ_1BYTE_FPATH, FILETYPE_UTF8_GZ, 1, None, 0, 1; "gz_1byte")]
#[test_case(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 8, None, 0, 8; "bz2_8byte")]
#[test_case(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 8, None, 0, 8; "gz_8byte")]
#[test_case(&NTF_LZ4_8BYTE_FPATH, FILETYPE_UTF8_LZ4, 8, None, 0, 8; "lz4_8byte")]
#[test_case(&NTF_XZ_1BYTE_FPATH, FILETYPE_UTF8_XZ, 1, None, 0, 1; "xz_1byte")]
#[test_case(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, 8, None, 0, 8; "xz_8byte")]
#[test_case(&NTF_TAR_1BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 1, None, 0, 1; "tar_1byte")]
#[test_case(&NTF_ZIP_1BYTE_FPATH, FILETYPE_UTF8_ZIP, 1, None, 0, 1; "zip_1byte")]
#[test_case(&NTF_ZIP_8BYTE_FPATH, FILETYPE_UTF8_ZIP, 8, None, 0, 8; "zip_8byte")]
fn test_BlockReader_helpers(
    path: &FPath,
    filetype: FileType,
    blocksz_0: BlockSz,
    blocksz_1: Option<BlockSz>,
    last: BlockOffset,
    filesz: FileSz,
) {
    let br = new_BlockReader(path, filetype, BSZ);

    assert_eq!(br.blocksz_at_blockoffset(&0), blocksz_0, "bad blocksz_0 {:?}", path);
    assert_eq!(br.file_offset_at_block_offset_self(0), 0, "bad file_offset_at_block_offset_self(0) {:?}", path);
    if let Some(b) = blocksz_1 {
        assert_eq!(br.blocksz_at_blockoffset(&1), b, "bad blocksz_1 {:?}", path);
        assert_eq!(br.file_offset_at_block_offset_self(1), BSZ, "bad file_offset_at_block_offset_self(1) {:?}", path);
    }
    assert_eq!(br.blocksz(), BSZ);
    assert_eq!(br.filesz(), filesz, "bad filesz {:?}", path);
    let mut fileoffset_last = filesz;
    if filesz > 0 {
        fileoffset_last -= 1;
    }
    assert_eq!(br.fileoffset_last(), fileoffset_last, "bad fileoffset_last {:?}", path);
    assert_eq!(br.filetype(), filetype);
    assert_eq!(br.blockoffset_last(), last, "bad blockoffset_last {:?}", path);
    assert_eq!(br.path(), path);
    _ = br.mtime();
}

// -------------------------------------------------------------------------------------------------

type ResultFind_Check = ResultFind<(), ()>;
type Checks = Vec<(BlockOffset, (Vec<u8>, ResultFind_Check))>;

const FOUND: ResultFind_Check = ResultFind_Check::Found(());
const DONE: ResultFind_Check = ResultFind_Check::Done;

/// test of basic test of BlockReader things
#[allow(non_snake_case)]
fn test_BlockReader(
    // 1. create a `BlockReader` with these parameters
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
    // 2. then read these offsets
    offsets: &[BlockOffset],
    // 3. last check these blocks
    checks: &Checks,
) {
    defn!("({:?}, {})", path, blocksz);
    defo!("new_BlockReader({:?}, {}, {})", path, filetype, blocksz);
    let mut br1 = new_BlockReader(path, filetype, blocksz);

    br1.disable_drop_data();

    for offset in offsets.iter() {
        {
            defo!("read_block({})", offset);
            let blockp = br1.read_block(*offset);
            match blockp {
                ResultFindReadBlock::Found(_val) => {
                    let _boff: FileOffset = BlockReader::file_offset_at_block_offset(*offset, blocksz);
                }
                ResultFindReadBlock::Done => {
                    continue;
                }
                ResultFindReadBlock::Err(err) => {
                    panic!("ERROR: blockreader.read({}) error {}", offset, err);
                }
            };
        }
    }

    for (i, (offset, (block_expect, results3))) in checks.iter().enumerate() {
        // get the block data before calling `read_block`
        defo!("check[{i}]: read_block({}); expect block.len {}, result {:?}", offset, block_expect.len(), results3,);
        match br1.read_block(*offset) {
            ResultFindReadBlock::Found(_) => {
                assert!(results3.is_found(), "Got ResultFind::Found, Expected {:?}", results3);
            }
            ResultFindReadBlock::Done => {
                assert!(results3.is_done(), "Got ResultFind::Done, Expected {:?}", results3);
                continue;
            }
            ResultFindReadBlock::Err(err) => {
                eprintln!("ERROR: blockreader.read({}) error {}", offset, err);
                assert!(results3.is_err(), "Got ResultFind::Err, Expected {:?}", results3);
                continue;
            }
        }
        let block_actual_opt = br1.get_block(offset);
        let block_actual: Bytes = block_actual_opt.unwrap();
        let block_expect_str = String::from_utf8_lossy(block_expect);
        let block_actual_str = String::from_utf8_lossy(&block_actual);
        assert_eq!(
            block_expect, &block_actual,
            "\ncheck[{i}]\nblocks at blockoffset {} do not match\nExpected {:?}\nActual   {:?}",
            offset, block_expect_str, block_actual_str,
        );
    }

    defx!();
}

// TODO: [2022/08/05] tests for bad files, unparsable files, multiple streams, etc.

// -------------------------------------------------------------------------------------------------

// reading plain file tests


    static NTF_BASIC_10: LazyLock<NamedTempFile> = LazyLock::new(|| {
        create_temp_file(
            "\
1901-01-01 00:01:01 1
1902-01-02 00:02:02 2
1903-01-03 00:03:03 3
1904-01-04 00:04:04 4
1905-01-05 00:05:05 5
1906-01-06 00:10:06 6
1907-01-07 00:11:07 7
1908-01-08 00:12:08 8
1909-01-09 00:13:09 9
1910-01-10 00:14:10 10",
        )
    });
    static NTF_BASIC_10_FPATH: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&NTF_BASIC_10));


#[test]
fn test_new_read_block_basic10_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((
        0,
        (
            vec![
                b'1', b'9', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_0_1_6_22() {
    let offsets: Vec<BlockOffset> = vec![0, 1, 6, 22];
    let mut checks = Checks::new();
    checks.push((
        0,
        (
            vec![
                b'1', b'9', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    checks.push((
        1,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    checks.push((
        6,
        (
            vec![
                b'0', b'2', b'-', b'0',
            ],
            FOUND,
        ),
    ));
    checks.push((
        22,
        (
            vec![
                b'1', b'9', b'0', b'5',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_0_2_2_1() {
    let offsets: Vec<BlockOffset> = vec![0, 1, 2];
    let mut checks = Checks::new();
    checks.push((
        0,
        (
            vec![
                b'1', b'9', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    checks.push((
        2,
        (
            vec![
                b'0', b'1', b' ', b'0',
            ],
            FOUND,
        ),
    ));
    checks.push((
        2,
        (
            vec![
                b'0', b'1', b' ', b'0',
            ],
            FOUND,
        ),
    ));
    checks.push((
        1,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_2_1_0() {
    let offsets: Vec<BlockOffset> = vec![2, 1, 0];
    let mut checks = Checks::new();
    checks.push((
        2,
        (
            vec![
                b'0', b'1', b' ', b'0',
            ],
            FOUND,
        ),
    ));
    checks.push((
        1,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    checks.push((
        0,
        (
            vec![
                b'1', b'9', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_0_1_2_3_3_2() {
    let offsets: Vec<BlockOffset> = vec![0, 1, BLOCKSZ_MIN, 3];
    let mut checks = Checks::new();
    checks.push((
        0,
        (
            vec![
                b'1', b'9', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    checks.push((
        1,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    checks.push((
        2,
        (
            vec![
                b'0', b'1', b' ', b'0',
            ],
            FOUND,
        ),
    ));
    checks.push((
        3,
        (
            vec![
                b'0', b':', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    checks.push((
        3,
        (
            vec![
                b'0', b':', b'0', b'1',
            ],
            FOUND,
        ),
    ));
    checks.push((
        2,
        (
            vec![
                b'0', b'1', b' ', b'0',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_33_34_32() {
    let offsets: Vec<BlockOffset> = vec![33, 34, 32];
    let mut checks = Checks::new();
    checks.push((
        33,
        (
            vec![
                b'1', b'9', b'0', b'7',
            ],
            FOUND,
        ),
    ));
    checks.push((
        34,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    checks.push((
        32,
        (
            vec![
                b'6', b' ', b'6', b'\n',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_new_read_block_basic10_34_Done_34() {
    let offsets: Vec<BlockOffset> = vec![34];
    let mut checks = Checks::new();
    checks.push((
        34,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    checks.push((99999, (vec![], DONE)));
    checks.push((
        34,
        (
            vec![
                b'-', b'0', b'1', b'-',
            ],
            FOUND,
        ),
    ));
    test_BlockReader(&NTF_BASIC_10_FPATH, FILETYPE_UTF8, BLOCKSZ_MIN, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading bz2 file tests

#[test]
fn test_bz2_new_read_block_bz2_0bytes_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![], DONE)));
    test_BlockReader(&NTF_BZ2_EMPTY_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_1bytes_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![b'A'], FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_BZ2_1BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_bsz2_0_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_bsz2_1_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_1_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_1_0_1_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_1_0_bszmin() {
    let offsets: Vec<BlockOffset> = vec![1, 0];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_bsz4() {
    let offsets: Vec<BlockOffset> = vec![];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 4, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 4, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_1_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 4, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_1_Done_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 4, &offsets, &checks);
}

#[test]
fn test_bz2_new_read_block_bz2_8bytes_0_bsz16() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_BZ2_8BYTE_FPATH, FILETYPE_UTF8_BZ2, 16, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading gz file tests

#[test]
fn test_gz_new_read_block_gz_0bytes_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![], DONE)));
    test_BlockReader(&NTF_GZ_EMPTY_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_1bytes_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![b'A'], FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_GZ_1BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_bsz2_0_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_bsz2_1_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_1_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_1_0_bszmin() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_1_0_bszmin() {
    let offsets: Vec<BlockOffset> = vec![1, 0];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_bsz4() {
    let offsets: Vec<BlockOffset> = vec![];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_1_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_1_Done_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, &offsets, &checks);
}

#[test]
fn test_gz_new_read_block_gz_8bytes_0_bsz16() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 16, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading lz4 file tests

#[test]
fn test_lz4_new_read_block_lz4_8bytes_0_1_bsz4() {
    let offsets: Vec<BlockOffset> = vec![];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_LZ4_8BYTE_FPATH, FILETYPE_UTF8_LZ4, 4, &offsets, &checks);
}

#[test]
fn test_lz4_new_read_block_lz4_8bytes_0_1_Done_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((2, (vec![], DONE)));
    test_BlockReader(&NTF_LZ4_8BYTE_FPATH, FILETYPE_UTF8_LZ4, 4, &offsets, &checks);
}

#[test]
fn test_lz4_new_read_block_lz4_8bytes_0_bsz16() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_LZ4_8BYTE_FPATH, FILETYPE_UTF8_LZ4, 16, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading xz file tests

fn create_xz_temp_file(mut data: &[u8]) -> NamedTempFile {
    let mut compressed: Vec<u8> = Vec::new();
    lzma_rs::xz_compress(&mut data, &mut compressed).unwrap();

    create_temp_file_bytes_with_suffix(&compressed, &String::from("-streamed.xz"))
}

#[test]
fn test_xz_new_xz_does_not_decompress_data() {
    let br = new_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN);

    assert_eq!(br.filesz(), 8);
    assert_eq!(br.count_bytes(), 0);
    assert_eq!(br.count_blocks_processed(), 0);
    assert!(br.get_block(&0).is_none());
}

#[test]
fn test_xz_read_block_xz_forward_request_streams_intermediate_blocks() {
    let data: Vec<u8> = (0..40).collect();
    let ntf = create_xz_temp_file(&data);
    let path = ntf_fpath(&ntf);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_XZ, BLOCKSZ_MIN);

    match br.read_block(5) {
        ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), &data[20..24]),
        result => panic!("read_block(5) returned {result:?}"),
    }
    assert_eq!(br.count_bytes(), 24);
    assert_eq!(br.count_blocks_processed(), 6);
    for blockoffset in 0..5 {
        assert!(
            br.get_block(&blockoffset)
                .is_none(),
            "block {blockoffset} was not dropped"
        );
    }
    assert_eq!(
        br.get_block(&5)
            .unwrap()
            .as_slice(),
        &data[20..24]
    );
}

#[test]
fn test_xz_read_block_xz_reports_terminal_checksum_error() {
    let mut data = XZ_8BYTE_DATA;
    data[36] ^= 0x01;
    let ntf = create_temp_file_bytes_with_suffix(&data, &String::from("-bad-check.xz"));
    let path = ntf_fpath(&ntf);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_XZ, BLOCKSZ_MIN);

    match br.read_block(1) {
        ResultFindReadBlock::Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::InvalidData),
        result => panic!("read_block(1) returned {result:?}"),
    }
    assert!(br.get_block(&1).is_none());
}

#[test]
fn test_xz_new_xz_rejects_bad_index_crc() {
    let mut data = XZ_8BYTE_DATA;
    let index_crc_at = data.len() - 13;
    data[index_crc_at] ^= 0x01;
    let ntf = create_temp_file_bytes_with_suffix(&data, &String::from("-bad-index.xz"));
    let path = ntf_fpath(&ntf);

    match BlockReader::new(path_id_generator(), path, FILETYPE_UTF8_XZ, BLOCKSZ_MIN) {
        Ok(_) => panic!("BlockReader::new accepted an XZ file with a bad index CRC"),
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::InvalidData),
    }
}

#[test]
fn test_xz_drop_xz_reader_with_pending_output() {
    let data: Vec<u8> = (0..64).collect();
    let ntf = create_xz_temp_file(&data);
    let path = ntf_fpath(&ntf);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_XZ, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    drop(br);
}

#[test]
fn test_xz_new_read_block_xz_0bytes() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![], DONE)));
    test_BlockReader(&NTF_XZ_EMPTY_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_1bytes() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![b'A'], FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_XZ_1BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0_1() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0_1_0() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_1_0() {
    let offsets: Vec<BlockOffset> = vec![1, 0];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0_1_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, 4, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0_1_Done_bsz4() {
    let offsets: Vec<BlockOffset> = vec![0, 1];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((2, (vec![], DONE)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, 4, &offsets, &checks);
}

#[test]
fn test_xz_new_read_block_xz_8bytes_0_bsz16() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    checks.push((0, (BYTES_ABCDEFGH.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_XZ_8BYTE_FPATH, FILETYPE_UTF8_XZ, 16, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading tar file tests

fn tar_temp_file(
    data: &[u8],
    truncate_at: Option<usize>,
) -> (NamedTempFile, FPath) {
    const ENTRY_PATH: &str = "fileA.txt";

    let mut tar_data: Vec<u8> = Vec::new();
    {
        let mut builder = ::tar::Builder::new(&mut tar_data);
        let mut header = ::tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_cksum();
        builder
            .append_data(&mut header, ENTRY_PATH, data)
            .unwrap();
        builder.finish().unwrap();
    }
    if let Some(at) = truncate_at {
        tar_data.truncate(at);
    }
    let ntf = create_temp_file_bytes_with_suffix(&tar_data, &String::from("-streamed.tar"));
    let path = format!("{}{}{}", ntf_fpath(&ntf), SUBPATH_SEP, ENTRY_PATH);

    (ntf, path)
}

#[test]
fn test_tar_new_tar_does_not_read_entry_data() {
    let br = new_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN);

    assert_eq!(br.filesz(), 8);
    assert_eq!(br.count_bytes(), 0);
    assert_eq!(br.count_blocks_processed(), 0);
    assert!(br.get_block(&0).is_none());
}

#[test]
fn test_tar_read_block_tar_reads_only_requested_block() {
    let mut br = new_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN);

    match br.read_block(0) {
        ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), BYTES_ABCD.as_slice()),
        result => panic!("read_block(0) returned {result:?}"),
    }
    assert_eq!(br.count_bytes(), BLOCKSZ_MIN);
    assert_eq!(br.count_blocks_processed(), 1);
    assert!(br.get_block(&1).is_none());
}

#[test]
fn test_tar_read_block_rejects_dropped_block() {
    let mut br = new_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    assert!(br.read_block(1).is_found());
    assert!(br.get_block(&0).is_none());
    match br.read_block(0) {
        ResultFindReadBlock::Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput),
        result => panic!("read_block(0) returned {result:?}"),
    }
    assert_eq!(br.count_blocks_processed(), 2);
}

#[test]
fn test_tar_drop_reader_with_pending_output() {
    let mut br = new_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    drop(br);
}

#[test]
fn test_tar_read_block_tar_reports_truncated_entry() {
    let (_ntf, path) = tar_temp_file(BYTES_ABCDEFGH.as_slice(), Some(512 + BLOCKSZ_MIN as usize));
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_TAR, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    match br.read_block(1) {
        ResultFindReadBlock::Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof),
        result => panic!("read_block(1) returned {result:?}"),
    }
    assert!(br.get_block(&1).is_none());
}

#[test]
fn test_tar_new_read_block_tar_0byte_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![], DONE)));
    test_BlockReader(&NTF_TAR_0BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_1byte_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (vec![b'A'], FOUND)));
    test_BlockReader(&NTF_TAR_1BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_oldgnu_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_3BYTE_OLDGNU_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_oldgnu_0_1() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_TAR_3BYTE_OLDGNU_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_pax_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_3BYTE_PAX_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_pax_0_1() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_TAR_3BYTE_PAX_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_ustar_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_3BYTE_USTAR_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_3byte_ustar_0_1() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABC.clone(), FOUND)));
    checks.push((1, (vec![], DONE)));
    test_BlockReader(&NTF_TAR_3BYTE_USTAR_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_8byte_0() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_8byte_0_1_0_1() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    checks.push((0, (BYTES_ABCD.clone(), FOUND)));
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_8byte_1() {
    let offsets: Vec<BlockOffset> = vec![1];
    let mut checks = Checks::new();
    checks.push((1, (BYTES_EFGH.clone(), FOUND)));
    test_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

#[test]
fn test_tar_new_read_block_tar_8byte_99() {
    let offsets: Vec<BlockOffset> = vec![0];
    let mut checks = Checks::new();
    checks.push((99, (vec![], DONE)));
    test_BlockReader(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, BLOCKSZ_MIN, &offsets, &checks);
}

// -------------------------------------------------------------------------------------------------

// reading zip file tests

const FILETYPE_UTF8_ZIP: FileType = FileType::Text {
    archival_type: FileTypeArchive::Zip,
    encoding_type: FileTypeTextEncoding::Utf8Ascii,
};
/// content of file `dtf2-2.log` but with `\r\n` line endings instead of `\n`
const ZIP_DTF2_2_BYTES: &[u8] = b"2000-01-01T00:00:00 [dtf2-2]\r\n\r\n2000-01-01T00:00:01 [dtf2-2]a\r\n";

/// helper function to create a temporary zip file with the given data
fn zip_temp_file(data: &[u8]) -> (NamedTempFile, FPath) {
    const ENTRY_PATH: &str = "fileA.txt";

    let mut builder = ZipWriter::new(Cursor::new(Vec::new()));
    builder.start_file(
        ENTRY_PATH,
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    ).unwrap();
    builder.write_all(data).unwrap();
    let zip_data = builder.finish().unwrap().into_inner();
    let ntf = create_temp_file_bytes_with_suffix(&zip_data, &String::from("-streamed.zip"));
    let path = format!("{}{}{}", ntf_fpath(&ntf), SUBPATH_SEP, ENTRY_PATH);

    (ntf, path)
}


    static NTF_ZIP_1BYTE: LazyLock<(NamedTempFile, FPath)> = LazyLock::new(|| zip_temp_file(BYTES_A.as_slice()));
    static NTF_ZIP_1BYTE_FPATH: LazyLock<FPath> = LazyLock::new(|| NTF_ZIP_1BYTE.1.clone());
    static NTF_ZIP_8BYTE: LazyLock<(NamedTempFile, FPath)> = LazyLock::new(|| zip_temp_file(BYTES_ABCDEFGH.as_slice()));
    static NTF_ZIP_8BYTE_FPATH: LazyLock<FPath> = LazyLock::new(|| NTF_ZIP_8BYTE.1.clone());


fn assert_zip_mtime(path: &FPath, expected: SystemTime) {
    let mut br = new_BlockReader(path, FILETYPE_UTF8_ZIP, BSZ);

    assert_eq!(br.mtime(), expected, "mtime for {path:?}");
    assert_eq!(br.count_bytes(), 0);
    assert_eq!(br.count_blocks_processed(), 0);
    assert_eq!(br.filesz(), ZIP_DTF2_2_BYTES.len() as FileSz);
    match br.read_block(0) {
        ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), ZIP_DTF2_2_BYTES),
        result => panic!("read_block(0) returned {result:?}"),
    }
    assert_eq!(br.mtime(), expected, "mtime after reading {path:?}");
    assert_eq!(br.count_bytes(), ZIP_DTF2_2_BYTES.len() as Count);
    assert!(br.read_block(1).is_done());
}

// All three fixtures have the same whole-second mtime; their access/creation fields differ.
#[test_case("100ns", 0, 133_436_317_866_708_256; "creation_time_100ns")]
#[test_case("None", 0, 0; "no_access_or_creation_time")]
#[test_case("OnlyAccessTime", 134_358_962_959_828_588, 0; "access_time_not_used_as_mtime")]
fn test_zip_mtime_supplied_timestamps(
    suffix: &str,
    atime: u64,
    ctime: u64,
) {
    let archive_path = format!("logs/other/test_cases/dtf2-2.Deflate.timestamp{suffix}.zip");
    let mut archive = ZipArchive::new(std::fs::File::open(&archive_path).unwrap()).unwrap();
    assert_eq!(archive.len(), 1);
    let entry = archive.by_index(0).unwrap();
    assert_eq!(entry.name().unwrap().as_ref(), "dtf2-2.log");
    assert_eq!(entry.compression(), CompressionMethod::Deflated);
    let ntfs_times = entry.extra_data_fields().find_map(|field| match field {
        ExtraField::Ntfs(time) => Some((time.mtime(), time.atime(), time.ctime())),
        _ => None,
    });
    assert_eq!(ntfs_times, Some((125_911_872_010_000_000, atime, ctime)));

    let path = format!("{archive_path}{SUBPATH_SEP}dtf2-2.log");
    assert_zip_mtime(&path, SystemTime::UNIX_EPOCH + Duration::new(946_713_601, 0));
}

fn zip_timestamp_temp_file(
    suffix: &str,
    mtime: u64,
    clear_dos_time: bool,
) -> (NamedTempFile, FPath) {
    const CENTRAL_HEADER_SZ: usize = 46;
    const NTFS_HEADER: &[u8] = b"\x0a\x00\x20\x00\x00\x00\x00\x00\x01\x00\x18\x00";

    let archive_path = format!("logs/other/test_cases/dtf2-2.Deflate.timestamp{suffix}.zip");
    let mut data = std::fs::read(archive_path).unwrap();
    let (local_header, central_header, extra_start) = {
        let mut archive = ZipArchive::new(Cursor::new(&data)).unwrap();
        assert_eq!(archive.len(), 1);
        let entry = archive.by_index(0).unwrap();
        let local_header = entry.header_start() as usize;
        let central_header = entry.central_header_start() as usize;
        let extra_start = central_header + CENTRAL_HEADER_SZ + entry.name_raw().len();
        (local_header, central_header, extra_start)
    };
    assert_eq!(&data[extra_start..extra_start + NTFS_HEADER.len()], NTFS_HEADER);
    // The NTFS modification FILETIME follows its 12-byte extra-field header.
    let mtime_start = extra_start + NTFS_HEADER.len();
    data[mtime_start..mtime_start + 8].copy_from_slice(&mtime.to_le_bytes());
    if clear_dos_time {
        data[local_header + 10..local_header + 14].fill(0);
        data[central_header + 12..central_header + 16].fill(0);
    }
    let ntf = create_temp_file_bytes_with_suffix(&data, &String::from("-timestamp.zip"));
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    std::fs::set_times(
        ntf.path(),
        std::fs::FileTimes::new().set_modified(mtime),
    ).unwrap();
    let path = format!("{}{}dtf2-2.log", ntf_fpath(&ntf), SUBPATH_SEP);

    (ntf, path)
}

#[test]
fn test_zip_mtime_preserves_100ns_precision() {
    let (_ntf, path) = zip_timestamp_temp_file("100ns", 125_911_872_011_234_567, false);
    assert_zip_mtime(&path, SystemTime::UNIX_EPOCH + Duration::new(946_713_601, 123_456_700));
}

#[test_case(false; "local_dos_time")]
#[test_case(true; "archive_filesystem_time")]
fn test_zip_mtime_missing_modification_time_fallback(clear_dos_time: bool) {
    let (ntf, path) = zip_timestamp_temp_file("OnlyAccessTime", 0, clear_dos_time);
    let mut archive = ZipArchive::new(ntf.reopen().unwrap()).unwrap();
    let entry = archive.by_index(0).unwrap();
    let ntfs_times = entry.extra_data_fields().find_map(|field| match field {
        ExtraField::Ntfs(time) => Some((time.mtime(), time.atime())),
        _ => None,
    });
    assert_eq!(ntfs_times, Some((0, 134_358_962_959_828_588)));
    let archive_mtime = ntf.as_file().metadata().unwrap().modified().unwrap();
    assert_eq!(archive_mtime, SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000));
    let expected = if clear_dos_time {
        archive_mtime
    } else {
        SystemTime::from(Local.with_ymd_and_hms(2000, 1, 1, 1, 0, 2).single().unwrap())
    };
    assert_zip_mtime(&path, expected);
}

#[test]
fn test_zip_new_zip_does_not_read_entry_data() {
    let br = new_BlockReader(&NTF_ZIP_8BYTE_FPATH, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);

    assert_eq!(br.filesz(), 8);
    assert_eq!(br.count_bytes(), 0);
    assert_eq!(br.count_blocks_processed(), 0);
    assert!(br.is_streamed_file());
    assert!(br.get_block(&0).is_none());
}

#[test]
fn test_zip_read_block_zip_reads_only_requested_block() {
    let mut br = new_BlockReader(&NTF_ZIP_8BYTE_FPATH, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);

    match br.read_block(0) {
        ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), BYTES_ABCD.as_slice()),
        result => panic!("read_block(0) returned {result:?}"),
    }
    assert_eq!(br.count_bytes(), BLOCKSZ_MIN);
    assert_eq!(br.count_blocks_processed(), 1);
    assert!(br.get_block(&1).is_none());
}

#[test]
fn test_zip_read_block_zip_forward_request_streams_intermediate_blocks() {
    let data: Vec<u8> = (0..40).collect();
    let (_ntf, path) = zip_temp_file(&data);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);

    match br.read_block(5) {
        ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), &data[20..24]),
        result => panic!("read_block(5) returned {result:?}"),
    }
    assert_eq!(br.count_bytes(), 24);
    assert_eq!(br.count_blocks_processed(), 6);
    for blockoffset in 0..5 {
        assert!(br.get_block(&blockoffset).is_none(), "block {blockoffset} was not dropped");
    }
    assert_eq!(br.get_block(&5).unwrap().as_slice(), &data[20..24]);
}

#[test]
fn test_zip_read_block_rejects_dropped_block() {
    let mut br = new_BlockReader(&NTF_ZIP_8BYTE_FPATH, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    assert!(br.read_block(1).is_found());
    assert!(br.get_block(&0).is_none());
    match br.read_block(0) {
        ResultFindReadBlock::Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput),
        result => panic!("read_block(0) returned {result:?}"),
    }
    assert_eq!(br.count_blocks_processed(), 2);
}

#[test]
fn test_zip_drop_reader_with_pending_output() {
    let data: Vec<u8> = (0..64).collect();
    let (_ntf, path) = zip_temp_file(&data);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);

    assert!(br.read_block(0).is_found());
    drop(br);
}

#[test]
fn test_zip_read_block_zip_reports_truncated_entry() {
    let (ntf, path) = zip_temp_file(BYTES_ABCDEFGH.as_slice());
    let mut archive = ZipArchive::new(ntf.reopen().unwrap()).unwrap();
    let data_start = archive.by_index(0).unwrap().data_start().unwrap();
    drop(archive);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);
    ntf.as_file().set_len(data_start + BLOCKSZ_MIN).unwrap();

    assert!(br.read_block(0).is_found());
    match br.read_block(1) {
        ResultFindReadBlock::Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
            assert!(error.to_string().contains("checksum"), "{error}");
        }
        result => panic!("read_block(1) returned {result:?}"),
    }
    assert!(br.get_block(&1).is_none());
}

#[test]
fn test_zip_read_block_zip_reports_terminal_checksum_error() {
    let (mut ntf, path) = zip_temp_file(BYTES_ABCDEFGH.as_slice());
    let mut archive = ZipArchive::new(ntf.reopen().unwrap()).unwrap();
    let data_start = archive.by_index(0).unwrap().data_start().unwrap();
    drop(archive);
    let mut br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN);
    ntf.as_file_mut().seek(SeekFrom::Start(data_start + BLOCKSZ_MIN)).unwrap();
    ntf.as_file_mut().write_all(b"X").unwrap();

    assert!(br.read_block(0).is_found());
    match br.read_block(1) {
        ResultFindReadBlock::Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
            assert!(error.to_string().contains("checksum"), "{error}");
        }
        result => panic!("read_block(1) returned {result:?}"),
    }
    assert!(br.get_block(&1).is_none());
    assert_eq!(br.count_blocks_processed(), 1);
}

#[test_case(b"", BLOCKSZ_MIN, &[0]; "0byte_0")]
#[test_case(b"A", BLOCKSZ_MIN, &[0, 1]; "1byte_0_done")]
#[test_case(b"ABC", BLOCKSZ_MIN, &[0, 0, 1]; "3byte_0_repeat_done")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[0]; "8byte_0")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[0, 1]; "8byte_0_1")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[0, 1, 0, 1]; "8byte_0_1_0_1")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[1, 0]; "8byte_1_0")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[1]; "8byte_1")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[0, 99]; "8byte_99")]
#[test_case(b"ABCDEFGH", BLOCKSZ_MIN, &[0, 1, 2, 1]; "8byte_done_repeat")]
#[test_case(b"ABCDEFGH", 16, &[0, 0, 1, 0, 1]; "8byte_bsz16")]
fn test_zip_new_read_block(
    data: &[u8],
    blocksz: BlockSz,
    offsets: &[BlockOffset],
) {
    let (_ntf, path) = zip_temp_file(data);
    let checks: Checks = offsets.iter().map(|offset| {
        let begin = (*offset * blocksz) as usize;
        if begin >= data.len() {
            (*offset, (vec![], DONE))
        } else {
            let end = std::cmp::min(begin + blocksz as usize, data.len());
            (*offset, (data[begin..end].to_vec(), FOUND))
        }
    }).collect();
    test_BlockReader(&path, FILETYPE_UTF8_ZIP, blocksz, offsets, &checks);
}

#[test_case("Deflate", CompressionMethod::Deflated; "deflate")]
#[test_case("Deflate64", CompressionMethod::Deflate64; "deflate64")]
#[test_case("PPMd", CompressionMethod::Ppmd; "ppmd")]
// The bzip2-named fixture uses Stored compression, not BZip2.
#[test_case("bzip2", CompressionMethod::Stored; "stored_bzip2_named_fixture")]
#[test_case("lzma", CompressionMethod::Lzma; "lzma")]
fn test_zip_read_block_compression_methods(
    suffix: &str,
    method: CompressionMethod,
) {
    let archive_path = format!("logs/other/test_cases/dtf2-2.log.{suffix}.zip");
    let archive = ZipArchive::new(std::fs::File::open(&archive_path).unwrap()).unwrap();
    assert_eq!(archive.by_index_data(0).unwrap().compression(), method);
    let path = format!("{archive_path}{SUBPATH_SEP}dtf2-2.log");

    // These archives preserve CRLF, unlike the LF originals beside them.
    for blocksz in [BLOCKSZ_MIN, 8, BSZ] {
        let mut br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, blocksz);
        br.disable_drop_data();
        assert_eq!(br.filesz(), ZIP_DTF2_2_BYTES.len() as FileSz);
        for (offset, expected) in ZIP_DTF2_2_BYTES.chunks(blocksz as usize).enumerate() {
            match br.read_block(offset as BlockOffset) {
                ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), expected, "{suffix}, blocksz {blocksz}, block {offset}"),
                result => panic!("{suffix}, blocksz {blocksz}: read_block({offset}) returned {result:?}"),
            }
        }
        let blockn = ZIP_DTF2_2_BYTES.len().div_ceil(blocksz as usize) as BlockOffset;
        assert_eq!(br.count_bytes(), ZIP_DTF2_2_BYTES.len() as Count);
        assert_eq!(br.count_blocks_processed(), blockn);
        assert!(br.read_block(blockn).is_done());
        match br.read_block(0) {
            ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), &ZIP_DTF2_2_BYTES[..std::cmp::min(blocksz as usize, ZIP_DTF2_2_BYTES.len())]),
            result => panic!("retained first block returned {result:?}"),
        }
        assert_eq!(br.count_bytes(), ZIP_DTF2_2_BYTES.len() as Count);
    }
}

#[test]
fn test_zip_new_rejects_encrypted_member() {
    let path = format!("logs/other/test_cases/dtf2-2.log.Deflate.encrypted.zip{SUBPATH_SEP}dtf2-2.log");
    match BlockReader::new(path_id_generator(), path, FILETYPE_UTF8_ZIP, BLOCKSZ_MIN) {
        Ok(_) => panic!("BlockReader::new accepted an encrypted ZIP member"),
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::Unsupported),
    }
}

#[test_case(BLOCKSZ_MIN; "bsz4")]
#[test_case(BSZ; "bsz64")]
#[test_case(128; "bsz128")]
fn test_zip_read_block_multiple_members(blocksz: BlockSz) {
    const MEMBERS: [(&str, &[u8]); 3] = [
        ("dtf3-1.log", b"2000-01-01 00:00:00 [dtf3-1]\r\n"),
        ("dtf3-2a.log", b"2000-01-01 00:00:00.000 [dtf3-2a]\r\n2000-01-01 00:00:00.001 [dtf3-2a]a"),
        ("dtf3-2b.log", b"2000-01-01 00:00:00.002 [dtf3-2b]\r\n\r\n2000-01-01 00:00:00.003 [dtf3-2b]a\r\na"),
    ];
    let archive = ZipArchive::new(std::fs::File::open("logs/other/test_cases/dtf3.zip").unwrap()).unwrap();
    assert_eq!(archive.len(), MEMBERS.len());
    let mut readers: Vec<BlockReader> = MEMBERS.iter().map(|(name, expected)| {
        let path = format!("logs/other/test_cases/dtf3.zip{SUBPATH_SEP}{name}");
        let br = new_BlockReader(&path, FILETYPE_UTF8_ZIP, blocksz);
        assert_eq!(br.path(), &path);
        assert_eq!(br.filesz(), expected.len() as FileSz);
        br
    }).collect();
    let blockn_max = MEMBERS.iter().map(|(_, expected)| expected.len().div_ceil(blocksz as usize)).max().unwrap();

    for offset in 0..=blockn_max {
        for (br, (name, expected)) in readers.iter_mut().zip(MEMBERS) {
            let begin = offset * blocksz as usize;
            if begin >= expected.len() {
                assert!(br.read_block(offset as BlockOffset).is_done(), "{name}, block {offset}");
            } else {
                let end = std::cmp::min(begin + blocksz as usize, expected.len());
                match br.read_block(offset as BlockOffset) {
                    ResultFindReadBlock::Found(blockp) => assert_eq!(blockp.as_slice(), &expected[begin..end], "{name}, block {offset}"),
                    result => panic!("{name}: read_block({offset}) returned {result:?}"),
                }
            }
        }
    }
    for (br, (_, expected)) in readers.iter().zip(MEMBERS) {
        assert_eq!(br.count_bytes(), expected.len() as Count);
        assert_eq!(br.count_blocks_processed(), expected.len().div_ceil(blocksz as usize) as Count);
    }
}

// -------------------------------------------------------------------------------------------------

// `read_data` tests

// RD0

const RD0_SZ: usize = 0;
const RD0_BUFFER: [u8; RD0_SZ] = [];
const RD0_FILENAME: &str = "rd0.data";
const RD0_FT: FileType = FILETYPE_UTF8;

static RD0_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD0_BUFFER.as_slice(), &String::from(RD0_FILENAME)));
static RD0_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD0_NTF));

// RD1

const RD1_SZ: usize = 1;
const RD1_BUFFER: [u8; RD1_SZ] = [0];
const RD1_FILENAME: &str = "rd1.data";
const RD1_FT: FileType = FILETYPE_UTF8;

static RD1_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD1_BUFFER.as_slice(), &String::from(RD1_FILENAME)));
static RD1_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD1_NTF));

// RD2

const RD2_SZ: usize = 2;
const RD2_BUFFER: [u8; RD2_SZ] = [0, 1];
const RD2_FILENAME: &str = "rd2.data";
const RD2_FT: FileType = FILETYPE_UTF8;

static RD2_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD2_BUFFER.as_slice(), &String::from(RD2_FILENAME)));
static RD2_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD2_NTF));

// RD3

const RD3_SZ: usize = 3;
const RD3_BUFFER: [u8; RD3_SZ] = [0, 1, 2];
const RD3_FILENAME: &str = "rd3.data";
const RD3_FT: FileType = FILETYPE_UTF8;

static RD3_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD3_BUFFER.as_slice(), &String::from(RD3_FILENAME)));
static RD3_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD3_NTF));

// RD4

const RD4_SZ: usize = 4;
const RD4_BUFFER: [u8; RD4_SZ] = [0, 1, 2, 3];
const RD4_FILENAME: &str = "rd4.data";
const RD4_FT: FileType = FILETYPE_UTF8;

static RD4_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD4_BUFFER.as_slice(), &String::from(RD4_FILENAME)));
static RD4_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD4_NTF));

// RD5

const RD5_SZ: usize = 5;
const RD5_BUFFER: [u8; RD5_SZ] = [0, 1, 2, 3, 4];
const RD5_FILENAME: &str = "rd5.data";
const RD5_FT: FileType = FILETYPE_UTF8;


static RD5_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD5_BUFFER.as_slice(), &String::from(RD5_FILENAME)));
static RD5_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD5_NTF));

// RD6

const RD6_SZ: usize = 6;
const RD6_BUFFER: [u8; RD6_SZ] = [0, 1, 2, 3, 4, 5];
const RD6_FILENAME: &str = "rd6.data";
const RD6_FT: FileType = FILETYPE_UTF8;


static RD6_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD6_BUFFER.as_slice(), &String::from(RD6_FILENAME)));
static RD6_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD6_NTF));

// RD7

const RD7_SZ: usize = 7;
const RD7_BUFFER: [u8; RD7_SZ] = [0, 1, 2, 3, 4, 5, 6];
const RD7_FILENAME: &str = "rd7.data";
const RD7_FT: FileType = FILETYPE_UTF8;

static RD7_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD7_BUFFER.as_slice(), &String::from(RD7_FILENAME)));
static RD7_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD7_NTF));

// RD16

const RD16_SZ: usize = 16;
const RD16_BUFFER: [u8; RD16_SZ] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
];
const RD16_FILENAME: &str = "rd16.data";
const RD16_FT: FileType = FILETYPE_UTF8;


static RD16_NTF: LazyLock<NamedTempFile> = LazyLock::new(||
    create_temp_file_bytes_with_suffix(RD16_BUFFER.as_slice(), &String::from(RD16_FILENAME)));
static RD16_FP: LazyLock<FPath> = LazyLock::new(|| ntf_fpath(&RD16_NTF));


#[derive(Debug, Eq, PartialEq)]
enum ResultReadData_Test {
    Found,
    Done,
    _Err,
}

const FOUND_: ResultReadData_Test = ResultReadData_Test::Found;
const DONE_: ResultReadData_Test = ResultReadData_Test::Done;

#[test_case(&RD0_FP, RD0_FT, 4, 0, 0, false, DONE_, &[]; "RD0_4_0_0")]
#[test_case(&RD0_FP, RD0_FT, 4, 0, 1, false, DONE_, &[]; "RD0_4_0_1")]
//
#[test_case(&RD1_FP, RD1_FT, 4, 0, 0, false, DONE_, &[]; "RD1_4_0_0")]
#[test_case(&RD1_FP, RD1_FT, 4, 0, 1, false, FOUND_, &[0]; "RD1_4_0_1")]
#[test_case(&RD1_FP, RD1_FT, 4, 0, 2, false, FOUND_, &[0]; "RD1_4_0_2")]
#[test_case(&RD1_FP, RD1_FT, 4, 0, 3, false, FOUND_, &[0]; "RD1_4_0_3")]
#[test_case(&RD1_FP, RD1_FT, 4, 0, 4, false, FOUND_, &[0]; "RD1_4_0_4")]
#[test_case(&RD1_FP, RD1_FT, 4, 1, 1, false, DONE_, &[]; "RD1_4_1_1")]
#[test_case(&RD1_FP, RD1_FT, 4, 1, 2, false, DONE_, &[]; "RD1_4_1_2")]
#[test_case(&RD1_FP, RD1_FT, 4, 1, 3, false, DONE_, &[]; "RD1_4_1_3")]
//
#[test_case(&RD2_FP, RD2_FT, 4, 0, 0, false, DONE_, &[]; "RD2_4_0_0")]
#[test_case(&RD2_FP, RD2_FT, 4, 0, 1, false, FOUND_, &[0]; "RD2_4_0_1")]
#[test_case(&RD2_FP, RD2_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD2_4_0_2")]
#[test_case(&RD2_FP, RD2_FT, 4, 1, 1, false, DONE_, &[]; "RD2_4_1_1")]
#[test_case(&RD2_FP, RD2_FT, 4, 1, 2, false, FOUND_, &[1]; "RD2_4_1_2")]
//
#[test_case(&RD3_FP, RD3_FT, 4, 0, 0, false, DONE_, &[]; "RD3_4_0_0")]
#[test_case(&RD3_FP, RD3_FT, 4, 0, 1, false, FOUND_, &[0]; "RD3_4_0_1")]
#[test_case(&RD3_FP, RD3_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD3_4_0_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD3_4_0_3")]
#[test_case(&RD3_FP, RD3_FT, 4, 1, 1, false, DONE_, &[]; "RD3_4_1_1")]
#[test_case(&RD3_FP, RD3_FT, 4, 1, 2, false, FOUND_, &[1]; "RD3_4_1_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 1, 3, false, FOUND_, &[1, 2]; "RD3_4_1_3")]
#[test_case(&RD3_FP, RD3_FT, 4, 2, 2, false, DONE_, &[]; "RD3_4_2_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 2, 3, false, FOUND_, &[2]; "RD3_4_2_3")]
//
#[test_case(&RD4_FP, RD4_FT, 4, 0, 0, false, DONE_, &[]; "RD4_4_0_0")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 1, false, FOUND_, &[0]; "RD4_4_0_1")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 1, true, FOUND_, &[0]; "RD4_4_0_1_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD4_4_0_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 2, true, FOUND_, &[0, 1]; "RD4_4_0_2_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD4_4_0_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD4_4_0_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3]; "RD4_4_0_5")]
#[test_case(&RD4_FP, RD4_FT, 4, 1, 1, false, DONE_, &[]; "RD4_4_1_1")]
#[test_case(&RD4_FP, RD4_FT, 4, 1, 2, false, FOUND_, &[1]; "RD4_4_1_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 1, 3, false, FOUND_, &[1, 2]; "RD4_4_1_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 1, 4, false, FOUND_, &[1, 2, 3]; "RD4_4_1_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 2, false, DONE_, &[]; "RD4_4_2_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 3, false, FOUND_, &[2]; "RD4_4_2_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 3, true, FOUND_, &[2]; "RD4_4_2_3_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 4, false, FOUND_, &[2, 3]; "RD4_4_2_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 4, true, FOUND_, &[2, 3]; "RD4_4_2_4_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 2, 5, false, FOUND_, &[2, 3]; "RD4_4_2_5")]
//
#[test_case(&RD5_FP, RD5_FT, 4, 0, 0, false, DONE_, &[]; "RD5_4_0_0")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 1, false, FOUND_, &[0]; "RD5_4_0_1")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 1, true, FOUND_, &[0]; "RD5_4_0_1_oneblock")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD5_4_0_2")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 2, true, FOUND_, &[0, 1]; "RD5_4_0_2_oneblock")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD5_4_0_3")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD5_4_0_4")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3, 4]; "RD5_4_0_5")]
#[test_case(&RD5_FP, RD5_FT, 4, 0, 6, false, FOUND_, &[0, 1, 2, 3, 4]; "RD5_4_0_6")]
#[test_case(&RD5_FP, RD5_FT, 4, 1, 1, false, DONE_, &[]; "RD5_4_1_1")]
#[test_case(&RD5_FP, RD5_FT, 4, 1, 2, false, FOUND_, &[1]; "RD5_4_1_2")]
#[test_case(&RD5_FP, RD5_FT, 4, 1, 3, false, FOUND_, &[1, 2]; "RD5_4_1_3")]
#[test_case(&RD5_FP, RD5_FT, 4, 1, 4, false, FOUND_, &[1, 2, 3]; "RD5_4_1_4")]
#[test_case(&RD5_FP, RD5_FT, 4, 1, 5, false, FOUND_, &[1, 2, 3, 4]; "RD5_4_1_5")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 2, false, DONE_, &[]; "RD5_4_2_2")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 3, false, FOUND_, &[2]; "RD5_4_2_3")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 3, true, FOUND_, &[2]; "RD5_4_2_3_oneblock")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 4, false, FOUND_, &[2, 3]; "RD5_4_2_4")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 4, true, FOUND_, &[2, 3]; "RD5_4_2_4_oneblock")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 5, false, FOUND_, &[2, 3, 4]; "RD5_4_2_5")]
#[test_case(&RD5_FP, RD5_FT, 4, 2, 6, false, FOUND_, &[2, 3, 4]; "RD5_4_2_6")]
//
#[test_case(&RD6_FP, RD6_FT, 4, 0, 0, false, DONE_, &[]; "RD6_4_0_0")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 1, false, FOUND_, &[0]; "RD6_4_0_1")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 1, true, FOUND_, &[0]; "RD6_4_0_1_oneblock")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD6_4_0_2")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 2, true, FOUND_, &[0, 1]; "RD6_4_0_2_oneblock")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD6_4_0_3")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD6_4_0_4")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3, 4]; "RD6_4_0_5")]
#[test_case(&RD6_FP, RD6_FT, 4, 0, 6, false, FOUND_, &[0, 1, 2, 3, 4, 5]; "RD6_4_0_6")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 1, false, DONE_, &[]; "RD6_4_1_1")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 2, false, FOUND_, &[1]; "RD6_4_1_2")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 3, false, FOUND_, &[1, 2]; "RD6_4_1_3")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 4, false, FOUND_, &[1, 2, 3]; "RD6_4_1_4")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 5, false, FOUND_, &[1, 2, 3, 4]; "RD6_4_1_5")]
#[test_case(&RD6_FP, RD6_FT, 4, 1, 6, false, FOUND_, &[1, 2, 3, 4, 5]; "RD6_4_1_6")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 2, false, DONE_, &[]; "RD6_4_2_2")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 3, false, FOUND_, &[2]; "RD6_4_2_3")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 3, true, FOUND_, &[2]; "RD6_4_2_3_oneblock")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 4, false, FOUND_, &[2, 3]; "RD6_4_2_4")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 4, true, FOUND_, &[2, 3]; "RD6_4_2_4_oneblock")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 5, false, FOUND_, &[2, 3, 4]; "RD6_4_2_5")]
#[test_case(&RD6_FP, RD6_FT, 4, 2, 6, false, FOUND_, &[2, 3, 4, 5]; "RD6_4_2_6")]
#[test_case(&RD6_FP, RD6_FT, 4, 3, 3, false, DONE_, &[]; "RD6_4_3_3")]
#[test_case(&RD6_FP, RD6_FT, 4, 3, 4, false, FOUND_, &[3]; "RD6_4_3_4")]
#[test_case(&RD6_FP, RD6_FT, 4, 3, 5, false, FOUND_, &[3, 4]; "RD6_4_3_5")]
#[test_case(&RD6_FP, RD6_FT, 4, 3, 6, false, FOUND_, &[3, 4, 5]; "RD6_4_3_6")]
//
#[test_case(&RD7_FP, RD7_FT, 4, 0, 0, false, DONE_, &[]; "RD7_4_0_0")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 1, false, FOUND_, &[0]; "RD7_4_0_1")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD7_4_0_2")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD7_4_0_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD7_4_0_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3, 4]; "RD7_4_0_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 6, false, FOUND_, &[0, 1, 2, 3, 4, 5]; "RD7_4_0_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 7, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_0_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 7, true, DONE_, &[]; "RD7_4_0_7_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 8, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_0_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 9, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_0_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 0, 15, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_0_15")]
#[test_case(&RD7_FP, RD7_FT, 4, 1, 7, false, FOUND_, &[1, 2, 3, 4, 5, 6]; "RD7_4_1_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 3, false, FOUND_, &[2]; "RD7_4_2_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 4, false, FOUND_, &[2, 3]; "RD7_4_2_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 4, true, FOUND_, &[2, 3]; "RD7_4_2_4_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 5, false, FOUND_, &[2, 3, 4]; "RD7_4_2_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 6, false, FOUND_, &[2, 3, 4, 5]; "RD7_4_2_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 7, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 8, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 9, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 10, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_10")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 11, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_11")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 11, true, DONE_, &[]; "RD7_4_2_11_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 2, 12, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_2_12")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 3, false, DONE_, &[]; "RD7_4_3_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 4, false, FOUND_, &[3]; "RD7_4_3_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 4, true, FOUND_, &[3]; "RD7_4_3_4_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 5, false, FOUND_, &[3, 4]; "RD7_4_3_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 6, false, FOUND_, &[3, 4, 5]; "RD7_4_3_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 7, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 8, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 9, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 10, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_10")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 11, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_11")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 11, true, DONE_, &[]; "RD7_4_3_11_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 3, 12, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_3_12")]
#[test_case(&RD7_FP, RD7_FT, 4, 5, 5, false, DONE_, &[]; "RD7_4_5_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 5, 6, false, FOUND_, &[5]; "RD7_4_5_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 5, 7, false, FOUND_, &[5, 6]; "RD7_4_5_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 5, 8, false, FOUND_, &[5, 6]; "RD7_4_5_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 6, 6, false, DONE_, &[]; "RD7_4_6_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 6, 7, false, FOUND_, &[6]; "RD7_4_6_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 6, 8, false, FOUND_, &[6]; "RD7_4_6_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 7, 7, false, DONE_, &[]; "RD7_4_7_7")]
//
#[test_case(&RD16_FP, RD16_FT, 50, 0, 0, true, DONE_, &[]; "RD16_50_0_0_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 50, 0, 0, false, DONE_, &[]; "RD16_50_0_0")]
#[test_case(&RD16_FP, RD16_FT, 50, 1, 1, false, DONE_, &[]; "RD16_50_1_1")]
#[test_case(&RD16_FP, RD16_FT, 50, 0, 1, true, FOUND_, &[0]; "RD16_50_0_1")]
#[test_case(&RD16_FP, RD16_FT, 50, 1, 2, true, FOUND_, &[1]; "RD16_50_1_2")]
#[test_case(&RD16_FP, RD16_FT, 50, 0, 2, true, FOUND_, &[0, 1]; "RD16_50_0_2")]
#[test_case(&RD16_FP, RD16_FT, 50, 0, 4, true, FOUND_, &[0, 1, 2, 3]; "RD16_50_0_4")]
#[test_case(&RD16_FP, RD16_FT, 50, 1, 4, true, FOUND_, &[1, 2, 3]; "RD16_50_1_4")]
#[test_case(&RD16_FP, RD16_FT, 50, 2, 4, true, FOUND_, &[2, 3]; "RD16_50_2_4")]
#[test_case(&RD16_FP, RD16_FT, 50, 3, 4, true, FOUND_, &[3]; "RD16_50_3_4")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 0, false, DONE_, &[]; "RD16_2_0_0")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 1, false, FOUND_, &[0]; "RD16_2_0_1")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 2, false, FOUND_, &[0, 1]; "RD16_2_0_2")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD16_2_0_3")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD16_2_0_4")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3, 4]; "RD16_2_0_5")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 6, false, FOUND_, &[0, 1, 2, 3, 4, 5]; "RD16_2_0_6")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 7, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD16_2_0_7")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 7, true, DONE_, &[]; "RD16_2_0_7_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 8, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7]; "RD16_2_0_8")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 15, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]; "RD16_2_0_15")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 16, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]; "RD16_2_0_16")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 17, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]; "RD16_2_0_17")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 18, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]; "RD16_2_0_18")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 19, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]; "RD16_2_0_19")]
#[test_case(&RD16_FP, RD16_FT, 4, 0, 20, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]; "RD16_2_0_20")]
#[test_case(&RD16_FP, RD16_FT, 4, 15, 16, false, FOUND_, &[15]; "RD16_2_15_16")]
#[test_case(&RD16_FP, RD16_FT, 4, 15, 17, false, FOUND_, &[15]; "RD16_2_15_17")]
#[test_case(&RD16_FP, RD16_FT, 4, 16, 16, false, DONE_, &[]; "RD16_2_16_16")]
#[test_case(&RD16_FP, RD16_FT, 4, 1, 11, false, FOUND_, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]; "RD16_2_1_11")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 3, false, FOUND_, &[2]; "RD16_2_2_3")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 4, false, FOUND_, &[2, 3]; "RD16_2_2_4")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 4, true, FOUND_, &[2, 3]; "RD16_2_2_4_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 5, false, FOUND_, &[2, 3, 4]; "RD16_2_2_5")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 6, false, FOUND_, &[2, 3, 4, 5]; "RD16_2_2_6")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 7, false, FOUND_, &[2, 3, 4, 5, 6]; "RD16_2_2_7")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 8, false, FOUND_, &[2, 3, 4, 5, 6, 7]; "RD16_2_2_8")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 9, false, FOUND_, &[2, 3, 4, 5, 6, 7, 8]; "RD16_2_2_9")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 10, false, FOUND_, &[2, 3, 4, 5, 6, 7, 8, 9]; "RD16_2_2_10")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 11, false, FOUND_, &[2, 3, 4, 5, 6, 7, 8, 9, 10]; "RD16_2_2_11")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 11, true, DONE_, &[]; "RD16_2_2_11_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 2, 12, false, FOUND_, &[2, 3, 4, 5, 6, 7, 8, 9, 10, 11]; "RD16_2_2_12")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 3, false, DONE_, &[]; "RD16_2_3_3")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 4, false, FOUND_, &[3]; "RD16_2_3_4")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 4, true, FOUND_, &[3]; "RD16_2_3_4_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 5, false, FOUND_, &[3, 4]; "RD16_2_3_5")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 6, false, FOUND_, &[3, 4, 5]; "RD16_2_3_6")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 7, false, FOUND_, &[3, 4, 5, 6]; "RD16_2_3_7")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 8, false, FOUND_, &[3, 4, 5, 6, 7]; "RD16_2_3_8")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 9, false, FOUND_, &[3, 4, 5, 6, 7, 8]; "RD16_2_3_9")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 10, false, FOUND_, &[3, 4, 5, 6, 7, 8, 9]; "RD16_2_3_10")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 11, false, FOUND_, &[3, 4, 5, 6, 7, 8, 9, 10]; "RD16_2_3_11")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 11, true, DONE_, &[]; "RD16_2_3_11_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 3, 12, false, FOUND_, &[3, 4, 5, 6, 7, 8, 9, 10, 11]; "RD16_2_3_12")]
#[test_case(&RD16_FP, RD16_FT, 4, 99999998, 99999999, true, DONE_, &[]; "99999998_99999999_oneblock")]
#[test_case(&RD16_FP, RD16_FT, 4, 99999998, 99999999, false, DONE_, &[]; "99999998_99999999")]
fn test_read_data(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
    beg: FileOffset,
    end: FileOffset,
    oneblock: bool,
    result: ResultReadData_Test,
    expect_data: &[u8],
) {
    defn!("({}, {}, {}, {}, {}, {}, {:?})", path, filetype, blocksz, beg, end, oneblock, result);
    if result == DONE_ {
        assert!(expect_data.is_empty(), "bad test parameters");
    };
    let mut br1 = new_BlockReader(path, filetype, blocksz);
    let data: ReadData = match br1.read_data(beg, end, oneblock) {
        ResultReadData::Found(data) => {
            assert_eq!(result, FOUND_, "expected result to be {:?}", result);

            data
        }
        ResultReadData::Done => {
            assert_eq!(result, DONE_, "expected result to be {:?}", result);
            return;
        }
        ResultReadData::Err(err) => {
            panic!("unexpected error: {:?}", err);
        }
    };
    eprintln!("expect_data: {:?}", expect_data);

    let mut at: usize = 0;
    let a: usize = data.1;
    let b: usize = data.2;

    match data.0 {
        ReadDataParts::One(blockp) => {
            eprintln!("blockp[{}‥{}]: ", a, b);
            for c in (*blockp)[a..b].iter() {
                assert_eq!(c, &expect_data[at], "failed to match byte at index {}", at);
                at += 1;
            }
        }
        ReadDataParts::Two(blockp1, blockp2) => {
            eprintln!("blockp1[{}‥]: (len {})", a, (*blockp1)[a..].len());
            for (i, c) in (*blockp1)[a..]
                .iter()
                .enumerate()
            {
                assert_eq!(c, &expect_data[at], "failed to match byte at index {} in blockp1[{}]", at, i);
                at += 1;
            }
            eprintln!("blockp2[‥{}]: (len {})", b, (*blockp2)[..b].len());
            for (i, c) in (*blockp2)[..b]
                .iter()
                .enumerate()
            {
                assert_eq!(c, &expect_data[at], "failed to match byte at index {} in blockp2[{}]", at, i);
                at += 1;
            }
        }
        ReadDataParts::Many(blockps) => {
            for (i, blockp) in blockps.iter().enumerate() {
                for c in (*blockp).iter() {
                    let c_ = byte_to_char_noraw(*c);
                    eprintln!("blockps[{}] {:2} 0x{:02X} {:?}", i, at, c, c_);
                    at += 1;
                }
            }

            for (i, c) in expect_data.iter().enumerate() {
                let c_ = byte_to_char_noraw(*c);
                eprintln!("expect_data[{}] 0x{:02X} {:?}", i, c, c_);
            }

            at = 0;
            for (i, blockp) in blockps.iter().enumerate() {
                let a_ = if i == 0 { a } else { 0 };
                let b_ = if i == (*blockps).len() - 1 { b } else { (*blockp).len() };
                eprintln!("blockp[{}][{}‥{}]", i, a_, b_);
                for c in (*blockp)[a_..b_].iter() {
                    eprint!("  {:?} = expect_data[{}] ", c, at);
                    eprintln!("{:?}", c);
                    assert_eq!(c, &expect_data[at], "failed to match byte at index {} in blockp {}", at, i);
                    at += 1;
                }
            }
        }
    }
    assert_eq!(at, expect_data.len(), "failed to match all bytes, matched {}, expected {}", at, expect_data.len());
}

#[test_case(&RD0_FP, RD0_FT, 4, 2, 0, 1, false, DONE_, &[]; "RD0_4_2_0_0")]
//
#[test_case(&RD1_FP, RD1_FT, 4, 2, 0, 0, false, DONE_, &[]; "RD1_4_2_0_0")]
#[test_case(&RD1_FP, RD1_FT, 4, 2, 0, 1, false, FOUND_, &[0]; "RD1_4_2_0_1")]
#[test_case(&RD1_FP, RD1_FT, 4, 2, 0, 2, false, FOUND_, &[0]; "RD1_4_2_0_2")]
//
#[test_case(&RD2_FP, RD2_FT, 4, 2, 0, 0, false, DONE_, &[]; "RD2_4_2_0_0")]
#[test_case(&RD2_FP, RD2_FT, 4, 2, 0, 1, false, FOUND_, &[0]; "RD2_4_2_0_1")]
#[test_case(&RD2_FP, RD2_FT, 4, 2, 0, 2, false, FOUND_, &[0, 1]; "RD2_4_2_0_2")]
#[test_case(&RD2_FP, RD2_FT, 4, 2, 1, 1, false, DONE_, &[]; "RD2_4_2_1_1")]
#[test_case(&RD2_FP, RD2_FT, 4, 2, 1, 2, false, FOUND_, &[1]; "RD2_4_2_1_2")]
//
#[test_case(&RD3_FP, RD3_FT, 4, 4, 0, 0, false, DONE_, &[]; "RD3_4_4_0_0")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 0, 1, false, FOUND_, &[0]; "RD3_4_4_0_1")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 0, 2, false, FOUND_, &[0, 1]; "RD3_4_4_0_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD3_4_4_0_3")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 1, 1, false, DONE_, &[]; "RD3_4_4_1_1")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 1, 2, false, FOUND_, &[1]; "RD3_4_4_1_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 1, 3, false, FOUND_, &[1, 2]; "RD3_4_4_1_3")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 2, 2, false, DONE_, &[]; "RD3_4_4_2_2")]
#[test_case(&RD3_FP, RD3_FT, 4, 4, 2, 3, false, FOUND_, &[2]; "RD3_4_4_2_3")]
//
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 0, false, DONE_, &[]; "RD4_4_4_0_0")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 1, false, FOUND_, &[0]; "RD4_4_4_0_1")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 1, true, FOUND_, &[0]; "RD4_4_4_0_1_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 2, false, FOUND_, &[0, 1]; "RD4_4_4_0_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 2, true, FOUND_, &[0, 1]; "RD4_4_4_0_2_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 3, false, FOUND_, &[0, 1, 2]; "RD4_4_4_0_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD4_4_4_0_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 0, 5, false, FOUND_, &[0, 1, 2, 3]; "RD4_4_4_0_5")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 1, 1, false, DONE_, &[]; "RD4_4_4_1_1")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 1, 2, false, FOUND_, &[1]; "RD4_4_4_1_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 1, 3, false, FOUND_, &[1, 2]; "RD4_4_4_1_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 1, 4, false, FOUND_, &[1, 2, 3]; "RD4_4_4_1_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 2, false, DONE_, &[]; "RD4_4_4_2_2")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 3, false, FOUND_, &[2]; "RD4_4_4_2_3")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 3, true, FOUND_, &[2]; "RD4_4_4_2_3_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 4, false, FOUND_, &[2, 3]; "RD4_4_4_2_4")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 4, true, FOUND_, &[2, 3]; "RD4_4_4_2_4_oneblock")]
#[test_case(&RD4_FP, RD4_FT, 4, 4, 2, 5, false, FOUND_, &[2, 3]; "RD4_4_4_2_5")]
//
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 0, false, DONE_, &[]; "RD7_4_8_0_0")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 1, false, FOUND_, &[0]; "RD7_4_8_0_1")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 2, false, FOUND_, &[0, 1]; "RD7_4_8_0_2")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 3, false, FOUND_, &[0, 1, 2]; "RD7_4_8_0_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 4, false, FOUND_, &[0, 1, 2, 3]; "RD7_4_8_0_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 5, false, FOUND_, &[0, 1, 2, 3, 4]; "RD7_4_8_0_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 6, false, FOUND_, &[0, 1, 2, 3, 4, 5]; "RD7_4_8_0_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 7, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_8_0_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 7, true, DONE_, &[]; "RD7_4_8_0_7_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 8, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_8_0_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 9, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_8_0_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 0, 15, false, FOUND_, &[0, 1, 2, 3, 4, 5, 6]; "RD7_4_8_0_15")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 1, 7, false, FOUND_, &[1, 2, 3, 4, 5, 6]; "RD7_4_8_1_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 3, false, FOUND_, &[2]; "RD7_4_8_2_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 4, false, FOUND_, &[2, 3]; "RD7_4_8_2_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 4, true, FOUND_, &[2, 3]; "RD7_4_8_2_4_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 5, false, FOUND_, &[2, 3, 4]; "RD7_4_8_2_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 6, false, FOUND_, &[2, 3, 4, 5]; "RD7_4_8_2_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 7, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 8, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 9, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 10, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_10")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 11, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_11")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 11, true, DONE_, &[]; "RD7_4_8_2_11_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 2, 12, false, FOUND_, &[2, 3, 4, 5, 6]; "RD7_4_8_2_12")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 3, false, DONE_, &[]; "RD7_4_8_3_3")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 4, false, FOUND_, &[3]; "RD7_4_8_3_4")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 4, true, FOUND_, &[3]; "RD7_4_8_3_4_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 5, false, FOUND_, &[3, 4]; "RD7_4_8_3_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 6, false, FOUND_, &[3, 4, 5]; "RD7_4_8_3_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 7, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 8, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 9, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_9")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 10, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_10")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 11, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_11")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 11, true, DONE_, &[]; "RD7_4_8_3_11_oneblock")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 3, 12, false, FOUND_, &[3, 4, 5, 6]; "RD7_4_8_3_12")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 5, 5, false, DONE_, &[]; "RD7_4_8_5_5")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 5, 6, false, FOUND_, &[5]; "RD7_4_8_5_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 5, 7, false, FOUND_, &[5, 6]; "RD7_4_8_5_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 5, 8, false, FOUND_, &[5, 6]; "RD7_4_8_5_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 6, 6, false, DONE_, &[]; "RD7_4_8_6_6")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 6, 7, false, FOUND_, &[6]; "RD7_4_8_6_7")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 6, 8, false, FOUND_, &[6]; "RD7_4_8_6_8")]
#[test_case(&RD7_FP, RD7_FT, 4, 8, 7, 7, false, DONE_, &[]; "RD7_4_8_7_7")]
fn test_read_data_to_buffer(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
    capacity: usize,
    beg: FileOffset,
    end: FileOffset,
    oneblock: bool,
    result: ResultReadData_Test,
    expect_data: &[u8],
) {
    defn!("({}, {}, {}, {}, {},  {}, {}, {:?})", path, filetype, blocksz, capacity, beg, end, oneblock, result);
    if result == DONE_ {
        assert!(expect_data.is_empty(), "bad test parameters");
    };
    let mut br1 = new_BlockReader(path, filetype, blocksz);
    // TODO: how to make this vec creation more idiomatic?
    let mut buffer: Vec<u8> = Vec::with_capacity(capacity);
    for _ in 0..capacity {
        buffer.push(0)
    }
    let copyn = match br1.read_data_to_buffer(beg, end, oneblock, buffer.as_mut_slice()) {
        ResultReadDataToBuffer::Found(copyn) => {
            assert_eq!(result, FOUND_, "expected result to be {:?}", result);

            copyn
        }
        ResultReadDataToBuffer::Done => {
            assert_eq!(result, DONE_, "expected result to be {:?}", result);
            return;
        }
        ResultReadDataToBuffer::Err(err) => {
            panic!("unexpected error: {:?}", err);
        }
    };
    let mut at: usize = 0;
    eprintln!("expect_data: {:?}", expect_data);
    eprintln!("buffer:      {:?}", &buffer.as_slice()[..copyn]);
    eprintln!("buffer.len() {}, copyn {}", buffer.len(), copyn);
    for (i, c) in buffer
        .iter()
        .take(copyn)
        .enumerate()
    {
        let c_ = &expect_data[i];
        assert_eq!(c, c_, "failed to match byte at index {}, value {}", i, c_);
        at += 1;
    }
    assert_eq!(at, expect_data.len(), "failed to match all bytes, matched {}, expected {}", at, expect_data.len());
}

/// Test `BlockReader.mtime()`.
/// Only precisely compare returned `SystemTime` for the "temporary" files with
/// known `SystemTime`s. Otherwise, just compare that the year returned is the
/// current year (just don't run this test at 11:59:59 on New Year's Eve;
/// you should be having fun not running these tests!).
#[test_case(&NTF_LOG_EMPTY_FPATH, FILETYPE_UTF8, None)]
#[test_case(&NTF_UNKNOWN_EMPTY_FPATH, FILETYPE_UTF8, None)]
#[test_case(&NTF_1BYTE_FPATH, FILETYPE_UTF8, None)]
#[test_case(&NTF_3BYTE_FPATH, FILETYPE_UTF8, None)]
#[test_case(
    &NTF_GZ_EMPTY_FPATH,
    FILETYPE_UTF8_GZ,
    Some(*NTF_GZ_EMPTY_SYSTEMTIME)
)]
#[test_case(
    &NTF_GZ_1BYTE_FPATH,
    FILETYPE_UTF8_GZ,
    Some(*NTF_GZ_1BYTE_SYSTEMTIME)
)]
#[test_case(
    &NTF_GZ_8BYTE_FPATH,
    FILETYPE_UTF8_GZ,
    Some(*NTF_GZ_8BYTE_SYSTEMTIME)
)]
#[test_case(&NTF_XZ_1BYTE_FPATH, FILETYPE_UTF8_XZ, None)]
#[test_case(
    &NTF_TAR_1BYTE_FILEA_FPATH,
    FILETYPE_UTF8_TAR,
    Some(*NTF_TAR_1BYTE_FILEA_SYSTEMTIME)
)]
#[test_case(
    &NTF_TAR_8BYTE_FILEA_FPATH,
    FILETYPE_UTF8_TAR,
    Some(*NTF_TAR_8BYTE_FILEA_SYSTEMTIME)
)]
fn test_mtime(
    path: &FPath,
    filetype: FileType,
    mtime_expect: Option<SystemTime>,
) {
    let br1 = new_BlockReader(path, filetype, 0x100);
    let mtime_ = br1.mtime();
    match mtime_expect {
        Some(mt) => assert_eq!(mt, mtime_, "\nmtime expected != actual for path {:?}", path),
        None => {
            let year_expect = (*UTC_NOW).year();
            let year_actual = systemtime_year(&mtime_);
            assert_eq!(year_expect, year_actual, "\nyear expected != actual for path {:?}", path);
        }
    }
}

// -------------------------------------------------------------------------------------------------

//
#[test_case(&NTF_LOG_EMPTY_FPATH, FILETYPE_UTF8, 4, 0, 0; "LOG_0BYTE 4 0 0")]
#[test_case(&NTF_LOG_EMPTY_FPATH, FILETYPE_UTF8, 4, 1, 0 => panics; "LOG_0BYTE 4 1 panic")]
//
#[test_case(&NTF_1BYTE_FPATH, FILETYPE_UTF8, 4, 0, 1; "LOG_1BYTE 4 0 1")]
#[test_case(&NTF_1BYTE_FPATH, FILETYPE_UTF8, 4, 1, 0 => panics; "LOG_1BYTE 4 1 panic")]
//
#[test_case(&NTF_3BYTE_FPATH, FILETYPE_UTF8, 4, 0, 3; "LOG_3BYTE 4 0 3")]
#[test_case(&NTF_3BYTE_FPATH, FILETYPE_UTF8, 4, 1, 0 => panics; "LOG_3BYTE 4 1 panic")]
//
#[test_case(&NTF_5BYTE_FPATH, FILETYPE_UTF8, 4, 0, 4; "LOG_5BYTE 4 0 4")]
#[test_case(&NTF_5BYTE_FPATH, FILETYPE_UTF8, 4, 1, 1; "LOG_5BYTE 4 1 1")]
#[test_case(&NTF_5BYTE_FPATH, FILETYPE_UTF8, 4, 2, 0 => panics; "LOG_5BYTE 4 2 panic")]
//
#[test_case(&NTF_9BYTE_FPATH, FILETYPE_UTF8, 4, 0, 4; "LOG_9BYTE 4 0 4")]
#[test_case(&NTF_9BYTE_FPATH, FILETYPE_UTF8, 4, 1, 4; "LOG_9BYTE 4 1 4")]
#[test_case(&NTF_9BYTE_FPATH, FILETYPE_UTF8, 4, 2, 1; "LOG_9BYTE 4 2 1")]
#[test_case(&NTF_9BYTE_FPATH, FILETYPE_UTF8, 4, 3, 0 => panics; "LOG_9BYTE 4 3 panic")]
//
#[test_case(&NTF_GZ_EMPTY_FPATH, FILETYPE_UTF8_GZ, 4, 0, 0; "GZ_0BYTE 4 0 0")]
#[test_case(&NTF_GZ_EMPTY_FPATH, FILETYPE_UTF8_GZ, 4, 1, 0 => panics; "GZ_0BYTE 4 1 panic")]
//
#[test_case(&NTF_GZ_1BYTE_FPATH, FILETYPE_UTF8_GZ, 4, 0, 1; "GZ_1BYTE 4 0 1")]
#[test_case(&NTF_GZ_1BYTE_FPATH, FILETYPE_UTF8_GZ, 4, 1, 0 => panics; "GZ_1BYTE 4 1 panic")]
//
#[test_case(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, 0, 4; "GZ_8BYTE 4 0 4")]
#[test_case(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, 1, 4; "GZ_8BYTE 4 1 4")]
#[test_case(&NTF_GZ_8BYTE_FPATH, FILETYPE_UTF8_GZ, 4, 2, 0 => panics; "GZ_8BYTE 4 2 panic")]
//
#[test_case(&NTF_XZ_1BYTE_FPATH, FILETYPE_UTF8_XZ, 4, 0, 1; "XZ_1BYTE 4 0 1")]
#[test_case(&NTF_XZ_1BYTE_FPATH, FILETYPE_UTF8_XZ, 4, 1, 0 => panics; "XZ_1BYTE 4 1 panic")]
//
#[test_case(&NTF_TAR_1BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 0, 1; "TAR_1BYTE 4 0 1")]
#[test_case(&NTF_TAR_1BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 1, 0 => panics; "TAR_1BYTE 4 1 panic")]
//
#[test_case(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 0, 4; "TAR_8BYTE 4 0 4")]
#[test_case(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 1, 4; "TAR_8BYTE 4 1 4")]
#[test_case(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 2, 0 => panics; "TAR_8BYTE 4 2 panic")]
#[test_case(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 3, 0 => panics; "TAR_8BYTE 4 3 panic")]
#[test_case(&NTF_TAR_8BYTE_FILEA_FPATH, FILETYPE_UTF8_TAR, 4, 4, 0 => panics; "TAR_8BYTE 4 4 panic")]
fn test_blocksz_at_blockoffset(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
    blockoffset_input: BlockOffset,
    blocksz_expect: BlockSz,
) {
    let br1 = new_BlockReader(path, filetype, blocksz);
    let blocksz_actual: BlockSz = br1.blocksz_at_blockoffset(&blockoffset_input);
    assert_eq!(
        blocksz_expect, blocksz_actual,
        "BlockSz expect {}, BlockSz actual {} for blockoffset {}",
        blocksz_expect, blocksz_actual, blockoffset_input
    );
}

#[test]
fn test_count_blocks() {
    defñ!();
    assert_eq!(1, BlockReader::count_blocks(1, 1));
    assert_eq!(2, BlockReader::count_blocks(2, 1));
    assert_eq!(3, BlockReader::count_blocks(3, 1));
    assert_eq!(4, BlockReader::count_blocks(4, 1));
    assert_eq!(1, BlockReader::count_blocks(1, 2));
    assert_eq!(1, BlockReader::count_blocks(2, 2));
    assert_eq!(2, BlockReader::count_blocks(3, 2));
    assert_eq!(2, BlockReader::count_blocks(4, 2));
    assert_eq!(3, BlockReader::count_blocks(5, 2));
    assert_eq!(1, BlockReader::count_blocks(1, 3));
    assert_eq!(1, BlockReader::count_blocks(2, 3));
    assert_eq!(1, BlockReader::count_blocks(3, 3));
    assert_eq!(2, BlockReader::count_blocks(4, 3));
    assert_eq!(1, BlockReader::count_blocks(1, 4));
    assert_eq!(1, BlockReader::count_blocks(4, 4));
    assert_eq!(2, BlockReader::count_blocks(5, 4));
    assert_eq!(1, BlockReader::count_blocks(4, 5));
    assert_eq!(1, BlockReader::count_blocks(5, 5));
    assert_eq!(2, BlockReader::count_blocks(6, 5));
    assert_eq!(2, BlockReader::count_blocks(10, 5));
    assert_eq!(3, BlockReader::count_blocks(11, 5));
    assert_eq!(3, BlockReader::count_blocks(15, 5));
    assert_eq!(4, BlockReader::count_blocks(16, 5));
}

/// quick self-test
#[test]
fn test_file_offset_at_block_offset() {
    defñ!();
    assert_eq!(0, BlockReader::file_offset_at_block_offset(0, 1));
    assert_eq!(0, BlockReader::file_offset_at_block_offset(0, 2));
    assert_eq!(0, BlockReader::file_offset_at_block_offset(0, 4));
    assert_eq!(1, BlockReader::file_offset_at_block_offset(1, 1));
    assert_eq!(2, BlockReader::file_offset_at_block_offset(1, 2));
    assert_eq!(4, BlockReader::file_offset_at_block_offset(1, 4));
    assert_eq!(2, BlockReader::file_offset_at_block_offset(2, 1));
    assert_eq!(4, BlockReader::file_offset_at_block_offset(2, 2));
    assert_eq!(8, BlockReader::file_offset_at_block_offset(2, 4));
    assert_eq!(3, BlockReader::file_offset_at_block_offset(3, 1));
    assert_eq!(6, BlockReader::file_offset_at_block_offset(3, 2));
    assert_eq!(12, BlockReader::file_offset_at_block_offset(3, 4));
    assert_eq!(4, BlockReader::file_offset_at_block_offset(4, 1));
    assert_eq!(8, BlockReader::file_offset_at_block_offset(4, 2));
    assert_eq!(16, BlockReader::file_offset_at_block_offset(4, 4));
    assert_eq!(5, BlockReader::file_offset_at_block_offset(5, 1));
    assert_eq!(10, BlockReader::file_offset_at_block_offset(5, 2));
    assert_eq!(20, BlockReader::file_offset_at_block_offset(5, 4));
    assert_eq!(8, BlockReader::file_offset_at_block_offset(8, 1));
    assert_eq!(16, BlockReader::file_offset_at_block_offset(8, 2));
    assert_eq!(32, BlockReader::file_offset_at_block_offset(8, 4));
}

/// quick self-test
#[test]
fn test_block_offset_at_file_offset() {
    defñ!();
    assert_eq!(0, BlockReader::block_offset_at_file_offset(0, 1));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(1, 1));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(2, 1));
    assert_eq!(3, BlockReader::block_offset_at_file_offset(3, 1));
    assert_eq!(4, BlockReader::block_offset_at_file_offset(4, 1));
    assert_eq!(5, BlockReader::block_offset_at_file_offset(5, 1));
    assert_eq!(8, BlockReader::block_offset_at_file_offset(8, 1));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(0, 2));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(1, 2));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(2, 2));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(3, 2));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(4, 2));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(5, 2));
    assert_eq!(4, BlockReader::block_offset_at_file_offset(8, 2));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(0, 3));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(1, 3));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(2, 3));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(3, 3));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(4, 3));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(6, 3));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(7, 3));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(8, 3));
    assert_eq!(3, BlockReader::block_offset_at_file_offset(9, 3));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(0, 4));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(1, 4));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(2, 4));
    assert_eq!(0, BlockReader::block_offset_at_file_offset(3, 4));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(4, 4));
    assert_eq!(1, BlockReader::block_offset_at_file_offset(5, 4));
    assert_eq!(2, BlockReader::block_offset_at_file_offset(8, 4));
}

/// quick self-test
#[test]
fn test_block_index_at_file_offset() {
    defñ!();
    assert_eq!(0, BlockReader::block_index_at_file_offset(0, 1));
    assert_eq!(0, BlockReader::block_index_at_file_offset(1, 1));
    assert_eq!(0, BlockReader::block_index_at_file_offset(2, 1));
    assert_eq!(0, BlockReader::block_index_at_file_offset(3, 1));
    assert_eq!(0, BlockReader::block_index_at_file_offset(0, 2));
    assert_eq!(1, BlockReader::block_index_at_file_offset(1, 2));
    assert_eq!(0, BlockReader::block_index_at_file_offset(2, 2));
    assert_eq!(1, BlockReader::block_index_at_file_offset(3, 2));
    assert_eq!(0, BlockReader::block_index_at_file_offset(0, 3));
    assert_eq!(1, BlockReader::block_index_at_file_offset(1, 3));
    assert_eq!(2, BlockReader::block_index_at_file_offset(2, 3));
    assert_eq!(0, BlockReader::block_index_at_file_offset(3, 3));
    assert_eq!(1, BlockReader::block_index_at_file_offset(4, 3));
    assert_eq!(2, BlockReader::block_index_at_file_offset(5, 3));
    assert_eq!(0, BlockReader::block_index_at_file_offset(6, 3));
    assert_eq!(1, BlockReader::block_index_at_file_offset(7, 3));
}

/// quick self-test
#[test]
fn test_file_offset_at_block_offset_index() {
    defñ!();
    assert_eq!(0, BlockReader::file_offset_at_block_offset_index(0, 1, 0));
    assert_eq!(1, BlockReader::file_offset_at_block_offset_index(1, 1, 0));
    assert_eq!(2, BlockReader::file_offset_at_block_offset_index(2, 1, 0));
    assert_eq!(3, BlockReader::file_offset_at_block_offset_index(3, 1, 0));
    assert_eq!(4, BlockReader::file_offset_at_block_offset_index(4, 1, 0));
    assert_eq!(0, BlockReader::file_offset_at_block_offset_index(0, 2, 0));
    assert_eq!(2, BlockReader::file_offset_at_block_offset_index(1, 2, 0));
    assert_eq!(4, BlockReader::file_offset_at_block_offset_index(2, 2, 0));
    assert_eq!(6, BlockReader::file_offset_at_block_offset_index(3, 2, 0));
    assert_eq!(8, BlockReader::file_offset_at_block_offset_index(4, 2, 0));
    assert_eq!(0, BlockReader::file_offset_at_block_offset_index(0, 3, 0));
    assert_eq!(3, BlockReader::file_offset_at_block_offset_index(1, 3, 0));
    assert_eq!(6, BlockReader::file_offset_at_block_offset_index(2, 3, 0));
    assert_eq!(9, BlockReader::file_offset_at_block_offset_index(3, 3, 0));
    assert_eq!(12, BlockReader::file_offset_at_block_offset_index(4, 3, 0));
    assert_eq!(0, BlockReader::file_offset_at_block_offset_index(0, 4, 0));
    assert_eq!(4, BlockReader::file_offset_at_block_offset_index(1, 4, 0));
    assert_eq!(8, BlockReader::file_offset_at_block_offset_index(2, 4, 0));
    assert_eq!(12, BlockReader::file_offset_at_block_offset_index(3, 4, 0));
    assert_eq!(16, BlockReader::file_offset_at_block_offset_index(4, 4, 0));

    assert_eq!(1, BlockReader::file_offset_at_block_offset_index(0, 2, 1));
    assert_eq!(3, BlockReader::file_offset_at_block_offset_index(1, 2, 1));
    assert_eq!(5, BlockReader::file_offset_at_block_offset_index(2, 2, 1));
    assert_eq!(7, BlockReader::file_offset_at_block_offset_index(3, 2, 1));
    assert_eq!(9, BlockReader::file_offset_at_block_offset_index(4, 2, 1));
    assert_eq!(1, BlockReader::file_offset_at_block_offset_index(0, 3, 1));
    assert_eq!(4, BlockReader::file_offset_at_block_offset_index(1, 3, 1));
    assert_eq!(7, BlockReader::file_offset_at_block_offset_index(2, 3, 1));
    assert_eq!(10, BlockReader::file_offset_at_block_offset_index(3, 3, 1));
    assert_eq!(13, BlockReader::file_offset_at_block_offset_index(4, 3, 1));
    assert_eq!(1, BlockReader::file_offset_at_block_offset_index(0, 4, 1));
    assert_eq!(5, BlockReader::file_offset_at_block_offset_index(1, 4, 1));
    assert_eq!(9, BlockReader::file_offset_at_block_offset_index(2, 4, 1));
    assert_eq!(13, BlockReader::file_offset_at_block_offset_index(3, 4, 1));
    assert_eq!(17, BlockReader::file_offset_at_block_offset_index(4, 4, 1));
}

/// test `BlockReader::summary` before doing any processing
#[test_case(&NTF_LOG_EMPTY_FPATH, FILETYPE_UTF8, 4)]
#[test_case(&NTF_1BYTE_FPATH, FILETYPE_UTF8, 4)]
fn test_BlockReader_summary_empty(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
) {
    let blockreader = new_BlockReader(path, filetype, blocksz);
    _ = blockreader.summary();
}

#[test_case(
    &NTF_LOG_EMPTY_FPATH,
    FILETYPE_UTF8,
    4,
    0,
    0,
    0,
    0,
    4,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0
)]
#[test_case(
    &NTF_1BYTE_FPATH,
    FILETYPE_UTF8,
    4,
    0,
    1,
    0,
    1,
    4,
    1,
    1,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0
)]
#[test_case(
    &NTF_SYSLINE_2_PATH,
    FILETYPE_UTF8,
    4,
    88,
    90,
    22,
    23,
    4,
    90,
    90,
    0,
    22,
    22,
    0,
    22,
    22,
    4,
    19,
    0
)]
/// test `BlockReader.Summary()`
// TODO: [2024/03/10] copy design of similar function
//       `fixedstructreader_tests.rs:test_FixedStructReader_summary`
fn test_SummaryBlockReader(
    path: &FPath,
    filetype: FileType,
    blocksz: BlockSz,
    blockreader_bytes: Count,
    blockreader_bytes_total: FileSz,
    blockreader_blocks: Count,
    blockreader_blocks_total: Count,
    blockreader_blocksz: BlockSz,
    blockreader_filesz: FileSz,
    blockreader_filesz_actual: FileSz,
    blockreader_read_block_lru_cache_hit: Count,
    blockreader_read_block_lru_cache_miss: Count,
    blockreader_read_block_lru_cache_put: Count,
    blockreader_read_blocks_hit: Count,
    blockreader_read_blocks_miss: Count,
    blockreader_read_blocks_put: Count,
    blockreader_blocks_highest: usize,
    blockreader_blocks_dropped_ok: Count,
    blockreader_blocks_dropped_err: Count,
) {
    summary_stats_enable();

    let mut blockreader = new_BlockReader(path, filetype, blocksz);
    for bo in 0..blockreader.blockoffset_last() {
        match blockreader.read_block(bo) {
            ResultFindReadBlock::Found(_block) => {
                // do nothing
            }
            ResultFindReadBlock::Done => {
                panic!("read_block({}) failed: Done was unexpected", bo);
            }
            ResultFindReadBlock::Err(e) => {
                panic!("read_block({}) failed: {}", bo, e);
            }
        }
        if bo > 2 {
            blockreader.drop_block(bo - 2);
        }
    }

    let summary: SummaryBlockReader = blockreader.summary();
    eprintln!("summary: {:?}", summary);
    assert_eq!(blockreader_bytes, summary.blockreader_bytes, "blockreader_bytes 1");
    assert_eq!(blockreader_bytes_total, summary.blockreader_bytes_total, "blockreader_bytes_total 2");
    assert_eq!(blockreader_blocks, summary.blockreader_blocks, "blockreader_blocks 3");
    assert_eq!(blockreader_blocks_total, summary.blockreader_blocks_total, "blockreader_blocks_total 4");
    assert_eq!(blockreader_blocksz, summary.blockreader_blocksz, "blockreader_blocksz 5");
    assert_eq!(blockreader_filesz, summary.blockreader_filesz, "blockreader_filesz 6");
    assert_eq!(blockreader_filesz_actual, summary.blockreader_filesz_actual, "blockreader_filesz_actual 7");
    assert_eq!(
        blockreader_read_block_lru_cache_hit, summary.blockreader_read_block_lru_cache_hit,
        "blockreader_read_block_lru_cache_hit 8"
    );
    assert_eq!(
        blockreader_read_block_lru_cache_miss, summary.blockreader_read_block_lru_cache_miss,
        "blockreader_read_block_lru_cache_miss 9"
    );
    assert_eq!(
        blockreader_read_block_lru_cache_put, summary.blockreader_read_block_lru_cache_put,
        "blockreader_read_block_lru_cache_put 10"
    );
    assert_eq!(blockreader_read_blocks_hit, summary.blockreader_read_blocks_hit, "blockreader_read_blocks_hit 11");
    assert_eq!(blockreader_read_blocks_miss, summary.blockreader_read_blocks_miss, "blockreader_read_blocks_miss 12");
    assert_eq!(blockreader_read_blocks_put, summary.blockreader_read_blocks_put, "blockreader_read_blocks_put 13");
    assert_eq!(blockreader_blocks_highest, summary.blockreader_blocks_highest, "blockreader_blocks_highest 14");
    assert_eq!(
        blockreader_blocks_dropped_ok, summary.blockreader_blocks_dropped_ok,
        "blockreader_blocks_dropped_ok 15"
    );
    assert_eq!(
        blockreader_blocks_dropped_err, summary.blockreader_blocks_dropped_err,
        "blockreader_blocks_dropped_err 16"
    );
}
