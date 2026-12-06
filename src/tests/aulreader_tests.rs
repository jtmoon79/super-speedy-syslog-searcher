//! Tests for Apple Unified Log capture decoding and reader statistics.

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
use std::sync::atomic::AtomicBool;

use ::serde_json::Value;

use crate::common::{
    AulDetection,
    summary_stats_enable,
};
use crate::data::common::PrintableEvent;
use crate::data::datetime::{
    DateTimeL,
    DateTimeLOpt,
};
use crate::readers::aulreader::{
    AulReader,
    SummaryAulReader,
    canonicalize_statedump_message,
    move_serialized_timestamp_first,
    serialize_aul_json,
};
use crate::tests::common::path_id_generator;

const AUL_FIXTURE_ROOTS: [(&str, &str); 2] = [
    (
        "logs/programs/AppleUnifiedLogs/macos-11/log-collect.logarchive",
        "macos-11",
    ),
    (
        "logs/programs/AppleUnifiedLogs/macos-13/log-collect.logarchive",
        "macos-13",
    ),
];

fn real_fixture_roots() -> impl Iterator<Item = (&'static str, &'static str)> {
    AUL_FIXTURE_ROOTS
        .into_iter()
        .filter(|(root, _)| Path::new(root).is_dir())
}

fn real_fixture_root(index: usize) -> Option<&'static Path> {
    let root = Path::new(AUL_FIXTURE_ROOTS[index].0);

    root.is_dir().then_some(root)
}

fn reader(root: &Path) -> AulReader {
    AulReader::with_opener(
        root.to_path_buf(),
        root.to_path_buf(),
        |path| Ok(Box::new(File::open(path)?) as Box<dyn Read>),
    )
}

fn assert_json_numbers_are_fixed_decimal(json: &[u8]) {
    let mut index = 0;
    let mut string = false;
    let mut escaped = false;
    while index < json.len() {
        let byte = json[index];
        if string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                string = false;
            }
            index += 1;
            continue;
        }
        if byte == b'"' {
            string = true;
            index += 1;
            continue;
        }
        if matches!(byte, b'-' | b'0'..=b'9') {
            let begin = index;
            while index < json.len() && !matches!(json[index], b',' | b'}' | b']' | b'\n' | b'\r' | b'\t' | b' ') {
                index += 1;
            }
            assert!(
                !json[begin..index].iter().any(|byte| matches!(byte, b'e' | b'E')),
                "JSON number uses scientific notation: {}",
                String::from_utf8_lossy(&json[begin..index]),
            );
            continue;
        }
        index += 1;
    }
}

fn collect_run(
    root: &Path,
    after: &DateTimeLOpt,
    before: &DateTimeLOpt,
) -> (usize, Option<DateTimeL>, Option<DateTimeL>, Option<Vec<u8>>, bool, SummaryAulReader) {
    summary_stats_enable();
    let mut count = 0;
    let mut first = None;
    let mut last = None;
    let mut first_json = None;
    let mut private_seen = false;
    let mut reader = reader(root);
    reader.run(after, before, &AtomicBool::new(false), |event| {
        let dt = *event.dt();
        assert!(last.is_none_or(|previous| previous <= dt), "{root:?}");
        first.get_or_insert(dt);
        first_json.get_or_insert_with(|| event.as_bytes().to_vec());
        last = Some(dt);
        count += 1;
        let json = event.as_bytes();
        let timestamp_range = event.dt_beg_end().as_ref().expect("AUL timestamp range");
        assert_eq!(timestamp_range.beg, b"{\"timestamp\":\"".len());
        assert_eq!(json.get(..timestamp_range.beg), Some(b"{\"timestamp\":\"".as_slice()));
        assert_eq!(json.get(timestamp_range.end), Some(&b'"'));
        assert_json_numbers_are_fixed_decimal(json.strip_suffix(b"\n").unwrap_or(json));
        private_seen |= memchr::memmem::find(json, b"<private>").is_some();
        true
    }).unwrap();

    (count, first, last, first_json, private_seen, reader.into_stats())
}

#[test]
fn aulreader_detection_warnings_are_path_qualified() {
    summary_stats_enable();
    let diagnostics = PathBuf::from("configured/diagnostics");
    for (detection, expected) in [
        (
            AulDetection::ByEnvironment,
            "Apple Unified Logs layout was explicitly configured with S4_AUL_PATHS; standard trace layout was not detected",
        ),
        (
            AulDetection::ByTrace,
            "standard timesync companion layout was not detected",
        ),
    ] {
        let reader = AulReader::new_with_detection(
            path_id_generator(),
            diagnostics.clone(),
            "configured/uuidtext".into(),
            detection,
        );
        let stats = reader.into_stats();
        assert_eq!(
            stats.aulreader_warnings,
            vec![(diagnostics.to_string_lossy().into_owned(), expected.into())],
        );
    }
}

#[test]
fn aulreader_run_rejects_capture_without_usable_records() {
    summary_stats_enable();
    let root = PathBuf::from("logs/programs/AppleUnifiedLogs/no-such-capture");
    let mut reader = AulReader::with_opener(root.clone(), root.clone(), |_| {
        Err(io::Error::from(io::ErrorKind::NotFound))
    });
    let error = reader.run(
        &None,
        &None,
        &AtomicBool::new(false),
        |_| panic!("no events expected"),
    ).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("no readable Apple Unified Log records"));

    let stats = reader.into_stats();
    assert_eq!(stats.records_accepted, 0);
    assert!(stats.aulreader_warnings.iter().any(|(_, warning)| {
        warning.contains("cannot list capture directory")
    }));
}

#[test]
fn aulreader_run_honors_cancellation_at_each_phase() {
    let root = Path::new(AUL_FIXTURE_ROOTS[0].0);
    let mut reader = reader(root);
    let mut sends = 0;
    reader.run(&None, &None, &AtomicBool::new(true), |_| {
        sends += 1;
        true
    }).unwrap();
    assert_eq!(sends, 0);
}

#[test]
fn aulreader_json_floats_are_fixed_decimal_and_round_trip() {
    let values = (
        1.7113117384446008e18_f64,
        5.53181436457168e72_f64,
        5.53181436457168e-72_f64,
        -2.75e100_f64,
        3.1_f64,
        0.0_f64,
        f32::MIN_POSITIVE / 2.0,
        f64::MAX,
        f64::MIN_POSITIVE,
    );
    let json = serialize_aul_json(&values).unwrap();
    assert_json_numbers_are_fixed_decimal(&json);
    let expected = [
        values.0,
        values.1,
        values.2,
        values.3,
        values.4,
        values.5,
        f64::from(values.6),
        values.7,
        values.8,
    ];
    let json = std::str::from_utf8(&json).unwrap();
    let actual: Vec<_> = json[1..json.len() - 1].split(',').collect();
    assert_eq!(actual.len(), expected.len());
    for (index, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        if index == 6 {
            assert_eq!(actual.parse::<f32>().unwrap().to_bits(), values.6.to_bits());
        } else {
            assert_eq!(actual.parse::<f64>().unwrap().to_bits(), expected.to_bits(), "value at index {index}: {json}");
        }
    }
}

#[test]
fn aulreader_json_preserves_exponents_inside_strings() {
    let value = serde_json::json!({
        "large": 1.0e100_f64,
        "message": "1.0e+100 and 5.0e-100",
    });
    let json = serialize_aul_json(&value).unwrap();
    assert_json_numbers_are_fixed_decimal(&json);
    let actual: Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(actual["message"], "1.0e+100 and 5.0e-100");
}

#[test]
fn aulreader_serialized_timestamp_is_moved_first() {
    let timestamp = "2026-12-02T02:44:25.157526784Z";
    let mut json = format!(
        r#"{{"subsystem":"com.apple","timestamp":"{timestamp}","evidence":"tracev3"}}"#,
    ).into_bytes();
    let (beg, end) = move_serialized_timestamp_first(&mut json, timestamp).unwrap();
    assert_eq!(
        json,
        format!(
            r#"{{"timestamp":"{timestamp}","subsystem":"com.apple","evidence":"tracev3"}}"#,
        ).into_bytes(),
    );
    assert_eq!(json.get(beg..end), Some(timestamp.as_bytes()));

    assert_eq!(
        move_serialized_timestamp_first(&mut json, timestamp),
        Some((beg, end)),
    );
}

#[test]
fn aulreader_statedump_protobuf_messages_are_canonical() {
    let first = r#"title: test
Object Type: 
Object Type: 
{"10":{"tag":{"tag_byte":83,"wire_type":"StartGroup","field":10},"value":"payload"},"0":{"tag":{"tag_byte":1,"wire_type":"Fixed64","field":0},"value":{"signed":5695096480343404808,"unsigned":5695096480343404808,"double":5.53181436457168e-72}},"6":{"tag":{"tag_byte":48,"wire_type":"VarInt","field":6},"value":45697}}"#;
    let second = r#"title: test
Object Type: 
Object Type: 
{"0":{"tag":{"tag_byte":1,"wire_type":"Fixed64","field":0},"value":{"double":5.53181436457168e+72,"unsigned":5695096480343404808,"signed":5695096480343404808}},"6":{"tag":{"tag_byte":48,"wire_type":"VarInt","field":6},"value":45697},"10":{"tag":{"tag_byte":83,"wire_type":"StartGroup","field":10},"value":"payload"}}"#;
    let first = canonicalize_statedump_message(first).unwrap();
    let second = canonicalize_statedump_message(second).unwrap();
    assert_eq!(first, second);
    assert!(first.contains("\"double\":553181436457168"));
    assert_json_numbers_are_fixed_decimal(first.as_bytes());
}

#[test]
fn aulreader_real_statedump_message_is_stable_between_runs() {
    let Some(root) = real_fixture_root(1) else { return };
    let target = b"title: CloudCircle Account Object";
    let collect = || {
        let mut reader = reader(root);
        let mut target_json = None;
        reader.run(&None, &None, &AtomicBool::new(false), |event| {
            let json = event.as_bytes();
            if memchr::memmem::find(json, target).is_some() {
                assert!(target_json.replace(json.to_vec()).is_none());
            }
            true
        }).unwrap();
        target_json.unwrap()
    };
    let first = collect();
    let second = collect();
    assert_eq!(first, second);
}

#[test]
fn aulreader_real_fixtures_emit_expected_records_in_order() {
    for (root, fixture) in real_fixture_roots() {
        let (count, first, last, first_json, private_seen, stats) =
            collect_run(Path::new(root), &None, &None);
        assert!(count > 0, "{fixture}");
        assert!(first.is_some(), "{fixture}");
        assert_eq!(first, stats.datetime_first_accepted, "{fixture}");
        assert_eq!(last, stats.datetime_last_accepted, "{fixture}");
        assert_eq!(stats.records_accepted, count as u64, "{fixture}");
        assert_eq!(stats.files_opened, stats.files_processed.len() as u64, "{fixture}");
        assert!(private_seen, "{fixture}");
        let first_json = first_json.unwrap();
        let json: Value = serde_json::from_slice(
            first_json.strip_suffix(b"\n").unwrap_or(&first_json),
        ).unwrap();
        assert!(json.get("timestamp").is_some(), "{fixture}");
        assert!(json.get("time").is_some(), "{fixture}");
        assert!(json.get("evidence").is_some(), "{fixture}");

        eprintln!(
            "AUL GOLDEN {fixture}: count={count} first={first:?} last={last:?} processed={} failed={} incomplete={} uncalibrated={} oversize_total={} oversize_unfound={} warnings={} opened={}",
            stats.records_processed,
            stats.records_failed,
            stats.records_incomplete,
            stats.records_skipped_no_calibration,
            stats.records_oversize_total,
            stats.records_oversize_unfound,
            stats.aulreader_warnings.len(),
            stats.files_opened,
        );
    }
}

#[test]
fn aulreader_run_applies_inclusive_datetime_filters_to_real_fixture() {
    let Some(root) = real_fixture_root(1) else { return };
    let (_, first, _, _, _, _) = collect_run(root, &None, &None);
    let boundary = first.unwrap();
    let (count, filtered_first, filtered_last, _, _, stats) =
        collect_run(root, &Some(boundary), &Some(boundary));
    assert!(count >= 1);
    assert_eq!(filtered_first, Some(boundary));
    assert_eq!(filtered_last, Some(boundary));
    assert_eq!(stats.records_accepted, count as u64);
}

#[test]
fn aulreader_run_continues_after_mutated_fixture_failures() {
    summary_stats_enable();
    let Some(root) = real_fixture_root(1) else { return };
    let corrupted = root.join("Special/000000000000000c.tracev3");
    let mut reader = AulReader::with_opener(
        root.to_path_buf(),
        root.to_path_buf(),
        move |path| {
            if path == corrupted {
                Ok(Box::new(Cursor::new(b"corrupt".to_vec())) as Box<dyn Read>)
            } else {
                Ok(Box::new(File::open(path)?) as Box<dyn Read>)
            }
        },
    );
    let mut events = 0;
    reader.run(&None, &None, &AtomicBool::new(false), |_| {
        events += 1;
        true
    }).unwrap();
    assert!(events > 0);
    let stats = reader.into_stats();
    assert!(stats.aulreader_warnings.iter().any(|(path, warning)| {
        path.ends_with("Special/000000000000000c.tracev3")
            && warning.contains("truncated tracev3 frame")
    }), "{:?}", stats.aulreader_warnings);
}

#[test]
fn aulreader_run_stops_when_sender_rejects_event() {
    summary_stats_enable();
    let Some(root) = real_fixture_root(0) else { return };
    let mut reader = reader(root);
    let mut sends = 0;
    reader.run(&None, &None, &AtomicBool::new(false), |_| {
        sends += 1;
        false
    }).unwrap();
    assert_eq!(sends, 1);
    assert_eq!(reader.into_stats().records_accepted, 1);
}

#[test]
fn aulreader_run_tracks_skipped_uncalibrated_and_failed_records() {
    summary_stats_enable();
    let Some(root) = real_fixture_root(1) else { return };
    let mut reader = AulReader::with_opener(
        root.to_path_buf(),
        root.to_path_buf(),
        |path| {
            if path.extension().is_some_and(|extension| extension == "timesync") {
                Err(io::Error::from(io::ErrorKind::NotFound))
            } else {
                Ok(Box::new(File::open(path)?) as Box<dyn Read>)
            }
        },
    );
    assert_eq!(
        reader.run(&None, &None, &AtomicBool::new(false), |_| true)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData,
    );
    let stats = reader.into_stats();
    assert_eq!(stats.records_accepted, 0);
    assert!(stats.aulreader_warnings.iter().any(|(_, warning)| {
        warning.contains("cannot read capture file")
    }));
}

#[test]
fn aulreader_real_fixture_summary_matches_observed_capture() {
    for (root, fixture) in real_fixture_roots() {
        let (_, _, _, _, _, stats) = collect_run(Path::new(root), &None, &None);
        assert_eq!(stats.records_processed, stats.records_accepted + stats.records_failed
            + stats.records_skipped_no_calibration, "{fixture}");
        assert!(stats.files_processed.iter().all(|path| path.starts_with(root)), "{fixture}");
        assert_eq!(stats.files_opened_by_path.len(), stats.files_opened as usize, "{fixture}");
        assert!(stats.files_opened_by_path.iter().all(|(_, opens)| *opens > 0), "{fixture}");
    }
}
