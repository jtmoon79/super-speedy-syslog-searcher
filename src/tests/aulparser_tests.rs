//! Tests for Apple Unified Log framing, capture files, and clock metadata.

use std::cell::Cell;
use std::fs;
use std::fs::File;
use std::io::{
    self,
    Cursor,
    Read,
};
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::sync::atomic::AtomicBool;

use ::macos_unifiedlogs::timesync::{
    Timesync,
    TimesyncBoot,
};
use ::macos_unifiedlogs::traits::{
    FileProvider,
    SourceFile,
};

use crate::common::summary_stats_enable;
use crate::readers::aulparser::{
    AulParser,
    calibrated,
    datetime,
    frame,
    trace_batches,
    trace_bounds,
};

const HEADER: u32 = 0x1000;
const CATALOG: u32 = 0x600b;
const CHUNKSET: u32 = 0x600d;
const AUL_FIXTURE_ROOTS: [(&str, usize, usize, usize); 1] = [
    (
        "logs/programs/AppleUnifiedLogs/log-collect.1s.logarchive/log-collect.1s.logarchive",
        2,
        77,
        12,
    ),
];

fn parser(root: &Path) -> AulParser {
    AulParser::new(
        root.to_path_buf(),
        root.to_path_buf(),
        Box::new(|path| Ok(Box::new(File::open(path)?) as Box<dyn Read>)),
    )
}

fn outer_frame(tag: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(16 + payload.len());
    bytes.extend_from_slice(&tag.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

fn padded_frame(tag: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = outer_frame(tag, payload);
    bytes.resize(bytes.len().next_multiple_of(8), 0);
    bytes
}

fn companion_uuid(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if name.len() != 30 {
        return None;
    }
    let directory = path.parent()?.file_name()?.to_str()?;
    (directory.len() == 2).then(|| format!("{directory}{name}"))
}

#[test]
fn aulparser_frame_accepts_complete_frames_and_padding() {
    let final_frame = outer_frame(HEADER, b"abc");
    let (tag, chunk, len) = frame(&final_frame).unwrap();
    assert_eq!(tag, HEADER);
    assert_eq!(&chunk[..16], &final_frame[..16]);
    assert_eq!(&chunk[16..], b"abc");
    assert_eq!(len, final_frame.len());

    let mut with_following = padded_frame(CATALOG, b"ab");
    with_following.extend_from_slice(&outer_frame(CHUNKSET, b""));
    let (tag, chunk, len) = frame(&with_following).unwrap();
    assert_eq!(tag, CATALOG);
    assert_eq!(chunk.len(), 18);
    assert_eq!(len, 24);
    assert_eq!(frame(&with_following[len..]).unwrap().0, CHUNKSET);
}

#[test]
fn aulparser_frame_rejects_truncated_and_oversized_frames() {
    assert!(frame(&[]).is_none());
    assert!(frame(&[0; 15]).is_none());

    let mut bad_size = outer_frame(HEADER, b"");
    bad_size[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(frame(&bad_size).is_none());

    let truncated = outer_frame(CATALOG, b"abc");
    assert!(frame(&truncated[..truncated.len() - 1]).is_none());

    let mut missing_padding = outer_frame(CHUNKSET, b"x");
    missing_padding.resize(23, 0);
    assert!(frame(&missing_padding).is_none());
}

#[test]
fn aulparser_trace_batches_split_headers_and_catalogs() {
    let mut bytes = padded_frame(HEADER, b"header");
    bytes.extend_from_slice(&padded_frame(CATALOG, b"catalog"));
    bytes.extend_from_slice(&padded_frame(CHUNKSET, b"chunk"));
    bytes.extend_from_slice(&padded_frame(CATALOG, b"next"));
    bytes.extend_from_slice(&padded_frame(HEADER, b"fresh"));

    let batches: Vec<_> = trace_batches(&bytes).collect();
    assert_eq!(batches.len(), 3);
    assert_eq!(batches[0].0, true);
    assert_eq!(batches[1].0, false);
    assert_eq!(batches[2].0, true);
    assert!(batches.iter().all(|(_, batch)| batch.is_some()));
    assert_eq!(
        batches.iter().map(|(_, batch)| batch.unwrap().len()).sum::<usize>(),
        bytes.len(),
    );
}

#[test]
fn aulparser_trace_batches_report_truncated_tail() {
    let mut bytes = outer_frame(HEADER, b"valid");
    bytes.extend_from_slice(&[0; 12]);
    let batches: Vec<_> = trace_batches(&bytes).collect();
    assert_eq!(batches.len(), 2);
    assert!(batches[0].1.is_some());
    assert_eq!(batches[1], (false, None));
}

#[test]
fn aulparser_real_fixtures_discover_complete_layouts() {
    for (root, trace_count, timesync_count, uuid_count) in AUL_FIXTURE_ROOTS {
        let root = Path::new(root);
        let parser = parser(root);
        let traces: Vec<_> = parser.tracev3_files().collect();
        let timesyncs: Vec<_> = parser.timesync_files().collect();
        let uuids: Vec<_> = parser.uuidtext_files().collect();
        let dsc: Vec<_> = parser.dsc_files().collect();

        assert_eq!(traces.len(), trace_count, "{root:?}");
        assert_eq!(timesyncs.len(), timesync_count, "{root:?}");
        assert_eq!(uuids.len(), uuid_count, "{root:?}");
        assert_eq!(dsc.len(), 1, "{root:?}");
        assert!(traces.iter().all(|file| !Path::new(file.source_path())
            .file_name()
            .unwrap()
            .as_encoded_bytes()
            .starts_with(b"._")), "{root:?}");
        let paths: Vec<_> = traces.iter().map(SourceFile::source_path).collect();
        assert!(paths.windows(2).all(|pair| pair[0] <= pair[1]), "{root:?}");
        assert!(paths.iter().any(|path| path.ends_with("logdata.LiveData.tracev3")), "{root:?}");
    }
}

#[test]
fn aulparser_real_fixture_companions_decode_from_capture_roots() {
    for (root, _, _, _) in AUL_FIXTURE_ROOTS {
        let parser = parser(Path::new(root));
        for mut file in parser.uuidtext_files() {
            let uuid = companion_uuid(Path::new(file.source_path())).unwrap();
            let mut bytes = Vec::new();
            file.reader().read_to_end(&mut bytes).unwrap();
            assert!(parser.read_uuidtext(&uuid).is_ok(), "{root}: {uuid}");
        }
        for file in parser.dsc_files() {
            let uuid = Path::new(file.source_path())
                .file_name()
                .unwrap()
                .to_str()
                .unwrap();
            assert!(parser.read_dsc_uuid(uuid).is_ok(), "{root}: {uuid}");
        }
    }
}

#[test]
fn aulparser_real_fixtures_parse_all_clocks_and_bounds() {
    for (root, trace_count, _, _) in AUL_FIXTURE_ROOTS {
        let parser = parser(Path::new(root));
        let clocks = parser.clocks(&AtomicBool::new(false));
        assert!(!clocks.is_empty(), "{root}");
        assert!(clocks.values().all(|boot| {
            boot.timesync
                .windows(2)
                .all(|pair| pair[0].kernel_time <= pair[1].kernel_time)
        }), "{root}");

        let traces = parser.trace_paths();
        assert_eq!(traces.len(), trace_count, "{root}");
        for path in traces {
            let bytes = parser.read(&path).unwrap();
            assert!(
                trace_bounds(&bytes, &clocks, &AtomicBool::new(false)).is_some(),
                "{path:?}",
            );
        }
    }
}

#[test]
fn aulparser_clocks_skip_bad_files_and_honor_cancellation() {
    let root = Path::new(AUL_FIXTURE_ROOTS[0].0);
    let first_timesync = root
        .join("timesync")
        .join("0000000000000512.timesync");
    let first_timesync = first_timesync.clone();
    let malformed = AulParser::new(
        root.to_path_buf(),
        root.to_path_buf(),
        Box::new(move |path| {
            if path == first_timesync {
                Ok(Box::new(Cursor::new(vec![0u8; 16])) as Box<dyn Read>)
            } else {
                Ok(Box::new(File::open(path)?) as Box<dyn Read>)
            }
        }),
    );
    assert!(!malformed.clocks(&AtomicBool::new(false)).is_empty());

    let opens = Rc::new(Cell::new(0));
    let cancel_opens = opens.clone();
    let cancelled = AulParser::new(
        root.to_path_buf(),
        root.to_path_buf(),
        Box::new(move |_| {
            cancel_opens.set(cancel_opens.get() + 1);
            Err(io::Error::new(io::ErrorKind::Other, "must not open"))
        }),
    );
    assert!(cancelled.clocks(&AtomicBool::new(true)).is_empty());
    assert_eq!(opens.get(), 0);
}

#[test]
fn aulparser_file_provider_finds_companions_and_rejects_bad_uuids() {
    let root = Path::new(AUL_FIXTURE_ROOTS[0].0);
    let parser = parser(root);
    for mut file in parser.uuidtext_files() {
        let mut bytes = Vec::new();
        file.reader().read_to_end(&mut bytes).unwrap();
        assert!(!bytes.is_empty(), "{}", file.source_path());
    }
    assert_eq!(
        parser.read_uuidtext("not-a-uuid").unwrap_err().kind(),
        io::ErrorKind::NotFound,
    );
    assert_eq!(
        parser.read_dsc_uuid("1234").unwrap_err().kind(),
        io::ErrorKind::NotFound,
    );
}

#[test]
fn aulparser_companion_failures_are_cached_and_warned() {
    summary_stats_enable();
    let opens = Rc::new(Cell::new(0));
    let opener_count = opens.clone();
    let parser = AulParser::new(
        PathBuf::new(),
        PathBuf::new(),
        Box::new(move |_| {
            opener_count.set(opener_count.get() + 1);
            Err(io::Error::from(io::ErrorKind::NotFound))
        }),
    );
    let uuid = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    assert_eq!(parser.read_uuidtext(uuid).unwrap_err().kind(), io::ErrorKind::NotFound);
    assert_eq!(parser.read_uuidtext(uuid).unwrap_err().kind(), io::ErrorKind::NotFound);
    assert_eq!(opens.get(), 1);
    assert_eq!(parser.into_stats().1.len(), 1);
}

#[test]
fn aulparser_stats_count_distinct_opens_and_preserve_repeat_counts() {
    summary_stats_enable();
    let root = Path::new(AUL_FIXTURE_ROOTS[0].0);
    let parser = parser(root);
    let paths = parser.trace_paths();
    parser.read(&paths[0]).unwrap();
    parser.read(&paths[0]).unwrap();
    parser.read(&paths[1]).unwrap();
    let (stats, _) = parser.into_stats();

    assert_eq!(stats.files_opened, 2);
    assert_eq!(stats.files_processed.len(), 2);
    assert_eq!(
        stats.files_opened_by_path.iter().map(|(_, count)| *count).sum::<u64>(),
        3,
    );
    assert!(stats.files_processed.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn aulparser_datetime_and_calibration_boundaries() {
    let boot = TimesyncBoot {
        signature: 1,
        boot_time: 10,
        timebase_numerator: 1,
        timebase_denominator: 1,
        timesync: vec![Timesync { kernel_time: 5, walltime: 20, ..Default::default() }],
        ..Default::default()
    };
    let without_anchors = TimesyncBoot {
        signature: 1,
        boot_time: 10,
        ..Default::default()
    };
    assert!(calibrated(Some(&boot), 9));
    assert!(calibrated(Some(&without_anchors), 0));
    assert!(!calibrated(Some(&without_anchors), 1));
    assert!(!calibrated(None, 0));
    assert!(datetime(0.0).is_some());
    assert!(datetime(f64::NAN).is_none());
    assert!(datetime(f64::INFINITY).is_none());
    assert!(datetime(i64::MAX as f64).is_none());
}

#[test]
fn aulparser_trace_bounds_reject_incomplete_sequences_and_cancellation() {
    assert!(trace_bounds(&[0; 16], &Default::default(), &AtomicBool::new(false)).is_none());
    let root = Path::new(AUL_FIXTURE_ROOTS[0].0);
    let parser = parser(root);
    let bytes = fs::read(&parser.trace_paths()[0]).unwrap();
    let clocks = parser.clocks(&AtomicBool::new(false));
    assert!(trace_bounds(&bytes, &clocks, &AtomicBool::new(true)).is_none());
}
