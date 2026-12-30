// src/tests/fixedstruct_tests.rs
// …

//! tests for `fixedstruct.rs`

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::too_many_arguments)]

use std::str; // for `from_utf8`
use std::sync::LazyLock;

use ::chrono::{
    DateTime,
    FixedOffset,
    Utc,
};
use ::more_asserts::{
    assert_gt,
    assert_lt,
};
#[allow(unused_imports)]
use ::si_trace_print::{
    defn,
    defo,
    defx,
    defñ,
};
use ::test_case::test_case;

use crate::common::FileOffset;
use crate::data::datetime::{
    DateTimeL,
    DateTimeLOpt,
    ymdhms,
    ymdhmsm,
};
use crate::data::fixedstruct::{
    ENTRY_SZ_MAX,
    FixedStruct,
    FixedStructDynPtr,
    FixedStructType,
    InfoAsBytes,
    Score,
    TIMEVAL_SZ_MAX,
    buffer_to_fixedstructptr,
    convert_datetime_tvpair,
    convert_tvpair_to_datetime,
    freebsd,
    freebsd_x8664,
    linux_arm64aarch64,
    linux_x86,
    netbsd_x8632,
    netbsd_x8664,
    openbsd_x86,
    openbsd_x8664,
    tv_pair_type,
    tv_sec_type,
    tv_usec_type,
};
use crate::readers::blockreader::{
    BlockOffset,
    BlockSz,
};
use crate::tests::common::{
    FO_0,
    FREEBSD_FUTX_FPATH,
    FREEBSD_FUTX_TV,
    FREEBSD_X8664_UTMPX_BUFFER1,
    LINUX_ARM64AARCH64_LASTLOG_BUFFER1,
    LINUX_ARM64AARCH64_UTMPX_BUFFER1,
    LINUX_X86_ACCT_BUFFER1,
    LINUX_X86_ACCT_V3_BUFFER1,
    LINUX_X86_LASTLOG_BUFFER1,
    LINUX_X86_UTMPX_BUFFER_00,
    LINUX_X86_UTMPX_BUFFER_FF,
    LINUX_X86_UTMPX_BUFFER1,
    LINUX_X86_UTMPX_BUFFER2,
    NETBSD_X8632_ACCT_BUFFER1,
    NETBSD_X8632_LASTLOGX_BUFFER1,
    NETBSD_X8632_UTMPX_BUFFER1,
    NETBSD_X8664_LASTLOG_BUFFER1,
    NETBSD_X8664_LASTLOGX_BUFFER1,
    NETBSD_X8664_UTMP_BUFFER1,
    NETBSD_X8664_UTMPX_BUFFER1,
    OPENBSD_BADLOGIN_FO,
    OPENBSD_BADLOGIN_FPATH,
    OPENBSD_BADLOGIN_SPARSE_DATA,
    OPENBSD_BADLOGIN_TV,
    OPENBSD_X86_LASTLOG_BUFFER1,
    OPENBSD_X86_UTMP_BUFFER1,
    PFSENSE_FUTX_FPATH,
    PFSENSE_FUTX_TV,
};

/// fileoffset for `UTMPX2`
const UTMPX2_FO2: FileOffset = linux_x86::UTMPX_SZ_FO;

#[allow(dead_code)]
static UTMPX2_PTR: LazyLock<FixedStructDynPtr> = LazyLock::new(||
    buffer_to_fixedstructptr(&LINUX_X86_UTMPX_BUFFER2, FixedStructType::Fs_Linux_x86_Utmpx,).unwrap());
static UTMPX2: LazyLock<FixedStruct> = LazyLock::new(||
    FixedStruct::new(UTMPX2_FO2, &FO_0, &LINUX_X86_UTMPX_BUFFER2, FixedStructType::Fs_Linux_x86_Utmpx).unwrap());
static UTMPX2_DT: LazyLock<DateTimeL> = LazyLock::new(|| ymdhmsm(&FO_0, 2020, 1, 1, 12, 0, 2, 123636));
#[allow(dead_code)]
static LINUX_X86_LASTLOG_1ENTRY_PTR: LazyLock<FixedStructDynPtr> = LazyLock::new(||
    buffer_to_fixedstructptr(&LINUX_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_x86_Lastlog,).unwrap());

#[test_case(
    ymdhmsm(&FO_0, 2030, 1, 2, 0, 12, 13, 999999), 1893543133, 999999
)]
#[test_case(
    ymdhmsm(&FO_0, 2023, 2, 28, 6, 41, 15, 1345), 1677566475, 1345
)]
#[test_case(
    ymdhms(&FO_0, 1970, 1, 1, 0, 0, 0), 0, 0
)]
fn test_convert_convert_datetime_tvpair(
    dt: DateTimeL,
    expect_tv_sec: tv_sec_type,
    expect_tv_usec: tv_usec_type,
) {
    defn!("test_convert_datetime_tvpair({})", &dt);
    let tv_pair_ = convert_datetime_tvpair(&dt);
    assert_eq!(tv_pair_.0, expect_tv_sec, "tv_sec actual {} expected {}", tv_pair_.0, expect_tv_sec);
    assert_eq!(tv_pair_.1, expect_tv_usec, "tv_usec actual {} expected {}", tv_pair_.1, expect_tv_usec);
    defx!();
}

#[test_case(
    1893543133, 999999, FO_0,
    Some(ymdhmsm(&FO_0, 2030, 1, 2, 0, 12, 13, 999999)))
]
#[test_case(
    1677566475, 1345, FO_0,
    Some(ymdhmsm(&FO_0, 2023, 2, 28, 6, 41, 15, 1345)))
]
#[test_case(
    0, 0, FO_0,
    Some(ymdhms(&FO_0, 1970, 1, 1, 0, 0, 0)))
]
#[test_case(
    tv_sec_type::MAX,
    tv_usec_type::MAX,
    FO_0,
    None
)]
#[test_case(
    tv_sec_type::MIN,
    tv_usec_type::MIN,
    FO_0,
    None
)]
fn test_convert_tvpair_to_datetime(
    tv_sec: tv_sec_type,
    tv_usec: tv_usec_type,
    fo: FixedOffset,
    expect_dt: DateTimeLOpt,
) {
    defn!("test_convert_tvpair_to_datetime(tv_sec = {}, tv_usec = {}, …)", tv_sec, tv_usec);
    let dt_actual = convert_tvpair_to_datetime(tv_pair_type(tv_sec, tv_usec), &fo);
    defo!("dt_actual = {:?}", dt_actual);
    match expect_dt {
        Some(expect_val) => {
            let d_val = dt_actual.unwrap();
            assert_eq!(d_val, expect_val, "convert_tvpair_to_datetime returned {:?}, expected {:?}", d_val, expect_val,);
        }
        None => {
            assert!(dt_actual.is_err(), "convert_tvpair_to_datetime result {:?}, expected Err", dt_actual,);
        }
    }
    defx!();
}

#[test_case(FixedStructType::Fs_Freebsd_Futx, false)]
#[test_case(FixedStructType::Fs_Freebsd_x8664_Utmpx, false)]
#[test_case(FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog, false)]
#[test_case(FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx, false)]
#[test_case(FixedStructType::Fs_Linux_x86_Acct, true)]
#[test_case(FixedStructType::Fs_Linux_x86_Acct_v3, true)]
#[test_case(FixedStructType::Fs_Linux_x86_Lastlog, true)]
#[test_case(FixedStructType::Fs_Linux_x86_Utmpx, true)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Acct, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Lastlogx, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Utmpx, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Lastlog, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Lastlogx, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Utmp, false)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Utmpx, false)]
#[test_case(FixedStructType::Fs_Openbsd_x8664_Badlogin, false)]
#[test_case(FixedStructType::Fs_Openbsd_x86_Lastlog, false)]
#[test_case(FixedStructType::Fs_Openbsd_x86_Utmp, false)]
fn test_tv_pair_from_buffer_extreme_bytes(
    fixedstructtype: FixedStructType,
    expect_extreme_some: bool,
) {
    let size = fixedstructtype.size_tv();
    assert_eq!(
        fixedstructtype.tv_pair_from_buffer(&[0x00; TIMEVAL_SZ_MAX][..size]),
        Some(tv_pair_type(0, 0)),
        "{:?} zero timestamp", fixedstructtype,
    );
    assert_eq!(
        fixedstructtype.tv_pair_from_buffer(&[0x7F; TIMEVAL_SZ_MAX][..size]).is_some(),
        expect_extreme_some,
        "{:?} 0x7F timestamp", fixedstructtype,
    );
    assert_eq!(
        fixedstructtype.tv_pair_from_buffer(&[0x80; TIMEVAL_SZ_MAX][..size]).is_some(),
        expect_extreme_some,
        "{:?} 0x80 timestamp", fixedstructtype,
    );
}

#[test_case(
    FixedStructType::Fs_Freebsd_Futx,
    1_798_437_027, 123_456,
    Some(tv_pair_type(1_798_437_027, 123_456));
    "futx valid"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_Futx,
    DateTime::<Utc>::MAX_UTC.timestamp(), 999_999,
    Some(tv_pair_type(DateTime::<Utc>::MAX_UTC.timestamp(), 999_999));
    "futx MAX_UTC"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_Futx,
    DateTime::<Utc>::MAX_UTC.timestamp() + 1, 0,
    None;
    "futx MAX_UTC + 1"
)]
#[test_case(
    FixedStructType::Fs_Openbsd_x8664_Badlogin,
    1_798_437_027, 0,
    Some(tv_pair_type(1_798_437_027, 0));
    "badlogin valid"
)]
#[test_case(
    FixedStructType::Fs_Openbsd_x8664_Badlogin,
    DateTime::<Utc>::MAX_UTC.timestamp(), 0,
    Some(tv_pair_type(DateTime::<Utc>::MAX_UTC.timestamp(), 0));
    "badlogin MAX_UTC"
)]
#[test_case(
    FixedStructType::Fs_Openbsd_x8664_Badlogin,
    DateTime::<Utc>::MAX_UTC.timestamp() + 1, 0,
    None;
    "badlogin MAX_UTC + 1"
)]
#[test_case(
    FixedStructType::Fs_Openbsd_x8664_Badlogin,
    DateTime::<Utc>::MIN_UTC.timestamp(), 0,
    Some(tv_pair_type(DateTime::<Utc>::MIN_UTC.timestamp(), 0));
    "badlogin MIN_UTC"
)]
#[test_case(
    FixedStructType::Fs_Openbsd_x8664_Badlogin,
    DateTime::<Utc>::MIN_UTC.timestamp() - 1, 0,
    None;
    "badlogin MIN_UTC - 1"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_x8664_Utmpx,
    DateTime::<Utc>::MAX_UTC.timestamp(), 999_999,
    Some(tv_pair_type(DateTime::<Utc>::MAX_UTC.timestamp(), 999_999));
    "freebsd utmpx MAX_UTC"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_x8664_Utmpx,
    DateTime::<Utc>::MAX_UTC.timestamp() + 1, 0,
    None;
    "freebsd utmpx MAX_UTC + 1"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_x8664_Utmpx,
    DateTime::<Utc>::MIN_UTC.timestamp(), 0,
    Some(tv_pair_type(DateTime::<Utc>::MIN_UTC.timestamp(), 0));
    "freebsd utmpx MIN_UTC"
)]
#[test_case(
    FixedStructType::Fs_Freebsd_x8664_Utmpx,
    DateTime::<Utc>::MIN_UTC.timestamp() - 1, 0,
    None;
    "freebsd utmpx MIN_UTC - 1"
)]
#[test_case(
    FixedStructType::Fs_Netbsd_x8664_Lastlog,
    DateTime::<Utc>::MAX_UTC.timestamp(), 0,
    Some(tv_pair_type(DateTime::<Utc>::MAX_UTC.timestamp(), 0));
    "netbsd lastlog MAX_UTC"
)]
#[test_case(
    FixedStructType::Fs_Netbsd_x8664_Lastlog,
    DateTime::<Utc>::MAX_UTC.timestamp() + 1, 0,
    None;
    "netbsd lastlog MAX_UTC + 1"
)]
#[test_case(
    FixedStructType::Fs_Netbsd_x8664_Lastlog,
    DateTime::<Utc>::MIN_UTC.timestamp(), 0,
    Some(tv_pair_type(DateTime::<Utc>::MIN_UTC.timestamp(), 0));
    "netbsd lastlog MIN_UTC"
)]
#[test_case(
    FixedStructType::Fs_Netbsd_x8664_Lastlog,
    DateTime::<Utc>::MIN_UTC.timestamp() - 1, 0,
    None;
    "netbsd lastlog MIN_UTC - 1"
)]
fn test_tv_pair_from_buffer_bounds(
    fixedstructtype: FixedStructType,
    tv_sec: tv_sec_type,
    tv_usec: tv_usec_type,
    expect: Option<tv_pair_type>,
) {
    let mut buf = [0u8; TIMEVAL_SZ_MAX];
    match fixedstructtype {
        FixedStructType::Fs_Freebsd_Futx => {
            let micros = u64::try_from(tv_sec).unwrap() * 1_000_000 + u64::try_from(tv_usec).unwrap();
            buf[..8].copy_from_slice(&micros.to_be_bytes());
        }
        FixedStructType::Fs_Openbsd_x8664_Badlogin => {
            buf[..8].copy_from_slice(&tv_sec.to_le_bytes());
        }
        FixedStructType::Fs_Freebsd_x8664_Utmpx => {
            buf[..8].copy_from_slice(&tv_sec.to_ne_bytes());
            buf[8..16].copy_from_slice(&tv_usec.to_ne_bytes());
        }
        FixedStructType::Fs_Netbsd_x8664_Lastlog => {
            buf[..8].copy_from_slice(&tv_sec.to_ne_bytes());
        }
        _ => unreachable!("unexpected type {:?}", fixedstructtype),
    }
    assert_eq!(
        fixedstructtype.tv_pair_from_buffer(&buf[..fixedstructtype.size_tv()]),
        expect,
        "{:?} ({}, {})", fixedstructtype, tv_sec, tv_usec,
    );
}

#[test]
fn test_fixedstructptr_new_00() {
    if buffer_to_fixedstructptr(&[0; linux_x86::UTMPX_SZ], FixedStructType::Fs_Linux_x86_Utmpx).is_some() {
        panic!("passed 0x00 bytes, should have failed");
    };
}

#[test]
fn test_fixedstructptr_new_FF() {
    if buffer_to_fixedstructptr(&[0xFF; linux_x86::UTMPX_SZ], FixedStructType::Fs_Linux_x86_Utmpx).is_some() {
        panic!("passed 0xFF bytes, should have failed");
    };
}

#[test]
fn test_fixedstructptr_new_toosmall() {
    if buffer_to_fixedstructptr(&[0; 1], FixedStructType::Fs_Linux_x86_Utmpx).is_some() {
        panic!("passed 1 byte, should have failed");
    }
}

#[test]
fn test_FixedStruct_new_00() {
    if FixedStruct::new(0, &FO_0, &[0; linux_x86::UTMPX_SZ], FixedStructType::Fs_Linux_x86_Utmpx).is_ok() {
        panic!("passed 0x00 bytes, should have failed to create FixedStruct");
    }
}

#[test]
fn test_FixedStruct_new_FF() {
    if FixedStruct::new(0, &FO_0, &[0xFF; linux_x86::UTMPX_SZ], FixedStructType::Fs_Linux_x86_Utmpx).is_ok() {
        panic!("passed 0xFF bytes, should have failed to create FixedStruct");
    }
}

#[test]
fn test_FixedStruct_helpers() {
    const BSZ20: BlockSz = 20;
    const BSZ_U: usize = BSZ20 as usize;
    assert_eq!(UTMPX2.blockoffset_begin(BSZ20), ((UTMPX2_FO2 as usize) / BSZ_U) as BlockOffset, "blockoffset_begin");
    let sz_fo: FileOffset = linux_x86::UTMPX_SZ as FileOffset;
    assert_eq!(
        UTMPX2.blockoffset_end(BSZ20),
        (((sz_fo + UTMPX2_FO2) as usize) / BSZ_U) as BlockOffset,
        "blockoffset_end"
    );
    assert_eq!(UTMPX2.fileoffset_begin(), UTMPX2_FO2, "fileoffset_begin");
    assert_eq!(UTMPX2.fileoffset_end(), sz_fo + UTMPX2_FO2, "fileoffset_end");
    assert_eq!(UTMPX2.tv_pair(), &tv_pair_type(1577880002, 123636), "tv_pair");
}

#[test]
fn test_FixedStruct_dt() {
    assert_eq!(UTMPX2.dt(), &*UTMPX2_DT, "dt");
}

/// Preserve the file offset: badlogin derives the UID from the slot number.
fn fixture_entry(bytes: &[u8], offset: FileOffset, ty: FixedStructType) -> FixedStruct {
    let start = usize::try_from(offset).unwrap();
    FixedStruct::new(offset, &FO_0, &bytes[start..start + ty.size()], ty).unwrap()
}

#[test_case(
    &UTMPX2, tv_pair_type(1_577_880_002, 123_636),
    "ut_type USER_PROCESS", "ut_xtime 1577880002.123636"; "linux utmpx"
)]
#[test_case(
    &fixture_entry(&std::fs::read(&*PFSENSE_FUTX_FPATH).unwrap(), 0, FixedStructType::Fs_Freebsd_Futx),
    PFSENSE_FUTX_TV, "fu_type USER_PROCESS fu_tv 1798438497.024483",
    "fu_id 0x7074732f30000000 fu_pid 68467"; "pfsense futx"
)]
#[test_case(
    &fixture_entry(&std::fs::read(&*FREEBSD_FUTX_FPATH).unwrap(), 0, FixedStructType::Fs_Freebsd_Futx),
    FREEBSD_FUTX_TV, "fu_type USER_PROCESS fu_tv 1798436136.151565",
    "fu_id 0x7074732f30000000 fu_pid 873"; "freebsd futx"
)]
#[test_case(
    &fixture_entry(&std::fs::read(&*OPENBSD_BADLOGIN_FPATH).unwrap(), OPENBSD_BADLOGIN_FO, FixedStructType::Fs_Openbsd_x8664_Badlogin),
    OPENBSD_BADLOGIN_TV, "uid 1000 bl_line 'ttyp0' bl_name 'foo'", "count 4"; "openbsd badlogin"
)]
#[test_case(
    &fixture_entry(&OPENBSD_BADLOGIN_SPARSE_DATA, 3 * openbsd_x8664::BADLOGIN_SZ_FO, FixedStructType::Fs_Openbsd_x8664_Badlogin),
    OPENBSD_BADLOGIN_TV, "uid 3 bl_line 'tty00'", "bl_time 1798437027 count 0"; "openbsd count reset"
)]
fn test_FixedStruct_as_bytes(
    entry: &FixedStruct,
    expected_time: tv_pair_type,
    expected_prefix: &str,
    expected_field: &str,
) {
    defn!("entry {:?}", entry.fixedstructtype);
    assert_eq!(*entry.tv_pair(), expected_time);
    let mut buffer: [u8; ENTRY_SZ_MAX * 2] = [0; ENTRY_SZ_MAX * 2];
    let (len, beg, end) = match entry.as_bytes(&mut buffer) {
        InfoAsBytes::Ok(len, beg, end) => (len, beg, end),
        InfoAsBytes::Fail(at) => panic!("as_bytes failed at {at}"),
    };
    assert_lt!(beg, end, "datetime range");
    assert!(end <= len);
    if entry.fixedstructtype == FixedStructType::Fs_Linux_x86_Utmpx {
        assert_gt!(len, 100, "len");
        assert_gt!(beg, 100, "beg");
        assert_lt!(end, 200, "end");
    }
    let line = str::from_utf8(&buffer[..len]).unwrap();
    assert!(line.starts_with(expected_prefix), "{line:?}");
    assert!(line.contains(expected_field), "{line:?}");
    defx!("{:?}", line);
}

#[test]
fn test_buffer_to_fixedstructptr_00() {
    let entry = buffer_to_fixedstructptr(&LINUX_X86_UTMPX_BUFFER_00, FixedStructType::Fs_Linux_x86_Utmpx);
    assert!(entry.is_none(), "buffer_to_fixedstructptr 0x00");
}

#[test]
fn test_buffer_to_fixedstructptr_FF() {
    let entry = buffer_to_fixedstructptr(&LINUX_X86_UTMPX_BUFFER_FF, FixedStructType::Fs_Linux_x86_Utmpx);
    assert!(entry.is_none(), "buffer_to_fixedstructptr 0xFF");
}

#[test_case(&FREEBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Freebsd_x8664_Utmpx)]
#[test_case(&LINUX_ARM64AARCH64_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog)]
#[test_case(&LINUX_ARM64AARCH64_UTMPX_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx)]
#[test_case(&LINUX_X86_ACCT_BUFFER1, FixedStructType::Fs_Linux_x86_Acct)]
#[test_case(&LINUX_X86_ACCT_V3_BUFFER1, FixedStructType::Fs_Linux_x86_Acct_v3)]
#[test_case(&LINUX_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_x86_Lastlog)]
#[test_case(&LINUX_X86_UTMPX_BUFFER1, FixedStructType::Fs_Linux_x86_Utmpx)]
#[test_case(&NETBSD_X8632_ACCT_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Acct)]
#[test_case(&NETBSD_X8632_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Lastlogx)]
#[test_case(&NETBSD_X8632_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Utmpx)]
#[test_case(&NETBSD_X8664_LASTLOG_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlog)]
#[test_case(&NETBSD_X8664_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlogx)]
#[test_case(&NETBSD_X8664_UTMP_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmp)]
#[test_case(&NETBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmpx)]
#[test_case(&OPENBSD_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Openbsd_x86_Lastlog)]
#[test_case(&OPENBSD_X86_UTMP_BUFFER1, FixedStructType::Fs_Openbsd_x86_Utmp)]
fn test_buffer_to_fixedstructptr(
    buffer: &[u8],
    fixedstructtype: FixedStructType,
) {
    let entry = buffer_to_fixedstructptr(buffer, fixedstructtype);
    assert!(
        entry.is_some(),
        "buffer_to_fixedstructptr failed to create {:?}, buffer size {}",
        fixedstructtype,
        buffer.len(),
    );
}

#[test_case(&FREEBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Freebsd_x8664_Utmpx, 0, Some(-22))]
#[test_case(&FREEBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Freebsd_x8664_Utmpx, 10, Some(-12))]
#[test_case(&FREEBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Freebsd_x8664_Utmpx, 22, Some(0); "retains a zero score")]
#[test_case(&LINUX_ARM64AARCH64_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog, 0, Some(66))]
#[test_case(&LINUX_ARM64AARCH64_UTMPX_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx, 0, Some(122))]
#[test_case(&LINUX_X86_ACCT_BUFFER1, FixedStructType::Fs_Linux_x86_Acct, 0, Some(48))]
#[test_case(&LINUX_X86_ACCT_V3_BUFFER1, FixedStructType::Fs_Linux_x86_Acct_v3, 0, Some(-75))]
#[test_case(&LINUX_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_x86_Lastlog, 0, Some(60))]
#[test_case(&LINUX_X86_UTMPX_BUFFER1, FixedStructType::Fs_Linux_x86_Utmpx, 0, Some(119))]
#[test_case(&NETBSD_X8632_ACCT_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Acct, 0, Some(58))]
#[test_case(&NETBSD_X8632_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Lastlogx, 0, Some(72))]
#[test_case(&NETBSD_X8632_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Utmpx, 0, Some(126))]
#[test_case(&NETBSD_X8664_LASTLOG_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlog, 0, Some(62))]
#[test_case(&NETBSD_X8664_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlogx, 0, Some(-20))]
#[test_case(&NETBSD_X8664_UTMP_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmp, 0, Some(81))]
#[test_case(&NETBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmpx, 0, Some(125))]
#[test_case(&[0xAA; netbsd_x8664::LASTLOG_SZ], FixedStructType::Fs_Netbsd_x8664_Lastlog, 0, Some(-100))]
#[test_case(&[0x7F; openbsd_x8664::BADLOGIN_SZ], FixedStructType::Fs_Openbsd_x8664_Badlogin, 10, None; "skips unrepresentable badlogin time despite bonus")]
#[test_case(&OPENBSD_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Openbsd_x86_Lastlog, 0, Some(72))]
#[test_case(&OPENBSD_X86_UTMP_BUFFER1, FixedStructType::Fs_Openbsd_x86_Utmp, 0, Some(81))]
fn test_score_fixedstruct(
    buffer: &[u8],
    fixedstructtype: FixedStructType,
    bonus: Score,
    score_expect: Option<Score>,
) {
    let ptr = buffer_to_fixedstructptr(buffer, fixedstructtype).unwrap();
    let score = FixedStruct::score_fixedstruct(&ptr, bonus);
    assert_eq!(
        score, score_expect,
        "score_fixedstruct, got {:?}, expected {:?}, for {:?}",
        score, score_expect, fixedstructtype,
    );
}

// individual FixedStruct tests

#[test_case([0; 8], b""; "all NUL")]
#[test_case(*b"\0ignored", b""; "initial NUL")]
#[test_case(*b"abc\0tail", b"abc"; "embedded NUL")]
#[test_case(*b"abcdefg\0", b"abcdefg"; "final NUL")]
#[test_case(*b"abcdefgh", b"abcdefgh"; "full width")]
#[test_case([0xAA; 8], &[0xAA; 8]; "non ASCII")]
fn test_fixed_field_bytes(field: [u8; 8], expected: &[u8]) {
    let record = netbsd_x8664::lastlog {
        ll_time: 0,
        ll_line: field.map(|b| b as std::ffi::c_char),
        ll_host: [b'Z' as std::ffi::c_char; netbsd_x8664::UT_HOSTSIZE],
    };
    assert_eq!(record.ll_line(), expected);
    assert_eq!(record.ll_host(), &[b'Z'; netbsd_x8664::UT_HOSTSIZE]);
}

#[test]
fn test_fixed_field_bytes_const() {
    const RECORD: netbsd_x8664::lastlog = netbsd_x8664::lastlog {
        ll_time: 0,
        ll_line: [b'A' as std::ffi::c_char; netbsd_x8664::UT_LINESIZE],
        ll_host: [0; netbsd_x8664::UT_HOSTSIZE],
    };
    const LINE: &[u8] = RECORD.ll_line();
    const HOST: &[u8] = RECORD.ll_host();
    assert_eq!(LINE, b"AAAAAAAA");
    assert!(HOST.is_empty());
}

#[test]
fn test_freebsd_binary_ids_preserved_and_rendered() {
    const ID: [u8; 8] = [0x00, 0x2e, 0xd5, 0xc3, 0xf9, 0x01, 0x09, 0x71];
    const ID_HEX: &str = "0x002ed5c3f9010971";
    const TV_SEC: i64 = 1_700_000_000;

    let mut futx_buf = [0u8; freebsd::FUTX_SZ];
    futx_buf[0] = 4;
    futx_buf[1..9].copy_from_slice(&(TV_SEC * 1_000_000).to_be_bytes());
    let id_at = std::mem::offset_of!(freebsd::futx, fu_id);
    futx_buf[id_at..id_at + freebsd::UT_IDSIZE].copy_from_slice(&ID);
    let futx_ptr =
        buffer_to_fixedstructptr(&futx_buf, FixedStructType::Fs_Freebsd_Futx).unwrap();
    let futx = futx_ptr.as_freebsd_futx();
    assert_eq!(futx.fu_id(), ID);
    assert!(format!("{futx:?}").contains("\\0"));

    let futx_entry = FixedStruct::from_fixedstructptr(0, &FO_0, futx_ptr).unwrap();
    let mut out = [0u8; ENTRY_SZ_MAX * 2];
    let InfoAsBytes::Ok(len, _, _) = futx_entry.as_bytes(&mut out) else {
        panic!("futx as_bytes failed");
    };
    assert!(
        str::from_utf8(&out[..len]).unwrap().contains(&format!("fu_id {}", ID_HEX)),
        "{}",
        str::from_utf8(&out[..len]).unwrap(),
    );

    let utmpx = freebsd_x8664::utmpx {
        ut_type: 4,
        __gap1: [0; 6],
        ut_tv: freebsd_x8664::timeval {
            tv_sec: TV_SEC,
            tv_usec: 0,
        },
        ut_id: ID.map(|b| b as std::ffi::c_char),
        ut_pid: 0,
        ut_user: [0; freebsd_x8664::UT_USERSIZE],
        ut_line: [0; freebsd_x8664::UT_LINESIZE],
        ut_host: [0; freebsd_x8664::UT_HOSTSIZE],
        __ut_spare: [0; 64],
    };
    assert_eq!(utmpx.ut_id(), ID);
    let utmpx_entry = FixedStruct::from_fixedstructptr(0, &FO_0, Box::new(utmpx)).unwrap();
    let mut out = [0u8; ENTRY_SZ_MAX * 2];
    let InfoAsBytes::Ok(len, _, _) = utmpx_entry.as_bytes(&mut out) else {
        panic!("utmpx as_bytes failed");
    };
    assert!(
        str::from_utf8(&out[..len]).unwrap().contains(&format!("ut_id {}", ID_HEX)),
        "{}",
        str::from_utf8(&out[..len]).unwrap(),
    );
}

#[test_case(FixedStructType::Fs_Freebsd_Futx)]
#[test_case(FixedStructType::Fs_Freebsd_x8664_Utmpx)]
#[test_case(FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog)]
#[test_case(FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx)]
#[test_case(FixedStructType::Fs_Linux_x86_Acct)]
#[test_case(FixedStructType::Fs_Linux_x86_Acct_v3)]
#[test_case(FixedStructType::Fs_Linux_x86_Lastlog)]
#[test_case(FixedStructType::Fs_Linux_x86_Utmpx)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Acct)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Lastlogx)]
#[test_case(FixedStructType::Fs_Netbsd_x8632_Utmpx)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Lastlog)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Lastlogx)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Utmp)]
#[test_case(FixedStructType::Fs_Netbsd_x8664_Utmpx)]
#[test_case(FixedStructType::Fs_Openbsd_x8664_Badlogin)]
#[test_case(FixedStructType::Fs_Openbsd_x86_Lastlog)]
#[test_case(FixedStructType::Fs_Openbsd_x86_Utmp)]
fn test_fixedstruct_unterminated_fields(fixedstructtype: FixedStructType) {
    let buffer = [0xAA; ENTRY_SZ_MAX];
    let entry = buffer_to_fixedstructptr(&buffer[..fixedstructtype.size()], fixedstructtype).unwrap();
    macro_rules! check_fields {
        ($record:expr, $($field:ident),+) => {{
            let record = $record;
            $(
                assert_eq!(
                    record.$field(),
                    &buffer[..record.$field.len()],
                    "{:?}.{}", fixedstructtype, stringify!($field),
                );
            )+
            let debug = format!("{:?}", record);
            assert!(debug.contains("\\xaa"), "{}", debug);
        }};
    }
    match fixedstructtype {
        FixedStructType::Fs_Freebsd_Futx =>
            check_fields!(entry.as_freebsd_futx(), fu_id, fu_user, fu_line, fu_host),
        FixedStructType::Fs_Freebsd_x8664_Utmpx =>
            check_fields!(entry.as_freebsd_x8664_utmpx(), ut_id, ut_user, ut_line, ut_host),
        FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog =>
            check_fields!(entry.as_linux_arm64aarch64_lastlog(), ll_line, ll_host),
        FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx =>
            check_fields!(entry.as_linux_arm64aarch64_utmpx(), ut_line, ut_id, ut_user, ut_host),
        FixedStructType::Fs_Linux_x86_Acct =>
            check_fields!(entry.as_linux_x86_acct(), ac_comm),
        FixedStructType::Fs_Linux_x86_Acct_v3 =>
            check_fields!(entry.as_linux_x86_acct_v3(), ac_comm),
        FixedStructType::Fs_Linux_x86_Lastlog =>
            check_fields!(entry.as_linux_x86_lastlog(), ll_line, ll_host),
        FixedStructType::Fs_Linux_x86_Utmpx =>
            check_fields!(entry.as_linux_x86_utmpx(), ut_line, ut_id, ut_user, ut_host),
        FixedStructType::Fs_Netbsd_x8632_Acct =>
            check_fields!(entry.as_netbsd_x8632_acct(), ac_comm),
        FixedStructType::Fs_Netbsd_x8632_Lastlogx =>
            check_fields!(entry.as_netbsd_x8632_lastlogx(), ll_line, ll_host, ll_ss),
        FixedStructType::Fs_Netbsd_x8632_Utmpx =>
            check_fields!(entry.as_netbsd_x8632_utmpx(), ut_name, ut_id, ut_line, ut_host, ut_ss),
        FixedStructType::Fs_Netbsd_x8664_Lastlog =>
            check_fields!(entry.as_netbsd_x8664_lastlog(), ll_line, ll_host),
        FixedStructType::Fs_Netbsd_x8664_Lastlogx =>
            check_fields!(entry.as_netbsd_x8664_lastlogx(), ll_line, ll_host),
        FixedStructType::Fs_Netbsd_x8664_Utmp =>
            check_fields!(entry.as_netbsd_x8664_utmp(), ut_line, ut_name, ut_host),
        FixedStructType::Fs_Netbsd_x8664_Utmpx =>
            check_fields!(entry.as_netbsd_x8664_utmpx(), ut_user, ut_id, ut_line, ut_host),
        FixedStructType::Fs_Openbsd_x8664_Badlogin =>
            check_fields!(entry.as_openbsd_x8664_badlogin(), bl_line, bl_name, bl_host),
        FixedStructType::Fs_Openbsd_x86_Lastlog =>
            check_fields!(entry.as_openbsd_x86_lastlog(), ll_line, ll_host),
        FixedStructType::Fs_Openbsd_x86_Utmp =>
            check_fields!(entry.as_openbsd_x86_utmp(), ut_line, ut_name, ut_host),
    }
}

#[test_case(*b"abc\0tail", "abc"; "terminated")]
#[test_case(*b"abcdefgh", "abcdefgh"; "unterminated")]
fn test_fixedstruct_debug_field_boundaries(line: [u8; 8], expected: &str) {
    #[repr(C)]
    struct RecordWithTail {
        record: netbsd_x8664::lastlog,
        tail: [u8; 128],
    }
    let mut record = RecordWithTail {
        record: netbsd_x8664::lastlog {
            ll_time: 0,
            ll_line: line.map(|b| b as std::ffi::c_char),
            ll_host: [b'Z' as std::ffi::c_char; netbsd_x8664::UT_HOSTSIZE],
        },
        tail: [b'X'; 128],
    };
    let debug = format!("{:?}", record.record);
    assert_eq!(
        debug,
        format!(
            "netbsd_x8664::lastlog {{ size: 32, ll_time: 0, ll_line: \"{}\", ll_host: \"ZZZZZZZZZZZZZZZZ\" }}",
            expected,
        ),
    );
    record.tail.fill(b'Y');
    assert_eq!(format!("{:?}", record.record), debug);
}

#[test_case(0, "EMPTY", "0 (EMPTY)"; "EMPTY")]
#[test_case(1, "BOOT_TIME", "1 (BOOT_TIME)"; "BOOT_TIME differs from Linux RUN_LVL")]
#[test_case(2, "OLD_TIME", "2 (OLD_TIME)"; "OLD_TIME differs from Linux BOOT_TIME")]
#[test_case(3, "NEW_TIME", "3 (NEW_TIME)"; "NEW_TIME")]
#[test_case(4, "USER_PROCESS", "4 (USER_PROCESS)"; "USER_PROCESS differs from Linux OLD_TIME")]
#[test_case(5, "INIT_PROCESS", "5 (INIT_PROCESS)"; "INIT_PROCESS")]
#[test_case(6, "LOGIN_PROCESS", "6 (LOGIN_PROCESS)"; "LOGIN_PROCESS")]
#[test_case(7, "DEAD_PROCESS", "7 (DEAD_PROCESS)"; "DEAD_PROCESS differs from Linux USER_PROCESS")]
#[test_case(8, "SHUTDOWN_TIME", "8 (SHUTDOWN_TIME)"; "SHUTDOWN_TIME differs from Linux DEAD_PROCESS")]
#[test_case(9, "9", "9 (UNKNOWN)"; "out of range falls back to numeric / UNKNOWN")]
fn test_freebsd_ut_type_names(code: u8, expected_as_bytes: &str, expected_debug: &str) {
    // Test freebsd::futx
    let mut futx_buf = [0u8; freebsd::FUTX_SZ];
    futx_buf[0] = code;
    futx_buf[1..9].copy_from_slice(&(1_700_000_000_i64 * 1_000_000 + 42).to_be_bytes());
    futx_buf[17..21].copy_from_slice(&4242_i32.to_be_bytes());
    let futx_ptr =
        buffer_to_fixedstructptr(&futx_buf, FixedStructType::Fs_Freebsd_Futx).unwrap();
    let futx_debug = format!("{:?}", futx_ptr.as_freebsd_futx());
    assert!(
        futx_debug.contains(&format!("fu_type: {}", expected_debug)),
        "futx Debug missing expected fu_type {}: {}",
        expected_debug,
        futx_debug,
    );
    let futx_fs = FixedStruct::from_fixedstructptr(0, &FO_0, futx_ptr).unwrap();
    let mut out = [0u8; ENTRY_SZ_MAX * 2];
    let InfoAsBytes::Ok(len, _, _) = futx_fs.as_bytes(&mut out) else {
        panic!("futx as_bytes failed");
    };
    let rendered = str::from_utf8(&out[..len]).unwrap();
    assert!(
        rendered.starts_with(&format!("fu_type {} fu_tv ", expected_as_bytes)),
        "unexpected futx as_bytes: {:?}",
        rendered,
    );

    // Test freebsd_x8664::utmpx
    let utmpx = freebsd_x8664::utmpx {
        ut_type: i16::from(code),
        __gap1: [0; 6],
        ut_tv: freebsd_x8664::timeval {
            tv_sec: 1_700_000_000,
            tv_usec: 42,
        },
        ut_id: [0; freebsd_x8664::UT_IDSIZE],
        ut_pid: 4242,
        ut_user: [0; freebsd_x8664::UT_USERSIZE],
        ut_line: [0; freebsd_x8664::UT_LINESIZE],
        ut_host: [0; freebsd_x8664::UT_HOSTSIZE],
        __ut_spare: [0; 64],
    };
    let utmpx_bytes: [u8; freebsd_x8664::UTMPX_SZ] = unsafe { std::mem::transmute(utmpx) };
    let utmpx_ptr =
        buffer_to_fixedstructptr(&utmpx_bytes, FixedStructType::Fs_Freebsd_x8664_Utmpx).unwrap();
    let utmpx_debug = format!("{:?}", utmpx_ptr.as_freebsd_x8664_utmpx());
    assert!(
        utmpx_debug.contains(&format!("ut_type: {}, ut_pid: 4242", expected_debug)),
        "utmpx Debug missing expected ut_type/ut_pid: {}",
        utmpx_debug,
    );
    let utmpx_fs = FixedStruct::from_fixedstructptr(0, &FO_0, utmpx_ptr).unwrap();
    let mut out2 = [0u8; ENTRY_SZ_MAX * 2];
    let InfoAsBytes::Ok(len2, _, _) = utmpx_fs.as_bytes(&mut out2) else {
        panic!("utmpx as_bytes failed");
    };
    let rendered2 = str::from_utf8(&out2[..len2]).unwrap();
    assert!(
        rendered2.starts_with(&format!("ut_type {} ut_tv ", expected_as_bytes)),
        "unexpected utmpx as_bytes: {:?}",
        rendered2,
    );
}

#[test_case(b"root\0\0\0\0", b"pts/0\0\0\0", b"host\0\0\0\0", false, false, 84; "clean NUL padded")]
#[test_case(b"root\0bad", b"pts/0\0\0\0", b"host\0\0\0\0", false, false, 69; "trailing garbage after NUL in fu_user")]
#[test_case(b"root\0\0\0\0", b"pts/0\0xx", b"host\0\0\0\0", false, false, 74; "trailing garbage after NUL in fu_line")]
#[test_case(b"root\0\0\0\0", b"pts/0\0\0\0", b"host\0yyy", false, false, 69; "trailing garbage after NUL in fu_host")]
#[test_case(b"root\0\0\0\0", b"pts/0\0\0\0", b"host\0\0\0\0", true, false, 120; "missing NUL terminator in fu_user")]
#[test_case(b"root\0\0\0\0", b"pts/0\0\0\0", b"host\0\0\0\0", false, true, 312; "missing NUL terminator in fu_host")]
fn test_score_fixedstruct_freebsd_futx(
    user_prefix: &[u8; 8],
    line_prefix: &[u8; 8],
    host_prefix: &[u8; 8],
    fill_user_non_nul: bool,
    fill_host_non_nul: bool,
    expected_score: Score,
) {
    let mut buf = [0u8; freebsd::FUTX_SZ];
    buf[0] = 4; // FreeBSD USER_PROCESS
    buf[1..9].copy_from_slice(&(1_700_000_000_i64 * 1_000_000).to_be_bytes());
    let user_off = std::mem::offset_of!(freebsd::futx, fu_user);
    let line_off = std::mem::offset_of!(freebsd::futx, fu_line);
    let host_off = std::mem::offset_of!(freebsd::futx, fu_host);
    if fill_user_non_nul {
        buf[user_off..user_off + freebsd::UT_USERSIZE].fill(b'a');
    } else {
        buf[user_off..user_off + 8].copy_from_slice(user_prefix);
    }
    buf[line_off..line_off + 8].copy_from_slice(line_prefix);
    if fill_host_non_nul {
        buf[host_off..host_off + freebsd::UT_HOSTSIZE].fill(b'h');
    } else {
        buf[host_off..host_off + 8].copy_from_slice(host_prefix);
    }
    let ptr = buffer_to_fixedstructptr(&buf, FixedStructType::Fs_Freebsd_Futx).unwrap();
    let score = FixedStruct::score_fixedstruct(&ptr, 0);
    assert_eq!(score, Some(expected_score));
}

#[test]
fn test_score_fixedstruct_freebsd_futx_unrepresentable_timestamp() {
    let mut buf = [0u8; freebsd::FUTX_SZ];
    buf[0] = 4;
    buf[1..9].copy_from_slice(&u64::MAX.to_be_bytes());
    let user_off = std::mem::offset_of!(freebsd::futx, fu_user);
    let line_off = std::mem::offset_of!(freebsd::futx, fu_line);
    let host_off = std::mem::offset_of!(freebsd::futx, fu_host);
    buf[user_off..user_off + 4].copy_from_slice(b"root");
    buf[line_off..line_off + 5].copy_from_slice(b"ttyv8");
    buf[host_off..host_off + 4].copy_from_slice(b"host");
    let ptr = buffer_to_fixedstructptr(&buf, FixedStructType::Fs_Freebsd_Futx).unwrap();

    assert_eq!(FixedStruct::score_fixedstruct(&ptr, 0), None);
}

#[test_case(*b"caf\xC3\xA9\0\0\0", b"caf\xC3\xA9"; "UTF-8 high bytes preserved on signed c_char")]
#[test_case(*b"tty0\0bad", b"tty0"; "stops at embedded NUL")]
#[test_case(*b"12345678", b"12345678"; "unterminated full width does not overread")]
fn test_as_bytes_preserves_high_bytes_and_boundaries(line: [u8; 8], expected_line: &[u8]) {
    let record = openbsd_x86::lastlog {
        ll_time: 1_700_000_000,
        ll_line: line.map(|b| b as std::ffi::c_char),
        ll_host: [b'H' as std::ffi::c_char; openbsd_x86::UT_HOSTSIZE],
    };
    let raw: [u8; openbsd_x86::LASTLOG_SZ] = unsafe { std::mem::transmute(record) };
    let ptr = buffer_to_fixedstructptr(&raw, FixedStructType::Fs_Openbsd_x86_Lastlog).unwrap();
    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, ptr).unwrap();
    let mut out = [0u8; ENTRY_SZ_MAX * 2];
    let InfoAsBytes::Ok(len, _, _) = fs.as_bytes(&mut out) else {
        panic!("as_bytes failed");
    };
    let mut expected = Vec::new();
    expected.extend_from_slice(b"ll_time 1700000000 ll_line '");
    expected.extend_from_slice(expected_line);
    expected.extend_from_slice(b"' ll_host '");
    expected.extend_from_slice(&[b'H'; openbsd_x86::UT_HOSTSIZE]);
    expected.extend_from_slice(b"'\n\0");
    assert_eq!(&out[..len], expected.as_slice());
}

#[test_case(0, "000000"; "zero")]
#[test_case(5, "000005"; "single digit")]
#[test_case(42, "000042"; "two digits")]
#[test_case(1234, "001234"; "four digits")]
#[test_case(99999, "099999"; "five digits")]
#[test_case(100000, "100000"; "six digits boundary")]
#[test_case(999999, "999999"; "max six digits")]
fn test_as_bytes_tv_usec_zero_padding(tv_usec: i32, expected_frac: &str) {
    const TV_SEC: i64 = 1_700_000_000;
    let expected_dt = format!("{}.{}", TV_SEC, expected_frac);

    let check = |raw: &[u8], fst: FixedStructType| {
        let ptr = buffer_to_fixedstructptr(raw, fst).unwrap();
        let fs = FixedStruct::from_fixedstructptr(0, &FO_0, ptr).unwrap();
        let mut out = [0u8; ENTRY_SZ_MAX * 2];
        let InfoAsBytes::Ok(_len, dt_beg, dt_end) = fs.as_bytes(&mut out) else {
            panic!("{:?} as_bytes failed", fst);
        };
        assert_eq!(
            str::from_utf8(&out[dt_beg..dt_end]).unwrap(),
            expected_dt,
            "tv_usec padding mismatch for {:?}",
            fst,
        );
    };

    // Fs_Freebsd_Futx
    let mut futx_buf = [0u8; freebsd::FUTX_SZ];
    futx_buf[0] = 4; // FreeBSD USER_PROCESS
    futx_buf[1..9].copy_from_slice(&(TV_SEC * 1_000_000 + i64::from(tv_usec)).to_be_bytes());
    check(&futx_buf, FixedStructType::Fs_Freebsd_Futx);

    // Fs_Freebsd_x8664_Utmpx
    let fb_utmpx = freebsd_x8664::utmpx {
        ut_type: 4,
        __gap1: [0; 6],
        ut_tv: freebsd_x8664::timeval {
            tv_sec: TV_SEC,
            tv_usec: i64::from(tv_usec),
        },
        ut_id: [0; freebsd_x8664::UT_IDSIZE],
        ut_pid: 1,
        ut_user: [0; freebsd_x8664::UT_USERSIZE],
        ut_line: [0; freebsd_x8664::UT_LINESIZE],
        ut_host: [0; freebsd_x8664::UT_HOSTSIZE],
        __ut_spare: [0; 64],
    };
    let fb_bytes: [u8; freebsd_x8664::UTMPX_SZ] = unsafe { std::mem::transmute(fb_utmpx) };
    check(&fb_bytes, FixedStructType::Fs_Freebsd_x8664_Utmpx);

    // Fs_Linux_Arm64Aarch64_Utmpx
    let mut arm_buf = LINUX_ARM64AARCH64_UTMPX_BUFFER1;
    let arm_tv_off = std::mem::offset_of!(linux_arm64aarch64::utmpx, ut_tv);
    arm_buf[arm_tv_off..arm_tv_off + 8].copy_from_slice(&TV_SEC.to_ne_bytes());
    arm_buf[arm_tv_off + 8..arm_tv_off + 16].copy_from_slice(&i64::from(tv_usec).to_ne_bytes());
    check(&arm_buf, FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx);

    // Fs_Linux_x86_Utmpx
    let mut lx_buf = LINUX_X86_UTMPX_BUFFER1;
    let lx_tv_off = std::mem::offset_of!(linux_x86::utmpx, ut_tv);
    lx_buf[lx_tv_off..lx_tv_off + 4].copy_from_slice(&(TV_SEC as i32).to_ne_bytes());
    lx_buf[lx_tv_off + 4..lx_tv_off + 8].copy_from_slice(&tv_usec.to_ne_bytes());
    check(&lx_buf, FixedStructType::Fs_Linux_x86_Utmpx);

    // Fs_Netbsd_x8632_Lastlogx
    let mut nb32_llx = NETBSD_X8632_LASTLOGX_BUFFER1;
    nb32_llx[0..8].copy_from_slice(&TV_SEC.to_ne_bytes());
    nb32_llx[8..12].copy_from_slice(&tv_usec.to_ne_bytes());
    check(&nb32_llx, FixedStructType::Fs_Netbsd_x8632_Lastlogx);

    // Fs_Netbsd_x8632_Utmpx
    let mut nb32_utx = NETBSD_X8632_UTMPX_BUFFER1;
    let nb32_utx_tv_off = std::mem::offset_of!(netbsd_x8632::utmpx, ut_tv);
    nb32_utx[nb32_utx_tv_off..nb32_utx_tv_off + 8].copy_from_slice(&TV_SEC.to_ne_bytes());
    nb32_utx[nb32_utx_tv_off + 8..nb32_utx_tv_off + 12].copy_from_slice(&tv_usec.to_ne_bytes());
    check(&nb32_utx, FixedStructType::Fs_Netbsd_x8632_Utmpx);

    // Fs_Netbsd_x8664_Lastlogx
    let mut nb64_llx = NETBSD_X8664_LASTLOGX_BUFFER1;
    nb64_llx[0..8].copy_from_slice(&TV_SEC.to_ne_bytes());
    nb64_llx[8..12].copy_from_slice(&tv_usec.to_ne_bytes());
    check(&nb64_llx, FixedStructType::Fs_Netbsd_x8664_Lastlogx);

    // Fs_Netbsd_x8664_Utmpx
    let mut nb64_utx = NETBSD_X8664_UTMPX_BUFFER1;
    let nb64_utx_tv_off = std::mem::offset_of!(netbsd_x8664::utmpx, ut_tv);
    nb64_utx[nb64_utx_tv_off..nb64_utx_tv_off + 8].copy_from_slice(&TV_SEC.to_ne_bytes());
    nb64_utx[nb64_utx_tv_off + 8..nb64_utx_tv_off + 12].copy_from_slice(&tv_usec.to_ne_bytes());
    check(&nb64_utx, FixedStructType::Fs_Netbsd_x8664_Utmpx);
}

#[test]
fn test_freebsd_x8664_utmpx() {
    // TODO: [2024/03/10] need valid data for `FREEBSD_X8664_UTMPX_BUFFER1`
    let entry =
        buffer_to_fixedstructptr(&FREEBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Freebsd_x8664_Utmpx).unwrap();
    let utmpx: &freebsd_x8664::utmpx = entry.as_freebsd_x8664_utmpx();

    assert_eq!(utmpx.ut_type, 3, "ut_type");
    assert_eq!(
        utmpx.ut_user(),
        b"A",
        "ut_user"
    );

    eprintln!("freebsd_x8664::utmpx: {:?}", utmpx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(-22), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_arm64aarch64_lastlog() {
    let entry =
        buffer_to_fixedstructptr(&LINUX_ARM64AARCH64_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Lastlog)
            .unwrap();
    let lastlog: &linux_arm64aarch64::lastlog = entry.as_linux_arm64aarch64_lastlog();
    assert_eq!(lastlog.ll_time, 1708204125, "ll_time");
    assert_eq!(
        lastlog.ll_line(),
        b"pts/0",
        "ll_line"
    );
    assert_eq!(
        lastlog.ll_host(),
        b"67.184.33.88",
        "ll_host"
    );

    eprintln!("linux_arm64aarch64::lastlog: {:?}", lastlog);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(66), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_arm64aarch64_utmpx() {
    let entry =
        buffer_to_fixedstructptr(&LINUX_ARM64AARCH64_UTMPX_BUFFER1, FixedStructType::Fs_Linux_Arm64Aarch64_Utmpx)
            .unwrap();
    let utmpx: &linux_arm64aarch64::utmpx = entry.as_linux_arm64aarch64_utmpx();
    assert_eq!(utmpx.ut_type, 2, "ut_type");
    assert_eq!(utmpx.ut_pid, 0, "ut_pid");
    assert_eq!(
        utmpx.ut_line(),
        b"~",
        "ut_line"
    );
    assert_eq!(
        utmpx.ut_id,
        [
            b'~' as i8, b'~' as i8, 0, 0
        ],
        "ut_id"
    );
    assert_eq!(
        utmpx.ut_user(),
        b"reboot",
        "ut_user"
    );
    assert_eq!(
        utmpx.ut_host(),
        b"6.1.63-current-rockchip64",
        "ut_host"
    );
    assert_eq!(utmpx.ut_exit, 0, "ut_exit");
    assert_eq!(utmpx.ut_session, 0, "ut_session");
    assert_eq!(utmpx.ut_tv.tv_sec, 1702248364, "ut_tv.tv_sec");
    assert_eq!(utmpx.ut_tv.tv_usec, 847969, "ut_tv.tv_usec");
    assert_eq!(utmpx.ut_addr_v6, [0, 0, 0, 0], "ut_addr_v6");

    eprintln!("linux_arm64aarch64::utmpx: {:?}", utmpx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(122), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_x86_acct() {
    let entry = buffer_to_fixedstructptr(&LINUX_X86_ACCT_BUFFER1, FixedStructType::Fs_Linux_x86_Acct).unwrap();
    let acct: &linux_x86::acct = entry.as_linux_x86_acct();
    assert_eq!(acct.ac_flag, 2, "ac_flag");
    assert_eq!(acct.ac_uid, 0, "ac_uid");
    assert_eq!(acct.ac_gid, 0, "ac_gid");
    assert_eq!(acct.ac_tty, 0, "ac_tty");
    assert_eq!(acct.ac_btime, 1709389501, "ac_btime");
    assert_eq!(acct.ac_utime, 0, "ac_utime");
    assert_eq!(acct.ac_stime, 0, "ac_stime");
    assert_eq!(acct.ac_etime, 0, "ac_etime");
    assert_eq!(acct.ac_mem, 2776, "ac_mem");
    assert_eq!(acct.ac_io, 0, "ac_io");
    assert_eq!(acct.ac_rw, 0, "ac_rw");
    assert_eq!(acct.ac_minflt, 189, "ac_minflt");
    assert_eq!(acct.ac_majflt, 0, "ac_majflt");
    assert_eq!(acct.ac_swaps, 0, "ac_swaps");
    assert_eq!(acct.ac_exitcode, 0, "ac_exitcode");
    assert_eq!(
        acct.ac_comm(),
        b"accton",
        "ac_comm"
    );

    eprintln!("linux_x86::acct: {:?}", acct);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(48), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();

    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_86_acct_v3() {
    // TODO: [2024/03/10] `LINUX_X86_ACCT_V3_BUFFER1` is zero data
    let entry = buffer_to_fixedstructptr(&LINUX_X86_ACCT_V3_BUFFER1, FixedStructType::Fs_Linux_x86_Acct_v3).unwrap();
    let acct: &linux_x86::acct_v3 = entry.as_linux_x86_acct_v3();

    assert_eq!(acct.ac_flag, 1, "ac_flag");
    assert_eq!(acct.ac_uid, 0, "ac_uid");

    eprintln!("linux_x86::acct_v3: {:?}", acct);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(-75), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_86_lastlog() {
    let entry = buffer_to_fixedstructptr(&LINUX_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Linux_x86_Lastlog).unwrap();
    let lastlog: &linux_x86::lastlog = entry.as_linux_x86_lastlog();
    assert_eq!(lastlog.ll_time, 1702627821, "ll_time");
    assert_eq!(
        lastlog.ll_line(),
        b"pts/1",
        "ll_line"
    );
    assert_eq!(
        lastlog.ll_host(),
        b"localhost",
        "ll_host"
    );

    eprintln!("linux_x86::lastlog: {:?}", lastlog);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(60), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_linux_x86_utmpx() {
    let entry = buffer_to_fixedstructptr(&LINUX_X86_UTMPX_BUFFER1, FixedStructType::Fs_Linux_x86_Utmpx).unwrap();
    let utmpx: &linux_x86::utmpx = entry.as_linux_x86_utmpx();
    assert_eq!(utmpx.ut_type, 5, "ut_type");
    assert_eq!(utmpx.ut_pid, 41908, "ut_pid");
    assert_eq!(
        utmpx.ut_line(),
        b"pts/1",
        "ut_line"
    );
    assert_eq!(
        utmpx.ut_id,
        [
            b't' as i8, b's' as i8, b'/' as i8, b'1' as i8
        ],
        "ut_id"
    );
    assert_eq!(
        utmpx.ut_user(),
        b"admin",
        "ut_user"
    );
    assert_eq!(
        utmpx.ut_host(),
        b"192.168.1.5",
        "ut_host"
    );
    assert_eq!(utmpx.ut_exit.e_termination, 7, "ut_exit.e_termination");
    assert_eq!(utmpx.ut_exit.e_exit, 1, "ut_exit.e_exit");
    assert_eq!(utmpx.ut_session, 0, "ut_session");
    assert_eq!(utmpx.ut_tv.tv_sec, 1577880000, "ut_tv.tv_sec");
    assert_eq!(utmpx.ut_tv.tv_usec, 0, "ut_tv.tv_usec");
    assert_eq!(utmpx.ut_addr_v6, [0x2F7CA8D0, 0, 0, 0], "ut_addr_v6");

    eprintln!("linux_x86::utmpx: {:?}", utmpx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(119), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8632_acct() {
    let entry = buffer_to_fixedstructptr(&NETBSD_X8632_ACCT_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Acct).unwrap();
    let acct: &netbsd_x8632::acct = entry.as_netbsd_x8632_acct();
    assert_eq!(
        acct.ac_comm(),
        b"accton",
        "ac_comm"
    );
    let ac_utime = acct.ac_utime;
    let ac_stime = acct.ac_stime;
    let ac_etime = acct.ac_etime;
    let ac_btime = acct.ac_btime;
    let ac_uid = acct.ac_uid;
    let ac_gid = acct.ac_gid;
    let ac_mem = acct.ac_mem;
    let ac_io = acct.ac_io;
    let ac_tty = acct.ac_tty;
    let ac_flag = acct.ac_flag;
    assert_eq!(ac_utime, 0, "ac_utime");
    assert_eq!(ac_stime, 0, "ac_stime");
    assert_eq!(ac_etime, 0, "ac_etime");
    assert_eq!(ac_btime, 1710109648, "ac_btime");
    assert_eq!(ac_uid, 0, "ac_uid");
    assert_eq!(ac_gid, 0, "ac_gid");
    assert_eq!(ac_mem, 0, "ac_mem");
    assert_eq!(ac_io, 0, "ac_io");
    assert_eq!(ac_tty, 1282, "ac_tty"); // XXX: suspicious vale
    assert_eq!(ac_flag, 2, "ac_flag");

    eprintln!("netbsd_x8632::acct: {:?}", acct);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(58), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8632_lastlogx() {
    let entry =
        buffer_to_fixedstructptr(&NETBSD_X8632_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Lastlogx).unwrap();
    let lastlogx: &netbsd_x8632::lastlogx = entry.as_netbsd_x8632_lastlogx();
    let tv_sec = lastlogx.ll_tv.tv_sec;
    let tv_usec = lastlogx.ll_tv.tv_usec;
    assert_eq!(tv_sec, 1708848961, "ll_tv.tv_sec");
    assert_eq!(tv_usec, 276757, "ll_tv.tv_usec");
    assert_eq!(
        lastlogx.ll_line(),
        b"pts/2",
        "ll_line"
    );
    assert_eq!(
        lastlogx.ll_host(),
        b"192.168.100.254",
        "ll_host"
    );
    const LL_SS: [u8; netbsd_x8632::UTX_SSSIZE] = [
        0x10, 0x02, 0xc0, 0xe4, 0xc0, 0xa8, 0x7c, 0xb4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc8, 0x20,
        0x73, 0xb3, 0x10, 0x00, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00, 0x00, 0x50, 0xe4, 0xb3, 0xc8, 0x20, 0x73, 0xb3,
        0x30, 0x00, 0x00, 0x00, 0x74, 0x20, 0x73, 0xb3, 0x42, 0xc7, 0xcd, 0xb3, 0xf5, 0x2c, 0xcf, 0xb3, 0x30, 0x00,
        0x00, 0x00, 0x40, 0x16, 0x74, 0xb3, 0x00, 0x50, 0xe4, 0xb3, 0x01, 0x00, 0x00, 0x00, 0x66, 0xc9, 0xce, 0xb3,
        0x68, 0x57, 0xb7, 0xbf, 0x98, 0x57, 0xb7, 0xbf, 0x30, 0x00, 0x00, 0x00, 0x00, 0xb3, 0x6d, 0xb3, 0x01, 0x00,
        0x00, 0x00, 0x9f, 0x54, 0xcf, 0xb3, 0x00, 0x50, 0xe4, 0xb3, 0x05, 0x00, 0x00, 0x00, 0xd1, 0x55, 0xcf, 0xb3,
        0x2d, 0xaa, 0xce, 0xb3, 0x84, 0x20, 0x73, 0xb3, 0x00, 0x01, 0x00, 0x00, 0x00, 0xb4, 0x6d, 0xb3, 0x30, 0x00,
        0x00, 0x00,
    ];
    assert_eq!(lastlogx.ll_ss, LL_SS, "ll_ss");

    eprintln!("netbsd_x8632::lastlogx: {:?}", lastlogx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(72), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8632_utmpx() {
    let entry = buffer_to_fixedstructptr(&NETBSD_X8632_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8632_Utmpx).unwrap();
    let utmpx: &netbsd_x8632::utmpx = entry.as_netbsd_x8632_utmpx();
    assert_eq!(
        utmpx.ut_name(),
        b"/usr/libexec/getty",
        "ut_name"
    );
    assert_eq!(
        utmpx.ut_id(),
        b"stty",
        "ut_id"
    );
    assert_eq!(
        utmpx.ut_line(),
        b"constty",
        "ut_line"
    );
    assert_eq!(
        utmpx.ut_host(),
        b"",
        "ut_host"
    );
    assert_eq!(utmpx.ut_session, 2, "ut_session");
    assert_eq!(utmpx.ut_type, 6, "ut_type");
    assert_eq!(utmpx.ut_pid, 651, "ut_pid");
    assert_eq!(utmpx.ut_exit.e_termination, 0, "ut_exit.e_termination");
    assert_eq!(utmpx.ut_exit.e_exit, 0, "ut_exit.e_exit");
    let tv_sec = utmpx.ut_tv.tv_sec;
    assert_eq!(tv_sec, 1708848925, "ut_tv.tv_sec");
    let tv_usec = utmpx.ut_tv.tv_usec;
    assert_eq!(tv_usec, 460597, "ut_tv.tv_usec");

    eprintln!("netbsd_x8632::utmpx: {:?}", utmpx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(126), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8664_lastlog() {
    let entry =
        buffer_to_fixedstructptr(&NETBSD_X8664_LASTLOG_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlog).unwrap();
    let lastlog: &netbsd_x8664::lastlog = entry.as_netbsd_x8664_lastlog();
    let tv_sec = lastlog.ll_time;
    assert_eq!(tv_sec, 1708850203, "ll_time");
    assert_eq!(
        lastlog.ll_line(),
        b"pts/2",
        "ll_line"
    );
    assert_eq!(
        lastlog.ll_host(),
        b"192.168.100.254",
        "ll_host"
    );

    eprintln!("netbsd_x8664::lastlog: {:?}", lastlog);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(62), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8664_lastlogx() {
    // TODO: [2024/03/10] `NETBSD_X8664_LASTLOGX_BUFFER1` is filler data
    //       see Issue #243 <https://github.com/jtmoon79/super-speedy-syslog-searcher/issues/243>
    let entry =
        buffer_to_fixedstructptr(&NETBSD_X8664_LASTLOGX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Lastlogx).unwrap();
    let lastlogx: &netbsd_x8664::lastlogx = entry.as_netbsd_x8664_lastlogx();

    eprintln!("netbsd_x8664::lastlogx: {:?}", lastlogx);
}

#[test]
fn test_netbsd_x8664_utmp() {
    let entry = buffer_to_fixedstructptr(&NETBSD_X8664_UTMP_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmp).unwrap();
    let utmp: &netbsd_x8664::utmp = entry.as_netbsd_x8664_utmp();
    assert_eq!(
        utmp.ut_line(),
        b"pts/2",
        "ut_line"
    );
    assert_eq!(
        utmp.ut_name(),
        b"root",
        "ut_name"
    );
    assert_eq!(
        utmp.ut_host(),
        b"192.168.100.254",
        "ut_host"
    );
    assert_eq!(utmp.ut_time, 1708850203, "ut_time");

    eprintln!("netbsd_x8664::utmp: {:?}", utmp);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(81), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_netbsd_x8664_utmpx() {
    let entry = buffer_to_fixedstructptr(&NETBSD_X8664_UTMPX_BUFFER1, FixedStructType::Fs_Netbsd_x8664_Utmpx).unwrap();
    let utmpx: &netbsd_x8664::utmpx = entry.as_netbsd_x8664_utmpx();
    assert_eq!(
        utmpx.ut_user(),
        b"root",
        "ut_user"
    );
    assert_eq!(
        utmpx.ut_id(),
        b"ts/2",
        "ut_id"
    );
    assert_eq!(
        utmpx.ut_line(),
        b"pts/2",
        "ut_line"
    );
    assert_eq!(
        utmpx.ut_host(),
        b"192.168.100.254",
        "ut_host"
    );
    assert_eq!(utmpx.ut_session, 0, "ut_session");
    assert_eq!(utmpx.ut_type, 7, "ut_type");
    assert_eq!(utmpx.ut_pid, 201, "ut_pid");
    assert_eq!(utmpx.ut_exit.e_termination, 0, "ut_exit.e_termination");
    assert_eq!(utmpx.ut_exit.e_exit, 0, "ut_exit.e_exit");
    assert_eq!(utmpx.ut_tv.tv_sec, 1708850203, "ut_tv.tv_sec");
    assert_eq!(utmpx.ut_tv.tv_usec, 794868, "ut_tv.tv_usec");

    eprintln!("netbsd_x8664::utmpx: {:?}", utmpx);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(125), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_openbsd_x86_lastlog() {
    let entry =
        buffer_to_fixedstructptr(&OPENBSD_X86_LASTLOG_BUFFER1, FixedStructType::Fs_Openbsd_x86_Lastlog).unwrap();
    let lastlog: &openbsd_x86::lastlog = entry.as_openbsd_x86_lastlog();
    assert_eq!(lastlog.ll_time, 1706487506, "ll_time");
    assert_eq!(
        lastlog.ll_line(),
        b"ttyp0",
        "ll_line"
    );
    assert_eq!(
        lastlog.ll_host(),
        b"192.168.100.254",
        "ll_host"
    );

    eprintln!("openbsd_x86::lastlog: {:?}", lastlog);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(72), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}

#[test]
fn test_openbsd_x86_utmp() {
    let entry = buffer_to_fixedstructptr(&OPENBSD_X86_UTMP_BUFFER1, FixedStructType::Fs_Openbsd_x86_Utmp).unwrap();
    let utmp: &openbsd_x86::utmp = entry.as_openbsd_x86_utmp();
    assert_eq!(
        utmp.ut_line(),
        b"ttyp0",
        "ut_line"
    );
    assert_eq!(
        utmp.ut_name(),
        b"root",
        "ut_name"
    );
    assert_eq!(
        utmp.ut_host(),
        b"192.168.100.254",
        "ut_host"
    );
    assert_eq!(utmp.ut_time, 1706487506, "ut_time");

    eprintln!("openbsd_x86::utmp: {:?}", utmp);

    let score = FixedStruct::score_fixedstruct(&entry, 0);
    assert_eq!(score, Some(81), "score");

    let fs = FixedStruct::from_fixedstructptr(0, &FO_0, entry).unwrap();
    let mut buffer: [u8; ENTRY_SZ_MAX] = [0; ENTRY_SZ_MAX];
    _ = fs.as_bytes(&mut buffer);
}
