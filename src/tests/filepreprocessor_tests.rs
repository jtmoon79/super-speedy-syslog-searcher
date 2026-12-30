// src/tests/filepreprocessor_tests.rs

//! tests for `filepreprocessor.rs` functions

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::fs::copy;
use std::io::Write;
use std::sync::LazyLock;

#[allow(unused_imports)]
use ::filepath::FilePath; // provide `path` function on `File`
use ::si_trace_print::{
    defn,
    defo,
    defx,
    defñ,
};
use ::test_case::test_case;

use crate::common::{
    AulDetection,
    AulStorageType,
    BOM_UTF8,
    BOM_UTF16BE,
    BOM_UTF16LE,
    BOM_UTF32BE,
    BOM_UTF32LE,
    FPath,
    FileType,
    FileTypeArchive,
    FileTypeFixedStruct,
    FileTypeTextEncoding,
    OdlSubType,
    SUBPATH_SEP,
};
use crate::debug::helpers::{
    NamedTempFile,
    create_files_and_tmpdir,
    create_temp_dir,
    ntf_fpath,
};
use crate::readers::filepreprocessor::{
    FileTypeArchiveMultiple,
    PathToFiletypeResult,
    ProcessPathResult,
    ProcessPathResults,
    copy_process_path_result_canonicalize_path,
    detect_filetype_text_encoding,
    fpath_to_filetype,
    process_path,
    process_path_tar,
};
use crate::readers::helpers::{
    fpath_to_path,
    path_to_fpath,
};
use crate::tests::common::{
    FILETYPE_EVTX,
    FILETYPE_EVTX_GZ,
    FILETYPE_EVTX_LZ4,
    FILETYPE_EVTX_XZ,
    FILETYPE_JOURNAL,
    FILETYPE_JOURNAL_GZ,
    FILETYPE_JOURNAL_LZ4,
    FILETYPE_JOURNAL_XZ,
    FILETYPE_UTF8,
    FILETYPE_UTF8_GZ,
    FILETYPE_UTF8_XZ,
    NTF_GZ_EMPTY,
    NTF_GZ_EMPTY_FPATH,
    NTF_LOG_EMPTY,
    NTF_LOG_EMPTY_FILETYPE,
    NTF_LOG_EMPTY_FPATH,
    NTF_TAR_1BYTE,
    NTF_TAR_1BYTE_FILEA_FILETYPE,
    NTF_TAR_1BYTE_FILEA_FPATH,
    NTF_TAR_8BYTE_FILEA_FILETYPE,
    NTF_TAR_8BYTE_FILEA_FPATH,
    NTF_TAR_8BYTE_FPATH,
    NTF_TAR_AB_FILEA_FILETYPE,
    NTF_TAR_AB_FILEA_FPATH,
    NTF_TAR_AB_FILEB_FILETYPE,
    NTF_TAR_AB_FILEB_FPATH,
    NTF_TAR_AB_FPATH,
    NTF_TAR_ABCDEFGHI,
    NTF_TAR_ABCDEFGHI_FILEA_FILETYPE,
    NTF_TAR_ABCDEFGHI_FILEA_FPATH,
    NTF_TAR_ABCDEFGHI_FILEB_FILETYPE,
    NTF_TAR_ABCDEFGHI_FILEB_FPATH,
    NTF_TAR_ABCDEFGHI_FILEC_FILETYPE,
    NTF_TAR_ABCDEFGHI_FILEC_FPATH,
    NTF_TAR_ABCDEFGHI_FILED_FILETYPE,
    NTF_TAR_ABCDEFGHI_FILED_FPATH,
    NTF_TAR_ABCDEFGHI_FILEE_FPATH,
    NTF_TAR_ABCDEFGHI_FILEF_FPATH,
    NTF_TAR_ABCDEFGHI_FILEG_FPATH,
    NTF_TAR_ABCDEFGHI_FILEH_FPATH,
    NTF_TAR_ABCDEFGHI_FILEI_FILETYPE,
    NTF_TAR_ABCDEFGHI_FILEI_FPATH,
    NTF_TAR_ABCDEFGHI_FPATH,
    NTF_TGZ_8BYTE,
    NTF_TGZ_8BYTE_FPATH,
    encode_utf16be,
    encode_utf16le,
    encode_utf32be,
    encode_utf32le,
};

const TEXT_ASCII: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ .,;:'\"!?@#$%^&*()_+-=~`<>\n";
const TEXT_ASCII_BYTES: &[u8] = TEXT_ASCII.as_bytes();

pub static TEXT_UTF8_BOM_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| [
    BOM_UTF8.as_slice(),
    TEXT_ASCII_BYTES
]
.concat());
pub static TEXT_UTF16BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16be(TEXT_ASCII));
pub static TEXT_UTF16BE_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| TEXT_UTF16BE_STRING
    .as_bytes()
    .to_vec());
pub static TEXT_UTF16BE_BOM_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| [
    BOM_UTF16BE.as_slice(),
    TEXT_UTF16BE_BYTES.as_slice()
]
.concat());
pub static TEXT_UTF16LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf16le(TEXT_ASCII));
pub static TEXT_UTF16LE_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| TEXT_UTF16LE_STRING
    .as_bytes()
    .to_vec());
pub static TEXT_UTF16LE_BOM_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| [
    BOM_UTF16LE.as_slice(),
    TEXT_UTF16LE_BYTES.as_slice()
]
.concat());
pub static TEXT_UTF32BE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32be(TEXT_ASCII));
pub static TEXT_UTF32BE_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| TEXT_UTF32BE_STRING
    .as_bytes()
    .to_vec());
pub static TEXT_UTF32BE_BOM_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| [
    BOM_UTF32BE.as_slice(),
    TEXT_UTF32BE_BYTES.as_slice()
]
.concat());
pub static TEXT_UTF32LE_STRING: LazyLock<String> = LazyLock::new(|| encode_utf32le(TEXT_ASCII));
pub static TEXT_UTF32LE_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| TEXT_UTF32LE_STRING
    .as_bytes()
    .to_vec());
pub static TEXT_UTF32LE_BOM_BYTES: LazyLock<Vec<u8>> = LazyLock::new(|| [
    BOM_UTF32LE.as_slice(),
    TEXT_UTF32LE_BYTES.as_slice()
]
.concat());

#[test_case(&TEXT_ASCII_BYTES, Some(FileTypeTextEncoding::Utf8Ascii))]
#[test_case(&TEXT_UTF8_BOM_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf8BOM))]
#[test_case(&TEXT_UTF16BE_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf16be))]
#[test_case(&TEXT_UTF16BE_BOM_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf16beBOM))]
#[test_case(&TEXT_UTF16LE_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf16le))]
#[test_case(&TEXT_UTF16LE_BOM_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf16leBOM))]
#[test_case(&TEXT_UTF32BE_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf32be))]
#[test_case(&TEXT_UTF32BE_BOM_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf32beBOM))]
#[test_case(&TEXT_UTF32LE_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf32le))]
#[test_case(&TEXT_UTF32LE_BOM_BYTES.as_slice(), Some(FileTypeTextEncoding::Utf32leBOM))]
fn test_detect_filetype_text_encoding(
    data: &[u8],
    expected: Option<FileTypeTextEncoding>,
) {
    let result = detect_filetype_text_encoding(data);
    assert_eq!(result, expected);
}

// FileType consts
const FTTN8: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Text {
    archival_type: FileTypeArchive::Normal,
    encoding_type: FileTypeTextEncoding::Utf8Ascii,
});
const FTTB8: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Text {
    archival_type: FileTypeArchive::Bz2,
    encoding_type: FileTypeTextEncoding::Utf8Ascii,
});
const FTTGZ8: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Text {
    archival_type: FileTypeArchive::Gz,
    encoding_type: FileTypeTextEncoding::Utf8Ascii,
});
const FTTXZ8: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Text {
    archival_type: FileTypeArchive::Xz,
    encoding_type: FileTypeTextEncoding::Utf8Ascii,
});
// Asl
const FTASL: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Asl {
    archival_type: FileTypeArchive::Normal,
});
const FTASLBZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Asl {
    archival_type: FileTypeArchive::Bz2,
});
const FTASLGZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Asl {
    archival_type: FileTypeArchive::Gz,
});
const FTASLLZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Asl {
    archival_type: FileTypeArchive::Lz4,
});
const FTASLXZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Asl {
    archival_type: FileTypeArchive::Xz,
});
// Etl
const FTETL: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Etl {
    archival_type: FileTypeArchive::Normal,
});
const FTETLBZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Etl {
    archival_type: FileTypeArchive::Bz2,
});
const FTETLGZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Etl {
    archival_type: FileTypeArchive::Gz,
});
const FTETLLZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Etl {
    archival_type: FileTypeArchive::Lz4,
});
const FTETLXZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Etl {
    archival_type: FileTypeArchive::Xz,
});
// Evtx
const FTEVTXN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Evtx {
    archival_type: FileTypeArchive::Normal,
});
const FTEVTXB: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Evtx {
    archival_type: FileTypeArchive::Bz2,
});
const FTEVTXG: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Evtx {
    archival_type: FileTypeArchive::Gz,
});
const FTEVTXL4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Evtx {
    archival_type: FileTypeArchive::Lz4,
});
const FTEVTXX: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Evtx {
    archival_type: FileTypeArchive::Xz,
});
const FTJOURNALN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Journal {
    archival_type: FileTypeArchive::Normal,
});
const FTJOURNALB: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Journal {
    archival_type: FileTypeArchive::Bz2,
});
const FTJOURNALG: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Journal {
    archival_type: FileTypeArchive::Gz,
});
const FTJOURNALL4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Journal {
    archival_type: FileTypeArchive::Lz4,
});
const FTJOURNALX: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Journal {
    archival_type: FileTypeArchive::Xz,
});
const FTUNPARSABLE: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Unparsable);
const FTZIP: PathToFiletypeResult =
    PathToFiletypeResult::Archive(FileTypeArchiveMultiple::Zip, FileTypeArchive::Normal);
//
// ODL
//
const FTAODL: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Normal,
    odl_sub_type: OdlSubType::Aodl,
});
const FTODL: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Normal,
    odl_sub_type: OdlSubType::Odl,
});
const FTODLGZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Normal,
    odl_sub_type: OdlSubType::Odlgz,
});
const FTODLSENT: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Normal,
    odl_sub_type: OdlSubType::Odlsent,
});
// .odl.bz2
const FTAODL_BZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Bz2,
    odl_sub_type: OdlSubType::Aodl,
});
const FTODL_BZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Bz2,
    odl_sub_type: OdlSubType::Odl,
});
const FTODLGZ_BZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Bz2,
    odl_sub_type: OdlSubType::Odlgz,
});
const FTODLSENT_BZ2: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Bz2,
    odl_sub_type: OdlSubType::Odlsent,
});
// .odl.gz
const FTAODL_GZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Gz,
    odl_sub_type: OdlSubType::Aodl,
});
const FTODL_GZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Gz,
    odl_sub_type: OdlSubType::Odl,
});
const FTODLGZ_GZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Gz,
    odl_sub_type: OdlSubType::Odlgz,
});
const FTODLSENT_GZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Gz,
    odl_sub_type: OdlSubType::Odlsent,
});
// .old.lz4
const FTAODL_LZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Lz4,
    odl_sub_type: OdlSubType::Aodl,
});
const FTODL_LZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Lz4,
    odl_sub_type: OdlSubType::Odl,
});
const FTODLGZ_LZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Lz4,
    odl_sub_type: OdlSubType::Odlgz,
});
const FTODLSENT_LZ4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Lz4,
    odl_sub_type: OdlSubType::Odlsent,
});
// .old.xz
const FTAODL_XZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Xz,
    odl_sub_type: OdlSubType::Aodl,
});
const FTODL_XZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Xz,
    odl_sub_type: OdlSubType::Odl,
});
const FTODLGZ_XZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Xz,
    odl_sub_type: OdlSubType::Odlgz,
});
const FTODLSENT_XZ: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::Odl {
    archival_type: FileTypeArchive::Xz,
    odl_sub_type: OdlSubType::Odlsent,
});
// PathToFiletypeResult::Archive consts
const AMTARN: PathToFiletypeResult =
    PathToFiletypeResult::Archive(FileTypeArchiveMultiple::Tar, FileTypeArchive::Normal);
const AMTARB: PathToFiletypeResult = PathToFiletypeResult::Archive(FileTypeArchiveMultiple::Tar, FileTypeArchive::Bz2);
const AMTARG: PathToFiletypeResult = PathToFiletypeResult::Archive(FileTypeArchiveMultiple::Tar, FileTypeArchive::Gz);
const AMTARX: PathToFiletypeResult = PathToFiletypeResult::Archive(FileTypeArchiveMultiple::Tar, FileTypeArchive::Xz);
// FileType::FixedStruct consts
const FTACCTN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Acct,
});
const FTACCTV3N: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::AcctV3,
});
const FTACCTV3B: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Bz2,
    fixedstruct_type: FileTypeFixedStruct::AcctV3,
});
const FTACCTV3G: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Gz,
    fixedstruct_type: FileTypeFixedStruct::AcctV3,
});
const FTACCTV3X: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Xz,
    fixedstruct_type: FileTypeFixedStruct::AcctV3,
});
const FTLASTLOGN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Lastlog,
});
const FTLASTLOGG: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Gz,
    fixedstruct_type: FileTypeFixedStruct::Lastlog,
});
const FTLASTLOG_X: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Xz,
    fixedstruct_type: FileTypeFixedStruct::Lastlog,
});
const FTLASTLOGXN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Lastlogx,
});
const FTFAILEDLOGINN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::FailedLogin,
});
const FTUTXLASTLOGINN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::UtxLastLogin,
});
const FTUTXLASTLOGING: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Gz,
    fixedstruct_type: FileTypeFixedStruct::UtxLastLogin,
});
const FTUTMPN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Utmp,
});
const FTUTMP_X: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Xz,
    fixedstruct_type: FileTypeFixedStruct::Utmp,
});
const FTUTMPG: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Gz,
    fixedstruct_type: FileTypeFixedStruct::Utmp,
});
const FTUTMPL4: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Lz4,
    fixedstruct_type: FileTypeFixedStruct::Utmp,
});
const FTUTMPXN: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Normal,
    fixedstruct_type: FileTypeFixedStruct::Utmpx,
});
const FTUTMPXG: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Gz,
    fixedstruct_type: FileTypeFixedStruct::Utmpx,
});
const FTUTMPXX: PathToFiletypeResult = PathToFiletypeResult::Filetype(FileType::FixedStruct {
    archival_type: FileTypeArchive::Xz,
    fixedstruct_type: FileTypeFixedStruct::Utmpx,
});

// TEXT
#[test_case("log", FTTN8, true, true)]
#[test_case("LOG", FTTN8, true, true; "LOG ALLCAPS")]
#[test_case("log.log", FTTN8, true, true)]
#[test_case("log_media", FTTN8, true, true)]
#[test_case("log_media", FTTN8, false, true)]
#[test_case("log_log", FTTN8, true, true; "log us log true")]
#[test_case("log_log", FTTN8, false, true; "log us log false")]
#[test_case("media_log", FTTN8, true, true)]
#[test_case("media_log", FTTN8, false, true)]
#[test_case("MY_LOG", FTTN8, true, true)]
#[test_case("media.log.old", FTTN8, true, true)]
#[test_case("messages", FTTN8, true, true)]
#[test_case("MESSAGES", FTTN8, true, true; "MESSAGES ALLCAPS")]
#[test_case("pagefile.sys", FTTN8, true, true)]
#[test_case("syslog", FTTN8, true, true)]
#[test_case("syslog~", FTTN8, true, true; "syslog_tilde")]
#[test_case("syslog-", FTTN8, true, true; "syslog_dash")]
#[test_case("syslog.3", FTTN8, true, true)]
#[test_case(
    "syslog.3.20240101",
    FTTN8,
    true,
    true
)]
#[test_case("somefile", FTTN8, true, true)]
#[test_case("SOMEFILE", FTTN8, true, true; "SOMEFILE ALLCAPS")]
#[test_case("output.txt", FTTN8, true, true)]
#[test_case(
    "cloud-init.log.out",
    FTTN8,
    true,
    true
)]
#[test_case(
    "cloud-init.out.log",
    FTTN8,
    true,
    true
)]
#[test_case(
    "cloud-init-output.log",
    FTTN8,
    true,
    true
)]
#[test_case(
    "droplet-agent.update.log",
    FTTN8,
    true,
    true
)]
#[test_case("kern.log", FTTN8, true, true)]
#[test_case("KERN.LOG", FTTN8, true, true; "KERN.LOG ALLCAPS")]
#[test_case("kern.log.1", FTTN8, true, true)]
#[test_case("kern.log.2", FTTN8, true, true)]
#[test_case("kern.log.2~", FTTN8, true, true; "kern.log.2_tilde")]
#[test_case(
    "rhsm.log-20230422",
    FTTN8,
    true,
    true
)]
#[test_case("aptitude.4", FTTN8, true, true)]
#[test_case("aptitude.~", FTTN8, true, true; "aptitude_tilde")]
#[test_case(
    "systemsetup-server-info.log.208",
    FTTN8,
    true,
    true
)]
#[test_case("a.log", FTTN8, true, true)]
#[test_case("log.a", FTTN8, true, true)]
#[test_case("LOG.B", FTTN8, true, true)]
#[test_case("log.1", FTTN8, true, true)]
#[test_case("log.2", FTTN8, true, true)]
#[test_case("HOSTNAME.log", FTTN8, true, true)]
#[test_case("log.HOSTNAME", FTTN8, true, true)]
#[test_case("log.nmbd", FTTN8, true, true)]
#[test_case("LOG.NMDB", FTTN8, true, true; "LOG.NMDB")]
#[test_case("log.nmbd.1", FTTN8, true, true)]
#[test_case("log.nmbd.old", FTTN8, true, true)]
#[test_case("null", FTTN8, false, true)]
#[test_case("null", FTTN8, true, true)]
#[test_case("nul", FTTN8, false, true)]
#[test_case("nul", FTTN8, true, true)]
#[test_case("soap_agent", FTTN8, true, true)]
#[test_case("soap_agent.old", FTTN8, true, true)]
#[test_case(
    "soap_agent.old.old",
    FTTN8,
    true,
    true
)]
#[test_case("-", FTTN8, true, true; "dash")]
#[test_case("-", FTUNPARSABLE, false, true; "dash false")]
#[test_case("$", FTTN8, true, true; "dollar")]
#[test_case("$", FTTN8, false, true; "dollar false")]
#[test_case("$$", FTTN8, true, true; "dollar dollar")]
#[test_case("_", FTTN8, true, true; "underscore")]
#[test_case("_", FTTN8, false, true; "underscore false")]
#[test_case("__", FTTN8, true, true; "underscore underscore")]
#[test_case("__", FTTN8, false, true; "underscore underscore false")]
#[test_case("telemetry", FTTN8, true, true)]
#[test_case("initial-status", FTTN8, true, true)]
#[test_case(
    "smart_extend_log",
    FTTN8,
    true,
    true
)]
#[test_case(
    ".disk_daily_info_send_udc_time",
    FTTN8,
    true,
    true
)]
#[test_case(
    "messages-DropletAgent",
    FTTN8,
    true,
    true
)]
#[test_case(
    "CC_AA_DD_EE_FF_00-ns",
    FTTN8,
    true,
    true
)]
#[test_case(
    "CC_AA_DD_EE_FF_00-ns.old",
    FTTN8,
    true,
    true
)]
#[test_case(
    "CC_AA_DD_EE_FF_00-ns.old.1",
    FTTN8,
    true,
    true
)]
#[test_case("history", FTTN8, true, true)]
#[test_case(
    "fe80::984c:ffff:eeee:eeee.log",
    FTTN8,
    true,
    true
)]
#[test_case(
    "[fe80::984c:ffff:eeee:eeef].log",
    FTTN8,
    true,
    true
)]
#[test_case("錄音.log", FTTN8, true, true)]
#[test_case("opname.log", FTTN8, true, true)]
#[test_case("บันทึก.log", FTTN8, true, true)]
#[test_case("innspilling.log", FTTN8, true, true)]
#[test_case("Запису.log", FTTN8, true, true)]
#[test_case("تسجيل.log", FTTN8, true, true)]
#[test_case("grabación.log", FTTN8, true, true)]
#[test_case("錄音.檔", FTTN8, true, true)]
#[test_case("錄音", FTTN8, true, true)]
#[test_case("錄音.log", FTTN8, true, true; "CC dot log")]
#[test_case("錄音log", FTTN8, true, true; "CC log")]
#[test_case("log錄音", FTTN8, true, true)]
#[test_case("บันทึก", FTTN8, true, true)]
#[test_case("innspilling", FTTN8, true, true)]
#[test_case("Запису", FTTN8, true, true)]
#[test_case("تسجيل", FTTN8, true, true)]
#[test_case("grabación", FTTN8, true, true)]
#[test_case(
    "192.168.1.100.log",
    FTTN8,
    true,
    true
)]
#[test_case(
    "log.192.168.1.100",
    FTTN8,
    true,
    true
)]
#[test_case("setup.log.full", FTTN8, true, true)]
#[test_case(
    "setup.log.full.1",
    FTTN8,
    true,
    true
)]
#[test_case(
    "setup.log.full.old",
    FTTN8,
    true,
    true
)]
#[test_case(
    "setup.log.full.old.1",
    FTTN8,
    true,
    true
)]
#[test_case(
    "setup.log.full.old.2",
    FTTN8,
    true,
    true
)]
// TEXT bz2
#[test_case("syslog.bz2", FTTB8, true, true)]
#[test_case("syslog.1.bz2", FTTB8, true, true)]
#[test_case(
    "unattended-upgrades-dpkg.log.3.bz2",
    FTTB8,
    true,
    true
)]
#[test_case("data.bz2", FTTB8, true, true)]
#[test_case("data.log.bz2", FTTB8, true, true)]
#[test_case("DATA.BZ2", FTTB8, true, true; "DATA.BZ2 ALLCAPS")]
#[test_case("data.bz2.old", FTTB8, true, true)]
#[test_case("log.bz2.1", FTTB8, true, true)]
#[test_case("log.bz2.2", FTTB8, true, true)]
#[test_case("log.bz2.99", FTTB8, true, true)]
#[test_case(
    "log.nmbd.old.bz2",
    FTTB8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.bz2",
    FTTB8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.bz2.1",
    FTTB8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.bz2.old.1",
    FTTB8,
    true,
    true
)]
// TEXT gz
#[test_case("syslog.gz", FTTGZ8, true, true)]
#[test_case("syslog.9.gz", FTTGZ8, true, true)]
#[test_case("SYSLOG.9.GZ", FTTGZ8, true, true; "SYSLOG.9.GZ")]
#[test_case(
    "unattended-upgrades-dpkg.log.3.gz",
    FTTGZ8,
    true,
    true
)]
#[test_case("data.gz", FTTGZ8, true, true)]
#[test_case("data.log.gz", FTTGZ8, true, true)]
#[test_case("DATA.GZ", FTTGZ8, true, true; "DATA.GZ ALLCAPS")]
#[test_case("data.gz.old", FTTGZ8, true, true)]
#[test_case("data.gzip", FTTGZ8, true, true)]
#[test_case("log.gz.1", FTTGZ8, true, true)]
#[test_case("log.gz.2", FTTGZ8, true, true)]
#[test_case("log.gz.99", FTTGZ8, true, true)]
#[test_case(
    "log.nmbd.old.gz",
    FTTGZ8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.gz",
    FTTGZ8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.gz.1",
    FTTGZ8,
    true,
    true
)]
#[test_case(
    "192.168.1.100.log.gz.old.1",
    FTTGZ8,
    true,
    true
)]
// oddities
#[test_case("_.gz", FTTGZ8, true, true)]
// TEXT xz
#[test_case("eipp.log.xz", FTTXZ8, true, true)]
#[test_case("eipp.xz", FTTXZ8, true, true)]
// oddities
#[test_case("-.xz", FTTXZ8, true, true; "dash xz")]
#[test_case("--.xz", FTTXZ8, true, true; "dash dash xz")]
#[test_case("~.xz", FTTXZ8, true, true; "tilde xz")]
#[test_case("~.xz~", FTTXZ8, true, true; "tilde xz tilde")]
#[test_case("_.xz", FTTXZ8, true, true)]
// TEXT tar
#[test_case("my.logs.tar", AMTARN, true, true)]
// oddities
#[test_case("-.logs.tar", AMTARN, true, true; "dash dot logs dot tar")]
#[test_case("-.tar", AMTARN, true, true; "dash dot tar")]
//
// TAR
#[test_case("data.tar", AMTARN, true, true)]
#[test_case("data.xz.tar", AMTARN, true, true)]
#[test_case("DATA.TAR", AMTARN, true, true; "DATA.TAR ALLCAPS")]
#[test_case("data.tar.old", AMTARN, true, true)]
#[test_case("logs.tar", AMTARN, true, true)]
#[test_case("LOGS.TAR", AMTARN, true, true; "LOGS.TAR")]
#[test_case("log.1.tar", AMTARN, true, true)]
#[test_case("utmp.tar", AMTARN, true, true)]
#[test_case("LOG.1.TAR", AMTARN, true, true; "LOG.1.TAR ALLCAPS")]
#[test_case("tar.tar", AMTARN, true, true)]
#[test_case("tgz.tar", AMTARN, true, true)]
#[test_case("_.tar", AMTARN, true, true)]
// bz2
#[test_case("data.tar.bz2", AMTARB, true, true)]
// gz
#[test_case("data.tar.gz", AMTARG, true, true)]
// xz
#[test_case("data.tar.xz", AMTARX, true, true)]
//
// ASL
#[test_case("2023.10.26.asl", FTASL, true, true; ".asl true")]
#[test_case("2023.10.26.asl", FTASL, false, true; ".asl false")]
#[test_case("2023.10.26.asl.bz2", FTASLBZ2, true, true; ".asl.bz2 true")]
#[test_case("2023.10.26.asl.bz2", FTASLBZ2, false, true; ".asl.bz2 false")]
#[test_case("2023.10.26.asl.gz", FTASLGZ, true, true; "asl.gz true")]
#[test_case("2023.10.26.asl.gz", FTASLGZ, false, true; "asl.gz false")]
#[test_case("2023.10.26.asl.lz4", FTASLLZ4, true, true; "asl.lz4 true")]
#[test_case("2023.10.26.asl.lz4", FTASLLZ4, false, true; "asl.lz4 false")]
#[test_case("2023.10.26.asl.xz", FTASLXZ, true, true; "asl.xz true")]
#[test_case("2023.10.26.asl.xz", FTASLXZ, false, true; "asl.xz false")]
//
// ETL
#[test_case("SIH.20230422.034724.362.1.etl", FTETL, true, true; ".etl true")]
#[test_case("SIH.20230422.034724.362.1.etl", FTETL, false, true; ".etl false")]
#[test_case("SIH.20230422.034724.362.1.etl.bz2", FTETLBZ2, true, true; ".etl.bz2 true")]
#[test_case("SIH.20230422.034724.362.1.etl.bz2", FTETLBZ2, false, true; ".etl.bz2 false")]
#[test_case("SIH.20230422.034724.362.1.etl.gz", FTETLGZ, true, true; "etl.gz true")]
#[test_case("SIH.20230422.034724.362.1.etl.gz", FTETLGZ, false, true; "etl.gz false")]
#[test_case("SIH.20230422.034724.362.1.etl.lz4", FTETLLZ4, true, true; "etl.lz4 true")]
#[test_case("SIH.20230422.034724.362.1.etl.lz4", FTETLLZ4, false, true; "etl.lz4 false")]
// TODO: add .tar test cases
#[test_case("SIH.20230422.034724.362.1.etl.xz", FTETLXZ, true, true; "etl.xz true")]
#[test_case("SIH.20230422.034724.362.1.etl.xz", FTETLXZ, false, true; "etl.xz false")]
//
// ODL
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl", FTAODL, true, true; "aodl true")]
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl", FTAODL, false, true; "aodl false")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl", FTODL, true, true; "ODL true")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl", FTODL, false, true; "ODL false")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz", FTODLGZ, true, true; "ODLGZ true")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz", FTODLGZ, false, true; "ODLGZ false")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent", FTODLSENT, true, true; "ODLSENT true")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent", FTODLSENT, false, true; "ODLSENT false")]
// .odl.bz2
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.bz2", FTAODL_BZ2, true, true; "aodl.bz2 true")]
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.bz2", FTAODL_BZ2, false, true; "aodl.bz2 false")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.bz2", FTODL_BZ2, true, true; "ODL.bz2 true")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.bz2", FTODL_BZ2, false, true; "ODL.bz2 false")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.bz2", FTODLGZ_BZ2, true, true; "ODLGZ.bz2 true")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.bz2", FTODLGZ_BZ2, false, true; "ODLGZ.bz2 false")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.bz2", FTODLSENT_BZ2, true, true; "ODLSENT.bz2 true")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.bz2", FTODLSENT_BZ2, false, true; "ODLSENT.bz2 false")]
// .odl.gz
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.gz", FTAODL_GZ, true, true; "aodl.gz true")]
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.gz", FTAODL_GZ, false, true; "aodl.gz false")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.gz", FTODL_GZ, true, true; "ODL.gz true")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.gz", FTODL_GZ, false, true; "ODL.gz false")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.gz", FTODLGZ_GZ, true, true; "ODLGZ.gz true")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.gz", FTODLGZ_GZ, false, true; "ODLGZ.gz false")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.gz", FTODLSENT_GZ, true, true; "ODLSENT.gz true")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.gz", FTODLSENT_GZ, false, true; "ODLSENT.gz false")]
// .odl.lz4
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.lz4", FTAODL_LZ4, true, true; "aodl.lz4 true")]
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.lz4", FTAODL_LZ4, false, true; "aodl.lz4 false")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.lz4", FTODL_LZ4, true, true; "ODL.lz4 true")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.lz4", FTODL_LZ4, false, true; "ODL.lz4 false")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.lz4", FTODLGZ_LZ4, true, true; "ODLGZ.lz4 true")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.lz4", FTODLGZ_LZ4, false, true; "ODLGZ.lz4 false")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.lz4", FTODLSENT_LZ4, true, true; "ODLSENT.lz4 true")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.lz4", FTODLSENT_LZ4, false, true; "ODLSENT.lz4 false")]
// .old.tar
// TODO: Add test cases for .odl.tar if needed
// .odl.xz
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.xz", FTAODL_XZ, true, true; "aodl.xz true")]
#[test_case("Nucleus-2025-12-23.1618.7692.3.aodl.xz", FTAODL_XZ, false, true; "aodl.xz false")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.xz", FTODL_XZ, true, true; "ODL.xz true")]
#[test_case("FileCoAuth-2025-12-21.1216.11020.1.odl.xz", FTODL_XZ, false, true; "ODL.xz false")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.xz", FTODLGZ_XZ, true, true; "ODLGZ.xz true")]
#[test_case("Nucleus-2025-12-23.1330.10164.1.odlgz.xz", FTODLGZ_XZ, false, true; "ODLGZ.xz false")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.xz", FTODLSENT_XZ, true, true; "ODLSENT.xz true")]
#[test_case("Sentinel-2025-12-24.0915.1234.2.odlsent.xz", FTODLSENT_XZ, false, true; "ODLSENT.xz false")]
//
// FIXEDSTRUCT
//
// FixedStruct Utmp
#[test_case("wtmp", FTUTMPN, true, true; "wtmp")]
#[test_case("WTMP", FTUTMPN, true, true; "WTMP ALLCAPS")]
#[test_case("btmp", FTUTMPN, true, true; "btmp")]
#[test_case("utmp", FTUTMPN, true, true; "utmp")]
#[test_case("UTMP", FTUTMPN, true, true; "UTMP ALLCAPS")]
#[test_case("UTMP.1", FTUTMPN, true, true; "UTMP.1 ALLCAPS")]
#[test_case("btmp.1.2", FTUTMPN, true, true; "btmp.1.2")]
#[test_case("btmp.1.2~", FTUTMPN, true, true; "btmp.1.2 tilde")]
#[test_case("UTMP.gz", FTUTMPG, true, true; "UTMP ALLCAPS GZ")]
#[test_case("UTMP.tar", AMTARN, true, true; "UTMP ALLCAPS TAR")]
#[test_case("UTMP.xz", FTUTMP_X, true, true; "UTMP ALLCAPS XZ")]
#[test_case("UTMP.1.GZ", FTUTMPG, true, true; "UTMP.1.GZ")]
#[test_case("UTMP.1.XZ", FTUTMP_X, true, true; "UTMP.1.XZ")]
#[test_case("UTMP.2.lz4", FTUTMPL4, true, true)]
// FixedStruct Utmpx
#[test_case("btmpx", FTUTMPXN, true, true)]
#[test_case("utmpx", FTUTMPXN, true, true)]
#[test_case("wtmpx", FTUTMPXN, true, true)]
#[test_case("wtmpx~",FTUTMPXN, true, true; "wtmpx_tilde")]
#[test_case("btmp.1", FTUTMPN, true, true)]
#[test_case("utmp.2", FTUTMPN, true, true)]
#[test_case("wtmp.1", FTUTMPN, true, true)]
#[test_case("WTMP.1", FTUTMPN, true, true; "WTMP.1 ALLCAPS")]
#[test_case("host.wtmp", FTUTMPN, true, true)]
#[test_case("192.168.1.1.btmp", FTUTMPN, true, true)]
#[test_case("file.utmp", FTUTMPN, true, true)]
#[test_case("btmpx", FTUTMPXN, true, true; "btmpx")]
#[test_case("utmpx", FTUTMPXN, true, true; "utmpx")]
#[test_case("utmpx.bak", FTUTMPXN, true, true; "utmpx.bak")]
#[test_case("utmpx.2.bak", FTUTMPXN, true, true; "utmpx.2.bak")]
#[test_case("wtmpx", FTUTMPXN, true, true; "wtmpx")]
#[test_case("wtmpx.1", FTUTMPXN, true, true; "wtmpx.1")]
#[test_case("btmpx.xz", FTUTMPXX, true, true; "btmpx dot xz")]
#[test_case("btmpx.gz", FTUTMPXG, true, true; "btmpx dot gz")]
// FixedStruct Lastlog
#[test_case("lastlog", FTLASTLOGN, true, true)]
#[test_case("lastlogx", FTLASTLOGXN, true, true)]
#[test_case("lastlog.1", FTLASTLOGN, true, true)]
#[test_case("lastlog.bak", FTLASTLOGN,true, true)]
#[test_case("lastlog.2.bak", FTLASTLOGN,true, true)]
#[test_case("lastlog.gz", FTLASTLOGG, true, true)]
#[test_case("lastlog.XZ", FTLASTLOG_X, true, true)]
#[test_case("lastlog.1.XZ", FTLASTLOG_X, true, true)]
// FixedStruct Acct
#[test_case("acct", FTACCTN, true, true)]
#[test_case("acct.2", FTACCTN, true, true)]
#[test_case("acct-20220101", FTTN8, true, true)]
#[test_case("pacct", FTACCTV3N, true, true)]
#[test_case("pacct.1", FTACCTV3N, true, true)]
#[test_case("pacct.20220101", FTACCTV3N,true, true)]
#[test_case("pacct.bz2", FTACCTV3B, true, true)]
#[test_case("pacct.gz", FTACCTV3G, true, true)]
#[test_case("pacct.20220101.gz", FTACCTV3G, true, true)]
#[test_case("pacct.xz", FTACCTV3X, true, true)]
// on FreeBSD 13, there is a log file `utx.log` that is a variable-length utmpx-ish format file
#[test_case("utx.log", FTTN8, true, true)]
#[test_case("utx.log-", FTTN8, true, true; "utx.log dash")]
#[test_case("utx.active", FTTN8, true, true)]
#[test_case("utx.lastlogin", FTUTXLASTLOGINN, true, true)]
#[test_case("UTX.LASTLOGIN", FTUTXLASTLOGINN, true, true; "UTX.LASTLOGIN ALLCAPS")]
#[test_case("utx.lastlogin.1.gz", FTUTXLASTLOGING, true, true)]
#[test_case("utx.lastlogin.bak", FTUTXLASTLOGINN, true, true)]
#[test_case("utx.lastlogin~", FTUTXLASTLOGINN, true, true; "utx.lastlogin tilde")]
#[test_case("host.utx.lastlogin", FTTN8, true, true)]
#[test_case("other.lastlogin", FTTN8, true, true)]
#[test_case("failedlogin", FTFAILEDLOGINN, true, true)]
#[test_case("host.failedlogin", FTFAILEDLOGINN, true, true; "host.failedlogin")]
#[test_case("failedlogin.0", FTFAILEDLOGINN, true, true)]
//
// EVTX
#[test_case("file.evtx", FTEVTXN, true, true)]
#[test_case("FILE.EVTX", FTEVTXN, true, true; "FILE.EVTX ALLCAPS")]
#[test_case("file.evtx.1", FTEVTXN, true, true)]
#[test_case("file.xz.evtx.1", FTEVTXN, true, true)]
#[test_case("xz.evtx", FTEVTXN, true, true)]
#[test_case("tar.evtx", FTEVTXN, true, true)]
#[test_case("mp3.evtx", FTEVTXN, true, true)]
#[test_case("_.evtx", FTEVTXN, true, true)]
// gz
#[test_case("log.evtx.bz2", FTEVTXB, true, true)]
// gz
#[test_case("log.evtx.gz", FTEVTXG, true, true)]
// lz4
#[test_case("log.evtx.lz4", FTEVTXL4, true, true)]
// xz
#[test_case("log.evtx.xz", FTEVTXX, true, true)]
#[test_case("tar.evtx.xz", FTEVTXX, true, true)]
//
// JOURNAL
#[test_case("a.journal", FTJOURNALN, true, true)]
#[test_case("A.JOURNAL", FTJOURNALN, true, true; "A.JOURNAL ALLCAPS")]
#[test_case("a.journal~", FTJOURNALN, true, true; "a.journal tilde")]
#[test_case("a.journal~.1", FTJOURNALN, true, true; "a.journal tilde 1")]
#[test_case("a.journal~.old", FTJOURNALN, true, true; "a.journal tilde old")]
#[test_case("A.JOURNAL~", FTJOURNALN, true, true; "A.JOURNAL ALLCAPS tilde")]
#[test_case("user-1000.journal", FTJOURNALN, true, true)]
#[test_case(
    "user-1000@2feff012228b405bb557ccd80a0ba755-000000005100032b-0006129e5481135e.journal",
    FTJOURNALN,
    true,
    true
)]
#[test_case(
    "system@a8b80590f2654a95aed5c11b3c9e3c48-0000000000000001-0005f6f737b6b0e0.journal",
    FTJOURNALN,
    true,
    true
)]
// bz2
#[test_case("user-1000.journal.BZ2", FTJOURNALB, true, true)]
// gz
#[test_case("user-1000.journal.gz", FTJOURNALG, true, true)]
#[test_case("journal.journal.gz", FTJOURNALG, true, true)]
#[test_case("journal.gz", FTJOURNALG, true, true)]
#[test_case("journal.gz.xz", FTJOURNALG, true, true)] // Issue #14
// lz4
#[test_case("user-1000.journal.lz4", FTJOURNALL4, true, true)]
// xz
#[test_case("user-1000.journal.xz", FTJOURNALX, true, true)]
#[test_case("journal.journal.xz", FTJOURNALX, true, true)]
#[test_case("journal.xz", FTJOURNALX, true, true)]
#[test_case("-.journal.xz", FTJOURNALX, true, true; "dash dot journal dot xz")]
#[test_case("--.journal.xz", FTJOURNALX, true, true; "dash dash dot journal dot xz")]
#[test_case(".journal.xz", FTJOURNALX, true, true; "dot journal dot xz")]
#[test_case(
    "system@a8b80590f2654a95aed5c11b3c9e3c48-0000000000000001-0005f6f737b6b0e0.journal.xz",
    FTJOURNALX,
    true,
    true
)]
#[test_case("journal.xz.gz", FTJOURNALX, true, true)] // Issue #14
//
// Unparseable
#[test_case("data.tgz", FTTN8, true, true)]
#[test_case("data.tgz", FTUNPARSABLE, false, true)]
#[test_case("data.tgz.old", FTUNPARSABLE, false, true)]
#[test_case("data.tgz.old", FTTN8, true, true)]
#[test_case("data.tgz.old.1", FTUNPARSABLE, false, true)]
#[test_case("data.tgz.old.1", FTTN8, true, true)]
#[test_case("lib.dll", FTUNPARSABLE, false, true)]
#[test_case("lib.dll", FTTN8, true, true)]
#[test_case("log.bz", FTUNPARSABLE, false, true)]
#[test_case("log.bz", FTTN8, true, true)]
#[test_case("logs.tgz", FTTN8, true, true)]
#[test_case("logs.tgz", FTUNPARSABLE, false, true)]
#[test_case("log.tgz.99", FTUNPARSABLE, false, true)]
#[test_case("log.tgz.99", FTTN8, true, true)]
#[test_case("logs.2.zip", FTZIP, false, true)]
#[test_case("logs.2.zip", FTZIP, true, true)]
#[test_case("logs.tgz.99", FTUNPARSABLE, false, true)]
#[test_case("logs.tgz.99", FTTN8, true, true)]
#[test_case("LOGS.TGZ.99", FTUNPARSABLE, false, true; "LOGS.TGZ.99 ALLCAPS unparsable")]
#[test_case("LOGS.TGZ.99", FTTN8, true, true; "LOGS.TGZ.99 ALLCAPS filetype_utf8")]
#[test_case("logs.xz.zip", FTZIP, false, true)]
#[test_case("logs.xz.zip", FTZIP, true, true)]
#[test_case("logs.zip", FTZIP, false, true)]
#[test_case("logs.zip", FTZIP, true, true)]
#[test_case("logs.zip.2", FTZIP, false, true)]
#[test_case("logs.zip.2", FTZIP, true, true)]
#[test_case("._appledouble.log", FTTN8, true, true)]
#[test_case("._appledouble.log", FTTN8, true, false)]
#[test_case("._appledouble.log", FTUNPARSABLE, false, true)]
#[test_case("._appledouble.log", FTUNPARSABLE, false, false)]
#[test_case("._utmp", FTTN8, true, true)]
#[test_case("._utmp", FTTN8, true, false)]
#[test_case("._utmp", FTUNPARSABLE, false, true)]
#[test_case("._utmp", FTUNPARSABLE, false, false)]
#[test_case("32E83046DDB6A", FTTN8, true, true)]
#[test_case("32E83046DDB6A", FTTN8, false, true)]
#[test_case("32E83046DDB6A", FTUNPARSABLE, true, false)]
#[test_case("32E83046DDB6A", FTUNPARSABLE, false, false)]
#[test_case("sample.mystery", FTTN8, true, true)]
#[test_case("sample.mystery", FTTN8, false, true)]
#[test_case("sample.mystery", FTUNPARSABLE, false, false)]
#[test_case("sample.mystery", FTUNPARSABLE, true, false)]
#[test_case("sample.log.mystery", FTTN8, true, true)]
#[test_case("sample.log.mystery", FTTN8, true, false)]
#[test_case("sample.log.mystery", FTTN8, false, true)]
#[test_case("sample.log.mystery", FTTN8, false, false)]
#[test_case("messages", FTTN8, false, false)]
#[test_case("system.log.1", FTTN8, false, false)]
#[test_case("sample.log.gz", FTTGZ8, false, false)]
#[test_case("sample.mystery.gz", FTUNPARSABLE, false, false)]
#[test_case("capture.plist", FTUNPARSABLE, false, true)]
#[test_case("capture.plist", FTTN8, true, true)]
#[test_case("capture.plist", FTTN8, true, false)]
#[test_case("capture.tracev3", FTUNPARSABLE, false, true)]
#[test_case("capture.tracev3", FTTN8, true, true)]
#[test_case("capture.timesync", FTUNPARSABLE, false, true)]
#[test_case("capture.timesync", FTTN8, true, true)]
#[test_case("media.avi", FTUNPARSABLE, false, true)]
#[test_case("media.avi", FTTN8, true, true)]
#[test_case("media.mp3", FTUNPARSABLE, false, true)]
#[test_case("media.mp3", FTTN8, true, true)]
#[test_case("mp3", FTTN8, false, true)]
#[test_case("mp3", FTTN8, true, true)]
#[test_case("media.mp4", FTUNPARSABLE, false, true)]
#[test_case("media.mp4", FTTN8, true, true)]
#[test_case("pic.jpg", FTUNPARSABLE, false, true)]
#[test_case("pic.jpg", FTTN8, true, true)]
#[test_case("pic.png", FTUNPARSABLE, false, true)]
#[test_case("pic.png", FTTN8, true, true)]
#[test_case("prog.exe", FTUNPARSABLE, false, true)]
#[test_case("prog.exe", FTTN8, true, true)]
// unparseable full name match
#[test_case("README", FTUNPARSABLE, false, true)]
#[test_case("README", FTTN8, true, true)]
#[test_case("readme", FTTN8, false, true)]
#[test_case("readme", FTTN8, true, true)]
// oddities
#[test_case("bz2", FTTN8, true, true)]
#[test_case("bz2", FTTN8, false, true)]
#[test_case("gz", FTTN8, true, true)]
#[test_case("gz", FTTN8, false, true)]
#[test_case("lz4", FTTN8, true, true)]
#[test_case("lz4", FTTN8, false, true)]
#[test_case("xz", FTTN8, true, true)]
#[test_case("xz", FTTN8, false, true)]
#[test_case("-.tgz.99", FTUNPARSABLE, false, true; "dash tgz 99 Unparsable")]
#[test_case("-.tgz.99", FTTN8, true, true; "dash tgz 99 FILETYPE_UTF8")]
#[test_case("-", FTTN8, true, true; "dash1 FILETYPE_UTF8")]
#[test_case("-", FTUNPARSABLE, false, true; "dash1 Unparsable")]
#[test_case("--", FTTN8, true, true; "dash2 FILETYPE_UTF8")]
#[test_case("--", FTUNPARSABLE, false, true; "dash2 Unparsable")]
#[test_case("?", FTTN8, true, true; "question1 FILETYPE_UTF8")]
#[test_case("?", FTUNPARSABLE, false, true; "question1 Unparsable")]
#[test_case("~", FTTN8, true, true; "tilde1 FILETYPE_UTF8")]
#[test_case("~", FTUNPARSABLE, false, true; "tilde1 Unparsable")]
#[test_case("~~", FTTN8, true, true; "tilde2 FILETYPE_UTF8")]
#[test_case("~~", FTUNPARSABLE, false, true; "tilde2 Unparsable")]
// XXX: case `.` is unusual
//      path.file_name() resolves '/var/log/.' to 'log' which is `FileType::Text``
//      path.file_name() '.' to '' which is `FileType::Unparsable`
#[test_case(".", FTUNPARSABLE, false, true; "dot1 Unparsable")]
#[test_case(".", FTTN8, true, true; "dot1 FILETYPE_UTF8")]
#[test_case("..", FTUNPARSABLE, false, true; "dot2 Unparsable")]
#[test_case("..", FTTN8, true, true; "dot2 FILETYPE_UTF8")]
#[test_case("...", FTUNPARSABLE, false, true; "dot3 Unparsable")]
#[test_case("...", FTTN8, true, true; "dot3 FILETYPE_UTF8")]
#[test_case("....", FTUNPARSABLE, false, true; "dot4 Unparsable")]
#[test_case("....", FTTN8, true, true; "dot4 FILETYPE_UTF8")]
#[test_case(".....", FTUNPARSABLE, false, true; "dot5 Unparsable")]
#[test_case(".....", FTTN8, true, true; "dot5 FILETYPE_UTF8")]
fn test_fpath_to_filetype(
    fname: &str,
    expect_result: PathToFiletypeResult,
    unparseable_are_text: bool,
    unknown_are_text: bool,
) {
    let fpath: FPath = FPath::from(fname);
    defo!(
        "fpath_to_filetype(fpath={:?}, unparseable_are_text={:?}, unknown_are_text={:?})",
        fpath,
        unparseable_are_text,
        unknown_are_text,
    );
    let result: PathToFiletypeResult = fpath_to_filetype(
        &fpath,
        unparseable_are_text,
        unknown_are_text,
    );
    defo!("fpath_to_filetype returned {:?}", result);
    let (filetype_expect, filetype_result) = match result {
        PathToFiletypeResult::Filetype(ftr) => match expect_result {
            PathToFiletypeResult::Filetype(fte) => (fte, ftr),
            PathToFiletypeResult::Archive(..)
            | PathToFiletypeResult::AppleUnifiedLogs(..) => {
                panic!("Expected PathToFiletypeResult::Archive, got PathToFiletypeResult::FileType");
            }
        },
        PathToFiletypeResult::Archive(ftam, fta) => match expect_result {
            PathToFiletypeResult::Filetype(ft) => {
                panic!("Expected FileType::{:?}, got PathToFiletypeResult::Archive", ft);
            }
            PathToFiletypeResult::Archive(expected_ftam, expected_fta) => {
                assert_eq!((ftam, fta), (expected_ftam, expected_fta));
                defx!();
                return;
            }
            PathToFiletypeResult::AppleUnifiedLogs(..) => panic!("Expected Apple Unified Logs"),
        },
        PathToFiletypeResult::AppleUnifiedLogs(..) => panic!("Unexpected Apple Unified Logs"),
    };
    defo!("filetype {:?}", filetype_result);
    assert_eq!(
        filetype_expect, filetype_result,
        "\npath {:?}\nexpected FileType::{:?}\nactual   FileType::{:?}\n",
        fpath, filetype_expect, filetype_result
    );

    // test again with leading path `/var/log`

    // handle special case of `"."`
    if fname == "." {
        return;
    }
    let fpath_full = FPath::from("/var/log/") + fname;
    defo!(
        "fpath_to_filetype(fpath_full={:?}, unparseable_are_text={:?}, unknown_are_text={:?})",
        fpath_full,
        unparseable_are_text,
        unknown_are_text,
    );
    let result = fpath_to_filetype(
        &fpath_full,
        unparseable_are_text,
        unknown_are_text,
    );
    defo!("fpath_to_filetype returned {:?}", result);
    let (filetype_expect, filetype_result) = match result {
        PathToFiletypeResult::Filetype(ft) => match expect_result {
            PathToFiletypeResult::Filetype(fte) => (fte, ft),
            PathToFiletypeResult::Archive(..)
            | PathToFiletypeResult::AppleUnifiedLogs(..) => {
                panic!("Expected PathToFiletypeResult::Archive, got PathToFiletypeResult::FileType");
            }
        },
        PathToFiletypeResult::Archive(ftam, fta) => match expect_result {
            PathToFiletypeResult::Filetype(ft) => {
                panic!("Expected FileType::{:?}, got PathToFiletypeResult::Archive", ft);
            }
            PathToFiletypeResult::Archive(expected_ftam, expected_fta) => {
                assert_eq!((ftam, fta), (expected_ftam, expected_fta));
                defx!();
                return;
            }
            PathToFiletypeResult::AppleUnifiedLogs(..) => panic!("Expected Apple Unified Logs"),
        },
        PathToFiletypeResult::AppleUnifiedLogs(..) => panic!("Unexpected Apple Unified Logs"),
    };
    defo!("filetype {:?}", filetype_result);
    assert_eq!(
        filetype_expect, filetype_result,
        "\npath {:?}\nexpected FileType::{:?}\nactual FileType::{:?}\n",
        fpath_full, filetype_expect, filetype_result
    );
}

fn test_process_path_fpath(
    path: &FPath,
    checks: &[ProcessPathResult],
    unparseable_are_text: bool,
) {
    defn!("({:?}, …, unparseable_are_text={:?})", path, unparseable_are_text);
    let results = process_path(path);
    for (i, result) in results.iter().enumerate() {
        defo!("result[{}] = {:?}", i, result);
    }
    // XXX: create a copy of `results`, canonicalize every `fpath` within each `ProcessPathResult`
    //      on some Windows systems, `process_path` will return an MS-DOS shortened form of a path
    //      e.g. `"C:\\Users\\RUNNER~1\\AppData\\Local\\Temp\\.tmp6TC2W5\\file1"`
    //           !=
    //           `"C:\\Users\\runneradmin\\AppData\\Local\\Temp\\.tmp6TC2W5\\file1"`
    //      So try harder to make sure the comparison succeeds.
    let mut results_can: ProcessPathResults = vec![];
    for result in results.into_iter() {
        let result_can = copy_process_path_result_canonicalize_path(result);
        results_can.push(result_can);
    }
    for (i, result_can) in results_can.iter().enumerate() {
        defo!("result_can[{}] = {:?}", i, result_can);
    }
    // create copy of `checks` for the same reason as `results_can` above
    let mut checks_can: ProcessPathResults = vec![];
    for check in checks.iter() {
        let check_can = copy_process_path_result_canonicalize_path(check.clone());
        checks_can.push(check_can);
    }
    for (i, check_can) in checks_can.iter().enumerate() {
        defo!("check_can[{}] = {:?}", i, check_can);
    }
    // check that each `check` is in the `results`
    for (i, check) in checks_can.iter().enumerate() {
        defo!("check[{}] = {:?}", i, check);
        let mut results_can_s: String = String::from("[\n");
        for (i, result_can) in results_can.iter().enumerate() {
            results_can_s.push_str(&format!("    [{}] {:?}\n", i, result_can));
        }
        results_can_s.push_str("  ]");
        assert!(
            results_can.contains(check),
            "\nprocess_path({:?})\n  the check {:?}\n  is not contained in the results:\n  {}\n",
            path,
            check,
            results_can_s,
        );
    }
    // check that each `result` is in the `checks`
    for (i, result) in results_can.iter().enumerate() {
        defo!("result[{}] = {:?}", i, result);
        assert!(
            checks_can.contains(result),
            "\nprocess_path({:?})\n  the result {:?}\n  is not contained in the checks:\n       {:?}\n",
            path,
            result,
            checks_can,
        );
    }
    defx!();
}

fn test_process_path_ntf(
    ntf: &NamedTempFile,
    checks: &[ProcessPathResult],
    unparseable_are_text: bool,
) {
    let path = ntf_fpath(ntf);
    test_process_path_fpath(&path, checks, unparseable_are_text);
}

// test individual files

fn write_selection_archive(path: &std::path::Path, extension: &str, names: &[&str]) {
    let file = std::fs::File::create(path).unwrap();
    let data = b"2000-01-01T00:00:00 log message\n";
    if extension == "zip" {
        let mut builder = ::zip::ZipWriter::new(file);
        for name in names {
            if name.ends_with('/') {
                builder.add_directory(*name, ::zip::write::SimpleFileOptions::default()).unwrap();
                continue;
            }
            builder.start_file(*name, ::zip::write::SimpleFileOptions::default()).unwrap();
            if *name != "empty.log" {
                builder.write_all(data).unwrap();
            }
        }
        builder.finish().unwrap();
    } else {
        let mut builder = ::tar::Builder::new(file);
        for name in names {
            let mut header = ::tar::Header::new_gnu();
            let empty = name.ends_with('/') || *name == "empty.log";
            header.set_size(if empty { 0 } else { data.len() as u64 });
            header.set_mode(0o644);
            if name.ends_with('/') {
                header.set_entry_type(::tar::EntryType::Directory);
            }
            header.set_cksum();
            builder.append_data(&mut header, *name, if empty { &[][..] } else { &data[..] }).unwrap();
        }
        builder.finish().unwrap();
    }
}

#[test_case("zip", FileTypeArchive::Zip)]
#[test_case("tar", FileTypeArchive::Tar)]
fn test_process_path_archive_selection(extension: &str, archival_type: FileTypeArchive) {
    let dir = create_temp_dir();
    let archive_path = dir.path().join(format!("logs.{extension}"));
    let names = [
        "root.log", "nested/app/child.log", "nested/app/deep/child.log",
        "nested/app.log", "nested/general.keystore", "nested/log|part.log",
        "exact/child.log", "exact", "empty.log", "empty-dir/",
        "unsupported.gz", "nested.zip", "nested/event.odl",
    ];
    write_selection_archive(&archive_path, extension, &names);
    let path = path_to_fpath(&archive_path);
    let text_type = FileType::Text { archival_type, encoding_type: FileTypeTextEncoding::Utf8Ascii };
    for (selector, selected) in [
        ("root.log", vec!["root.log"]),
        ("nested/app/child.log", vec!["nested/app/child.log"]),
        ("nested/app", vec!["nested/app/child.log", "nested/app/deep/child.log"]),
        ("nested/app/", vec!["nested/app/child.log", "nested/app/deep/child.log"]),
        ("nested/log|part.log", vec!["nested/log|part.log"]),
        ("exact", vec!["exact"]),
        ("nested/general.keystore", vec!["nested/general.keystore"]),
    ] {
        let results = process_path(&format!("{path}|{selector}"));
        assert_eq!(results.len(), selected.len(), "{selector}: {results:?}");
        for name in &selected {
            assert!(results.contains(&ProcessPathResult::FileValid(
                format!("{path}{SUBPATH_SEP}{name}"), text_type,
            )), "{selector}: {results:?}");
        }
    }
    let results = process_path(&format!("{path}|nested"));
    assert_eq!(results.len(), 6, "{results:?}");
    assert!(results.contains(&ProcessPathResult::FileErrNotSupported(
        format!("{path}{SUBPATH_SEP}nested/general.keystore"), None,
    )));
    assert!(results.contains(&ProcessPathResult::FileValid(
        format!("{path}{SUBPATH_SEP}nested/event.odl"),
        FileType::Odl { archival_type, odl_sub_type: OdlSubType::Odl },
    )));
    let results = process_path(&format!("{path}|nested/event.odl"));
    assert_eq!(results.len(), 1);
    assert!(matches!(&results[0], ProcessPathResult::FileValid(_, FileType::Odl { .. })));
    assert_eq!(
        format!("{:?}", process_path(&format!("{path}|"))),
        format!("{:?}", process_path(&path)),
    );
    for selector in ["missing", "empty-dir/", "*.log"] {
        assert_eq!(process_path(&format!("{path}|{selector}")), vec![
            ProcessPathResult::FileErrNotExist(format!("{path}|{selector}")),
        ]);
    }
    let results = process_path(&format!("{path}|empty.log"));
    assert_eq!(results.len(), 1);
    assert!(matches!(&results[0], ProcessPathResult::FileErrEmpty(_, _)));
    for selector in ["unsupported.gz", "nested.zip"] {
        let results = process_path(&format!("{path}|{selector}"));
        assert_eq!(results.len(), 1);
        assert!(matches!(&results[0], ProcessPathResult::FileErrNotSupported(_, _)));
    }
    let corrupt = dir.path().join(format!("corrupt.{extension}"));
    std::fs::write(&corrupt, b"not an archive").unwrap();
    let results = process_path(&format!("{}|root.log", path_to_fpath(&corrupt)));
    assert!(!results.is_empty());
    assert!(results.iter().all(|result| matches!(result, ProcessPathResult::FileErr(_, _))));
}

#[test]
fn test_process_path_archive_selection_outer_paths() {
    let dir = create_temp_dir();
    let missing = path_to_fpath(&dir.path().join("missing.zip"));
    let input = format!("{missing}|root.log");
    assert_eq!(process_path(&input), vec![ProcessPathResult::FileErrNotExist(input)]);
    let ordinary = dir.path().join("ordinary.log");
    std::fs::write(&ordinary, b"2000-01-01T00:00:00 log message\n").unwrap();
    let input = format!("{}|root.log", path_to_fpath(&ordinary));
    assert!(matches!(&process_path(&input)[..], [ProcessPathResult::FileErrNotSupported(_, _)]));
    let input = format!("{}|root.log", path_to_fpath(dir.path()));
    assert!(matches!(&process_path(&input)[..], [ProcessPathResult::FileErrNotAFile(_)]));
}

#[cfg(unix)]
#[test]
fn test_process_path_archive_selection_long_component() {
    let dir = create_temp_dir();
    let archive_name = format!("{}.zip", "a".repeat(100));
    let archive_path = dir.path().join(archive_name);
    let member_name = format!("{}.log", "b".repeat(180));
    write_selection_archive(&archive_path, "zip", &[member_name.as_str()]);

    let path = path_to_fpath(&archive_path);
    let results = process_path(&format!("{path}|{member_name}"));
    assert_eq!(
        results,
        vec![ProcessPathResult::FileValid(
            format!("{path}{SUBPATH_SEP}{member_name}"),
            FileType::Text {
                archival_type: FileTypeArchive::Zip,
                encoding_type: FileTypeTextEncoding::Utf8Ascii,
            },
        )],
    );
}

#[cfg(not(windows))]
#[test]
fn test_process_path_archive_selection_filesystem_precedence() {
    let dir = create_temp_dir();
    let archive = dir.path().join("logs.zip");
    write_selection_archive(&archive, "zip", &["root.log"]);
    let literal = dir.path().join("logs.zip|root.log");
    std::fs::write(&literal, b"2000-01-01T00:00:00 literal file\n").unwrap();
    let input = path_to_fpath(&literal);
    assert_eq!(process_path(&input), vec![ProcessPathResult::FileValid(input, FILETYPE_UTF8)]);
    let literal_dir = dir.path().join("logs.zip|nested");
    std::fs::create_dir(&literal_dir).unwrap();
    let child = literal_dir.join("child.log");
    std::fs::write(&child, b"2000-01-01T00:00:00 literal child\n").unwrap();
    assert_eq!(process_path(&path_to_fpath(&literal_dir)), vec![
        ProcessPathResult::FileValid(path_to_fpath(&child), FILETYPE_UTF8),
    ]);
}

#[test]
fn test_process_path_archive_selection_encrypted_zip() {
    let path = "logs/other/test_cases/dtf2-2.log.Deflate.encrypted.zip";
    let results = process_path(&format!("{path}|dtf2-2.log"));
    assert!(matches!(&results[..], [ProcessPathResult::FileErrNotSupported(_, Some(message))]
        if message.contains("encrypted")));
    assert_eq!(process_path(&format!("{path}|missing")), vec![
        ProcessPathResult::FileErrNotExist(format!("{path}|missing")),
    ]);
}

#[test_case("zip", FileTypeArchive::Zip)]
#[test_case("tar", FileTypeArchive::Tar)]
fn test_process_path_archive_discovery_excludes_non_logs(
    extension: &str,
    archival_type: FileTypeArchive,
) {
    let dir = create_temp_dir();
    let archive_path = dir.path().join(format!("logs.{extension}"));
    let path = path_to_fpath(&archive_path);
    let excluded = [
        "general.keystore",
        "microsoftNucleusTelemetryCache.otc-shm",
        "microsoftNucleusTelemetryCache.otc-wal",
        "nested/music.mp3",
    ];
    let text = ["nested/messages.log", "unknown.mystery", "messages"];
    let odl = "nested/messages.odl";
    let data = b"2000-01-01T00:00:00 log message\n";
    let file = std::fs::File::create(&archive_path).unwrap();
    let names = excluded.iter().chain(text.iter()).chain(std::iter::once(&odl));
    if archival_type == FileTypeArchive::Zip {
        let mut builder = ::zip::ZipWriter::new(file);
        for name in names {
            builder.start_file(
                *name,
                ::zip::write::SimpleFileOptions::default()
                    .compression_method(::zip::CompressionMethod::Stored),
            ).unwrap();
            builder.write_all(data).unwrap();
        }
        builder.finish().unwrap();
    } else {
        let mut builder = ::tar::Builder::new(file);
        for name in names {
            let mut header = ::tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append_data(&mut header, *name, &data[..]).unwrap();
        }
        builder.finish().unwrap();
    }
    let mut checks: ProcessPathResults = excluded.iter().map(|name| {
        ProcessPathResult::FileErrNotSupported(format!("{path}{SUBPATH_SEP}{name}"), None)
    }).collect();
    for name in text {
        checks.push(ProcessPathResult::FileValid(
            format!("{path}{SUBPATH_SEP}{name}"),
            FileType::Text { archival_type, encoding_type: FileTypeTextEncoding::Utf8Ascii },
        ));
    }
    checks.push(ProcessPathResult::FileValid(
        format!("{path}{SUBPATH_SEP}{odl}"),
        FileType::Odl { archival_type, odl_sub_type: OdlSubType::Odl },
    ));
    for unparseable_are_text in [true, false] {
        test_process_path_fpath(&path, &checks, unparseable_are_text);
        test_process_path_fpath(&path_to_fpath(dir.path()), &checks, unparseable_are_text);
    }
}

#[test]
fn test_process_path_non_logs_direct_override() {
    let names = [
        FPath::from("general.keystore"),
        FPath::from("microsoftNucleusTelemetryCache.otc-shm"),
        FPath::from("microsoftNucleusTelemetryCache.otc-wal"),
        FPath::from("music.mp3"),
    ];
    let (dir, paths) = create_files_and_tmpdir(&names);
    assert_eq!(paths.len(), names.len());
    let checks: ProcessPathResults = paths.iter().map(|path| {
        ProcessPathResult::FileErrNotSupported(path.clone(), None)
    }).collect();
    for unparseable_are_text in [true, false] {
        test_process_path_fpath(&path_to_fpath(dir.path()), &checks, unparseable_are_text);
        for path in paths.iter() {
            test_process_path_fpath(
                path,
                &[ProcessPathResult::FileValid(path.clone(), FILETYPE_UTF8)],
                unparseable_are_text,
            );
        }
    }
}

#[test]
fn test_process_path_files_log() {
    let checks: ProcessPathResults =
        vec![ProcessPathResult::FileValid(NTF_LOG_EMPTY_FPATH.clone(), NTF_LOG_EMPTY_FILETYPE)];
    test_process_path_ntf(&NTF_LOG_EMPTY, &checks, true);
    test_process_path_ntf(&NTF_LOG_EMPTY, &checks, false);
}

#[test]
fn test_process_path_files_gz() {
    let checks: ProcessPathResults =
        vec![ProcessPathResult::FileValid(NTF_GZ_EMPTY_FPATH.clone(), FILETYPE_UTF8_GZ)];
    test_process_path_ntf(&NTF_GZ_EMPTY, &checks, true);
    test_process_path_ntf(&NTF_GZ_EMPTY, &checks, false);
}

#[test]
fn test_process_path_files_tar() {
    let checks: ProcessPathResults =
        vec![ProcessPathResult::FileValid(NTF_TAR_1BYTE_FILEA_FPATH.clone(), NTF_TAR_1BYTE_FILEA_FILETYPE)];
    test_process_path_ntf(&NTF_TAR_1BYTE, &checks, true);
    test_process_path_ntf(&NTF_TAR_1BYTE, &checks, false);
}

#[test]
fn test_process_path_files_tgz_true() {
    let checks: ProcessPathResults = vec![ProcessPathResult::FileValid(NTF_TGZ_8BYTE_FPATH.clone(), FILETYPE_UTF8)];
    test_process_path_ntf(&NTF_TGZ_8BYTE, &checks, true);
}

#[test]
fn test_process_path_file_nonparseable() {
    // TODO: pass in `file.dll`
    let checks: ProcessPathResults = vec![ProcessPathResult::FileValid(NTF_TGZ_8BYTE_FPATH.clone(), FILETYPE_UTF8)];
    test_process_path_ntf(&NTF_TGZ_8BYTE, &checks, true);
}

#[test]
fn test_process_path_files_not_exist_file() {
    let path: FPath = FPath::from("/THIS/FILE/DOES/NOT/EXIST!");
    let checks: ProcessPathResults = vec![ProcessPathResult::FileErrNotExist(path.clone())];
    test_process_path_fpath(&path, &checks, true);
    test_process_path_fpath(&path, &checks, false);
}

#[test]
fn test_process_path_files_not_exist_dir() {
    let path: FPath = FPath::from("/THIS/DIRECTORY/DOES/NOT/EXIST/");
    let checks: ProcessPathResults = vec![ProcessPathResult::FileErrNotExist(path.clone())];
    test_process_path_fpath(&path, &checks, true);
    test_process_path_fpath(&path, &checks, false);
}

#[test]
fn test_process_path_files_devnull() {
    let fpath: FPath = FPath::from("/dev/null");
    // do not test if path does not exist; avoids failures on unusual platforms
    if !fpath_to_path(&fpath).exists() {
        defo!("Path '{:?}' does not exist, pass test", fpath);
        return;
    }
    let checks: ProcessPathResults = vec![ProcessPathResult::FileErrNotAFile(fpath.clone())];
    test_process_path_fpath(&fpath, &checks, true);
    test_process_path_fpath(&fpath, &checks, false);
}

#[test]
fn test_process_path_files_devzero() {
    let fpath: FPath = FPath::from("/dev/zero");
    // do not test if path does not exist; avoids failures on unusual platforms
    if !fpath_to_path(&fpath).exists() {
        defo!("Path '{:?}' does not exist, pass test", fpath);
        return;
    }
    let checks: ProcessPathResults = vec![ProcessPathResult::FileErrNotAFile(fpath.clone())];
    test_process_path_fpath(&fpath, &checks, true);
    test_process_path_fpath(&fpath, &checks, false);
}

#[test]
fn test_process_path_files_tgz_false() {
    let checks: ProcessPathResults = vec![ProcessPathResult::FileValid(NTF_TGZ_8BYTE_FPATH.clone(), FILETYPE_UTF8)];
    test_process_path_ntf(&NTF_TGZ_8BYTE, &checks, false);
}

#[test]
fn test_process_path_files_dll_false() {
    let checks: ProcessPathResults = vec![ProcessPathResult::FileValid(NTF_TGZ_8BYTE_FPATH.clone(), FILETYPE_UTF8)];
    test_process_path_ntf(&NTF_TGZ_8BYTE, &checks, false);
}

// test directories of files

#[test]
fn test_process_path_dirs_file1() {
    let filenames = &[FPath::from("file1")];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    #[allow(clippy::get_first)]
    let checks: ProcessPathResults =
        vec![ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_UTF8)];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test_case("", FileTypeArchive::Normal; "normal")]
#[test_case(".bz2", FileTypeArchive::Bz2; "bz2")]
#[test_case(".gz", FileTypeArchive::Gz; "gz")]
#[test_case(".lz4", FileTypeArchive::Lz4; "lz4")]
#[test_case(".xz", FileTypeArchive::Xz; "xz")]
fn test_process_path_odl_direct_and_directory(
    suffix: &str,
    archival_type: FileTypeArchive,
) {
    for (extension, odl_sub_type) in [
        ("odl", OdlSubType::Odl),
        ("odlgz", OdlSubType::Odlgz),
        ("odlsent", OdlSubType::Odlsent),
        ("aodl", OdlSubType::Aodl),
    ] {
        let filenames = &[FPath::from(format!("nested/file.{extension}{suffix}"))];
        let (dir, fpaths) = create_files_and_tmpdir(filenames);
        let checks = vec![ProcessPathResult::FileValid(
            fpaths[0].clone(),
            FileType::Odl { archival_type, odl_sub_type },
        )];

        for unparseable_are_text in [true, false] {
            test_process_path_fpath(&fpaths[0], &checks, unparseable_are_text);
            test_process_path_fpath(&path_to_fpath(dir.path()), &checks, unparseable_are_text);
        }
    }
}

fn create_flattened_aul_capture(root: &std::path::Path) {
    let traces = root.join("Persist");
    let timesync = root.join("timesync");
    std::fs::create_dir_all(&traces).unwrap();
    std::fs::create_dir_all(&timesync).unwrap();
    std::fs::write(
        traces.join("0000000000000001.tracev3"),
        b"trace",
    ).unwrap();
    std::fs::write(
        timesync.join("0000000000000001.timesync"),
        b"sync",
    ).unwrap();
}

#[test]
fn test_process_path_aul_layout_is_name_independent() {
    for name in [
        "capture.logarchive",
        "log-collect.logarchive",
        "capture-20261201",
        "a",
    ] {
        let dir = create_temp_dir();
        let root = dir.path().join(name);
        create_flattened_aul_capture(&root);
        let root_fpath = path_to_fpath(&root);
        let expected = ProcessPathResult::FileValidAppleUnifiedLogs {
            diagnostics: root_fpath.clone(),
            uuidtext: root_fpath,
            storage_type: AulStorageType::LogArchive,
            detection: AulDetection::ByTraceTimesync,
        };
        for unparseable_are_text in [true, false] {
            test_process_path_fpath(&path_to_fpath(&root), &[expected.clone()], unparseable_are_text);
            test_process_path_fpath(&path_to_fpath(dir.path()), &[expected.clone()], unparseable_are_text);
        }
    }
}

#[test]
fn test_process_path_aul_layout_requires_trace_file() {
    let dir = create_temp_dir();
    let root = dir.path().join("logarchive");
    let traces = root.join("Persist");
    std::fs::create_dir_all(&traces).unwrap();
    std::fs::write(
        traces.join("._0000000000000001.tracev3"),
        b"apple-double",
    ).unwrap();

    for path in [root, dir.path().to_owned()] {
        process_path(&path_to_fpath(&path),).iter().all(
            |result| !matches!(
                result,
                ProcessPathResult::FileValidAppleUnifiedLogs { .. }
            )
        );
    }
}

#[test]
fn test_process_path_aul_logarchive_expands_recognized_files() {
    let dir = create_temp_dir();
    let root = dir.path().join("log-collect.logarchive");
    create_flattened_aul_capture(&root);
    let extra = root.join("Extra");
    std::fs::create_dir_all(&extra).unwrap();
    std::fs::write(extra.join("diagnosticd.0.log"), b"log").unwrap();
    std::fs::write(extra.join("statistics.0.jsonl"), b"jsonl").unwrap();
    std::fs::write(extra.join("statistics.0.txt"), b"text").unwrap();
    std::fs::write(extra.join("roles.plist"), b"plist").unwrap();
    std::fs::write(extra.join("uuid-data"), b"uuid").unwrap();
    std::fs::write(extra.join("._hidden.log"), b"apple-double").unwrap();

    let root_fpath = path_to_fpath(&root);
    let expected = [
        ProcessPathResult::FileValidAppleUnifiedLogs {
            diagnostics: root_fpath.clone(),
            uuidtext: root_fpath,
            storage_type: AulStorageType::LogArchive,
            detection: AulDetection::ByTraceTimesync,
        },
        ProcessPathResult::FileValid(
            path_to_fpath(&extra.join("diagnosticd.0.log")),
            FILETYPE_UTF8,
        ),
        ProcessPathResult::FileValid(
            path_to_fpath(&extra.join("statistics.0.jsonl")),
            FILETYPE_UTF8,
        ),
        ProcessPathResult::FileValid(
            path_to_fpath(&extra.join("statistics.0.txt")),
            FILETYPE_UTF8,
        ),
    ];

    for unparseable_are_text in [true, false] {
        test_process_path_fpath(&path_to_fpath(&root), &expected, unparseable_are_text);
        test_process_path_fpath(&path_to_fpath(dir.path()), &expected, unparseable_are_text);
    }
}

#[test]
fn test_process_path_aul_in_place_expands_recognized_files() {
    let dir = create_temp_dir();
    let diagnostics = dir.path().join("diagnostics");
    let uuidtext = dir.path().join("uuidtext");
    create_flattened_aul_capture(&diagnostics);
    std::fs::create_dir_all(&uuidtext).unwrap();
    std::fs::write(
        diagnostics.join("Extra.log"),
        b"log",
    ).unwrap();
    std::fs::write(
        diagnostics.join("statistics.jsonl"),
        b"jsonl",
    ).unwrap();
    std::fs::write(
        diagnostics.join("statistics.txt"),
        b"text",
    ).unwrap();
    std::fs::write(
        diagnostics.join("roles.plist"),
        b"plist",
    ).unwrap();
    std::fs::write(
        diagnostics.join("32E83046DDB6A"),
        b"uuid",
    ).unwrap();

    let expected = [
        ProcessPathResult::FileValidAppleUnifiedLogs {
            diagnostics: path_to_fpath(&diagnostics),
            uuidtext: path_to_fpath(&uuidtext),
            storage_type: AulStorageType::InPlace,
            detection: AulDetection::ByTraceTimesync,
        },
        ProcessPathResult::FileValid(
            path_to_fpath(&diagnostics.join("Extra.log")),
            FILETYPE_UTF8,
        ),
        ProcessPathResult::FileValid(
            path_to_fpath(&diagnostics.join("statistics.jsonl")),
            FILETYPE_UTF8,
        ),
        ProcessPathResult::FileValid(
            path_to_fpath(&diagnostics.join("statistics.txt")),
            FILETYPE_UTF8,
        ),
    ];
    for unparseable_are_text in [true, false] {
        test_process_path_fpath(
            &path_to_fpath(&diagnostics),
            &expected,
            unparseable_are_text,
        );
        test_process_path_fpath(
            &path_to_fpath(dir.path()),
            &expected,
            unparseable_are_text,
        );
    }
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_file1_txt1_evtx1_journal1() {
    let filenames = &[
        FPath::from("file1"),
        FPath::from("file2.txt"),
        FPath::from("file3.evtx"),
        FPath::from("file4.journal"),
        FPath::from("file5.dll"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(1).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_EVTX),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_JOURNAL),
        ProcessPathResult::FileErrNotSupported(fpaths.get(4).unwrap().clone(), None),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_gz1_tar1_txt1_journal1() {
    let filenames = &[
        FPath::from("file1.gz"),
        FPath::from("file2.tar"),
        FPath::from("file3.txt"),
        FPath::from("file4.journal"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_UTF8_GZ),
        // no .tar file in results
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_JOURNAL),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_dirA_fileA1() {
    let filenames = &[FPath::from(
        "dirA/fileA1.txt",
    )];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults =
        vec![ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_UTF8)];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_dirABC_files3() {
    let filenames = &[
        FPath::from("file1.txt"),
        FPath::from("dirA/fileA1.txt"),
        FPath::from("dirA/fileA2.gz"),
        FPath::from("dirB/"),
        FPath::from("dirC/"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(1).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_UTF8_GZ),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
fn test_process_path_dirs_dirABC_files6() {
    let filenames = &[
        FPath::from("dirA1/dirA2/fileA12.tar"),
        FPath::from("dirB/fileB1.gz"),
        FPath::from("dirB/fileB2.xz"),
        FPath::from("dirB/fileB3.xz.tar"),
        FPath::from("dirB/fileB4.tar.xz"),
        FPath::from("dirC/fileC1.tgz"),
        FPath::from("dirC/fileC2.journal"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        // fileA12.tar will not be in results
        ProcessPathResult::FileValid(fpaths.get(1).unwrap().clone(), FILETYPE_UTF8_GZ),
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_UTF8_XZ),
        // fileB3.xz.tar will not be in results
        // fileB4.tar.xz will not be in results
        ProcessPathResult::FileErrNotSupported(fpaths.get(5).unwrap().clone(), None),
        ProcessPathResult::FileValid(fpaths.get(6).unwrap().clone(), FILETYPE_JOURNAL),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_dirAB_files4() {
    let filenames = &[
        FPath::from("dirA1/system@f2e8a336aa58640aa39cac58b6ffc7e7-0000000000294e62-0d05dc1215b8e84c.journal"),
        FPath::from("dirB/picture.bmp"),
        FPath::from("dirB/picture.png"),
        FPath::from("dirB/this.crazy.file.name.has.many.extensions.chars.within.the.name"),
        FPath::from("dirB/fileB.evtx"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_JOURNAL),
        ProcessPathResult::FileErrNotSupported(fpaths.get(1).unwrap().clone(), None),
        ProcessPathResult::FileErrNotSupported(fpaths.get(2).unwrap().clone(), None),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_UTF8),
        ProcessPathResult::FileValid(fpaths.get(4).unwrap().clone(), FILETYPE_EVTX),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, true);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_dirs_dirAB_files4_false() {
    let filenames = &[
        FPath::from("dirA1/system@f2e8a336aa58640aa39cac58b6ffc7e7-0000000000294e62-0d05dc1215b8e84c.journal"),
        FPath::from("dirB/picture.bmp"),
        FPath::from("dirB/picture.png"),
        FPath::from("dirB/this.crazy.file.name.has.many.extensions.chars.within.the.name"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_JOURNAL),
        ProcessPathResult::FileErrNotSupported(fpaths.get(1).unwrap().clone(), None),
        ProcessPathResult::FileErrNotSupported(fpaths.get(2).unwrap().clone(), None),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_UTF8),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_evtx_gz_lz4_xz() {
    let filenames = &[
        FPath::from("dirA/user.evtx"),
        FPath::from("dirA/user.evtx.gz"),
        FPath::from("dirA/user.evtx.lz4"),
        FPath::from("dirA/user.evtx.xz"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_EVTX),
        ProcessPathResult::FileValid(fpaths.get(1).unwrap().clone(), FILETYPE_EVTX_GZ),
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_EVTX_LZ4),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_EVTX_XZ),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

#[test]
#[allow(clippy::get_first)]
fn test_process_path_journal_gz_lz4_xz() {
    let filenames = &[
        FPath::from("dirA/user.journal"),
        FPath::from("dirA/user.journal.gz"),
        FPath::from("dirA/user.journal.lz4"),
        FPath::from("dirA/user.journal.xz"),
    ];
    let (dir, fpaths) = create_files_and_tmpdir(filenames);

    let checks: ProcessPathResults = vec![
        ProcessPathResult::FileValid(fpaths.get(0).unwrap().clone(), FILETYPE_JOURNAL),
        ProcessPathResult::FileValid(fpaths.get(1).unwrap().clone(), FILETYPE_JOURNAL_GZ),
        ProcessPathResult::FileValid(fpaths.get(2).unwrap().clone(), FILETYPE_JOURNAL_LZ4),
        ProcessPathResult::FileValid(fpaths.get(3).unwrap().clone(), FILETYPE_JOURNAL_XZ),
    ];

    test_process_path_fpath(&path_to_fpath(dir.path()), &checks, false);
}

fn test_process_path_tar(
    path: &FPath,
    checks: &[ProcessPathResult],
    unparseable_are_text: bool,
) {
    defn!("test_process_path_tar({:?}, …, {:?})", path, unparseable_are_text);
    for check in checks.iter() {
        defo!("check {:?}", check);
    }
    let results = process_path_tar(path, unparseable_are_text);
    for result in results.iter() {
        defo!("result {:?}", result);
    }
    // basic comparison
    defo!("There are {} results and {} checks", results.len(), checks.len());
    assert_eq!(results.len(), checks.len(), "results and checks have different lengths!");
    // are all `checks` in `results`?
    for check in checks.iter() {
        assert!(
            results.contains(check),
            "\nprocess_path({:?})\n  the check {:?}\n  is not contained in the results:\n       {:?}\n",
            path,
            check,
            results,
        );
        defo!("found check {:?}", check);
    }
    // are all `results` in `checks`?
    for result in results.iter() {
        assert!(
            checks.contains(result),
            "\nprocess_path({:?})\n  the result {:?}\n  is not contained in the checks:\n       {:?}\n",
            path,
            result,
            &checks,
        );
        defo!("found result {:?}", result);
    }
    defx!();
}

#[test]
fn test_process_path_tar_tar1_file_a() {
    let check: ProcessPathResults =
        vec![ProcessPathResult::FileValid(NTF_TAR_8BYTE_FILEA_FPATH.clone(), NTF_TAR_8BYTE_FILEA_FILETYPE)];
    defñ!();
    test_process_path_tar(&NTF_TAR_8BYTE_FPATH, &check, true);
    test_process_path_tar(&NTF_TAR_8BYTE_FPATH, &check, false);
}

#[test]
fn test_process_path_tar_tar1_file_ab() {
    let check: ProcessPathResults = vec![
        ProcessPathResult::FileValid(NTF_TAR_AB_FILEA_FPATH.clone(), NTF_TAR_AB_FILEA_FILETYPE),
        ProcessPathResult::FileValid(NTF_TAR_AB_FILEB_FPATH.clone(), NTF_TAR_AB_FILEB_FILETYPE),
    ];
    defñ!();
    test_process_path_tar(&NTF_TAR_AB_FPATH, &check, true);
    test_process_path_tar(&NTF_TAR_AB_FPATH, &check, false);
}

#[test]
fn test_process_path_tar_tar1_file_abcdefghi() {
    let check: ProcessPathResults = vec![
        // fileABCDEFGHI.tar|fileA.evtx
        ProcessPathResult::FileValid(NTF_TAR_ABCDEFGHI_FILEA_FPATH.clone(), NTF_TAR_ABCDEFGHI_FILEA_FILETYPE),
        // fileABCDEFGHI.tar|fileB.journal
        ProcessPathResult::FileValid(NTF_TAR_ABCDEFGHI_FILEB_FPATH.clone(), NTF_TAR_ABCDEFGHI_FILEB_FILETYPE),
        // fileABCDEFGHI.tar|fileC.utmp
        ProcessPathResult::FileValid(NTF_TAR_ABCDEFGHI_FILEC_FPATH.clone(), NTF_TAR_ABCDEFGHI_FILEC_FILETYPE),
        // fileABCDEFGHI.tar|fileD.txt
        ProcessPathResult::FileValid(NTF_TAR_ABCDEFGHI_FILED_FPATH.clone(), NTF_TAR_ABCDEFGHI_FILED_FILETYPE),
        // fileABCDEFGHI.tar|fileE.evtx.gz
        ProcessPathResult::FileErrNotSupported(NTF_TAR_ABCDEFGHI_FILEE_FPATH.clone(), None),
        // fileABCDEFGHI.tar|fileF.journal.xz
        ProcessPathResult::FileErrNotSupported(NTF_TAR_ABCDEFGHI_FILEF_FPATH.clone(), None),
        // fileABCDEFGHI.tar|fileG.txt.xz
        ProcessPathResult::FileErrNotSupported(NTF_TAR_ABCDEFGHI_FILEG_FPATH.clone(), None),
        // fileABCDEFGHI.tar|fileH.txt.tar
        ProcessPathResult::FileErrNotSupported(NTF_TAR_ABCDEFGHI_FILEH_FPATH.clone(), None),
        // fileABCDEFGHI.tar|fileI
        ProcessPathResult::FileValid(NTF_TAR_ABCDEFGHI_FILEI_FPATH.clone(), NTF_TAR_ABCDEFGHI_FILEI_FILETYPE),
        // TODO: add known ignored file; `fileJ.dll`
    ];
    defñ!();
    test_process_path_tar(&NTF_TAR_ABCDEFGHI_FPATH, &check, true);
    test_process_path_tar(&NTF_TAR_ABCDEFGHI_FPATH, &check, false);
}

#[test]
fn test_process_path_tar_dir_tar1_file_abcdefghi() {
    defn!();

    // need to copy the tar file to a temporary directory
    // and then replace the `NTF_TAR_ABCDEFGHI_FILE*_FPATH` variables
    // with the new temporary directory
    // the tar file `NTF_TAR_ABCDEFGHI_FPATH` will be at `/tmp/ntf-abcdefghi.tar` and the preceding
    // path needs to include to the temporary directory,
    // e.g. `/tmp/tmp.dir.1Baer3/ntf-abcdefghi.tar`
    // and each "subpath" needs to go from `/tmp/ntf-abcdefghi.tar|fileA` to
    // path `/tmp/tmp.dir.1Baer3/ntf-abcdefghi.tar|fileA`

    defo!("NTF_TAR_ABCDEFGHI {:?}", NTF_TAR_ABCDEFGHI.path());
    let replace1 = NTF_TAR_ABCDEFGHI
        .path()
        .parent()
        .unwrap();
    let replace1_fpath = path_to_fpath(replace1);
    defo!("replace1          {:?}", replace1_fpath);
    let tmpdir = create_temp_dir();
    defo!("tmpdir            {:?}", tmpdir.path());
    let tmpdir_fpath = &path_to_fpath(tmpdir.path());
    let dest = tmpdir.path().join(
        NTF_TAR_ABCDEFGHI
            .path()
            .file_name()
            .unwrap_or_default(),
    );
    defo!("dest              {:?}", dest);
    if let Err(err) = copy(NTF_TAR_ABCDEFGHI.path(), dest) {
        panic!("Failed to copy {:?} to {:?}: {}", NTF_TAR_ABCDEFGHI.path(), tmpdir.path(), err);
    }

    let check: ProcessPathResults = vec![
        // fileABCDEFGHI.tar|fileA.evtx
        ProcessPathResult::FileValid(
            NTF_TAR_ABCDEFGHI_FILEA_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            NTF_TAR_ABCDEFGHI_FILEA_FILETYPE,
        ),
        // fileABCDEFGHI.tar|fileB.journal
        ProcessPathResult::FileValid(
            NTF_TAR_ABCDEFGHI_FILEB_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            NTF_TAR_ABCDEFGHI_FILEB_FILETYPE,
        ),
        // fileABCDEFGHI.tar|fileC.utmp
        ProcessPathResult::FileValid(
            NTF_TAR_ABCDEFGHI_FILEC_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            NTF_TAR_ABCDEFGHI_FILEC_FILETYPE,
        ),
        // fileABCDEFGHI.tar|fileD.txt
        ProcessPathResult::FileValid(
            NTF_TAR_ABCDEFGHI_FILED_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            NTF_TAR_ABCDEFGHI_FILED_FILETYPE,
        ),
        // fileABCDEFGHI.tar|fileE.evtx.gz
        ProcessPathResult::FileErrNotSupported(
            NTF_TAR_ABCDEFGHI_FILEE_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            None,
        ),
        // fileABCDEFGHI.tar|fileF.journal.xz
        ProcessPathResult::FileErrNotSupported(
            NTF_TAR_ABCDEFGHI_FILEF_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            None,
        ),
        // fileABCDEFGHI.tar|fileG.txt.xz
        ProcessPathResult::FileErrNotSupported(
            NTF_TAR_ABCDEFGHI_FILEG_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            None,
        ),
        // fileABCDEFGHI.tar|fileH.txt.tar
        ProcessPathResult::FileErrNotSupported(
            NTF_TAR_ABCDEFGHI_FILEH_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            None,
        ),
        // fileABCDEFGHI.tar|fileI
        ProcessPathResult::FileValid(
            NTF_TAR_ABCDEFGHI_FILEI_FPATH
                .clone()
                .replacen(&replace1_fpath, tmpdir_fpath, 1),
            NTF_TAR_ABCDEFGHI_FILEI_FILETYPE,
        ),
    ];

    test_process_path_fpath(tmpdir_fpath, &check, true);
}
