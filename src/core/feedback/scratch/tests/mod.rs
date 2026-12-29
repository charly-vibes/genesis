//! Unit tests for `feedback::scratch`: record serialization, write/read
//! round-trips, file capping, and cache-path resolution.

use std::io::Write;
use std::path::Path;

use super::{ErrorRecord, read_last_error, scratch_dir, scratch_path, write_scratch_best_effort};
use crate::core::testutil::TestUnwrap;

/// Build a minimal `ErrorRecord` for tests (via `ErrorRecord::new`).
fn record(ts: &str, exit: i32, kind: &str, argv: Vec<String>) -> ErrorRecord {
    ErrorRecord::new(ts, argv, exit, kind)
}

/// Serialize `record` to JSON and append it to `path` as one JSONL line.
fn append_record(path: &Path, record: &ErrorRecord) {
    let line = serde_json::to_string(record).require("serialize record");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .require("open errors file");
    writeln!(file, "{}", line).require("append record");
}

/// Append a `["test"]`-argv record with the given timestamp and exit code.
fn append_simple_record(path: &Path, ts: &str, exit: i32) {
    append_record(path, &record(ts, exit, "Test", vec!["test".into()]));
}

/// Append `n` sequential test records as JSONL lines to `path`.
fn append_test_records(path: &Path, n: usize) {
    for i in 0..n {
        let rec = record(
            &format!("2026-07-28T00:00:0{}Z", i),
            i as i32,
            "Test",
            vec!["test".into(), i.to_string()],
        );
        append_record(path, &rec);
    }
}

/// Remove the scratch file and dir for `tool` (test setup/teardown).
fn cleanup_scratch(tool: &str) {
    let _ = std::fs::remove_file(scratch_path(tool));
    let _ = std::fs::remove_dir(scratch_dir(tool));
}

#[test]
fn test_error_record_serializes() {
    let mut record = record(
        "2026-07-28T00:00:00Z",
        1,
        "Fix",
        vec!["genesis".into(), "check".into()],
    );
    record.footer = Some("→ Run: genesis doctor".into());
    let json = serde_json::to_string(&record).require("value");
    assert!(json.contains("2026-07-28T00:00:00Z"));
    assert!(json.contains("genesis"));
    assert!(json.contains("genesis doctor"));
    assert!(json.contains("\"kind\":\"Fix\""));
}

#[test]
fn test_error_record_omits_footer_when_none() {
    let record = record("2026-07-28T00:00:00Z", 0, "Ok", vec!["genesis".into()]);
    let json = serde_json::to_string(&record).require("value");
    assert!(!json.contains("footer"));
}

/// Legacy records written before the `message` field existed must
/// deserialize (serde default), yielding `message: None`.
#[test]
fn test_legacy_record_without_message_deserializes() {
    let tool = "test-legacy-c9x";
    cleanup_scratch(tool);
    let path = scratch_path(tool);
    std::fs::create_dir_all(scratch_dir(tool)).require("create scratch dir");
    std::fs::write(
        &path,
        r#"{"ts":"2026-07-29T12:00:00Z","argv":["test","check"],"exit":1,"footer":"run doctor","kind":"error"}"#,
    )
    .require("write legacy jsonl");
    let record = read_last_error(tool).require("legacy record should parse");
    assert_eq!(record.exit, 1);
    assert_eq!(record.message, None);
    cleanup_scratch(tool);
}

/// genesis-xxx: `ErrorRecord::new` defaults the optional fields, and
/// `..Default::default()` literals let field lists lag new fields.
#[test]
fn test_error_record_new_and_default() {
    let r = ErrorRecord::new("2026-07-28T00:00:00Z", vec!["genesis".into()], 1, "Fix");
    assert_eq!(r.ts, "2026-07-28T00:00:00Z");
    assert_eq!(r.argv, vec!["genesis".to_string()]);
    assert_eq!(r.exit, 1);
    assert_eq!(r.kind, "Fix");
    assert_eq!(r.footer, None);
    assert_eq!(r.message, None);
    assert_default_literal_shape();
}

/// Partial literal closed by Default (the documented construction shape),
/// and a Default-built record still round-trips through JSONL.
fn assert_default_literal_shape() {
    let partial = ErrorRecord {
        ts: "t".into(),
        argv: vec![],
        exit: 2,
        kind: "bug".into(),
        ..ErrorRecord::default()
    };
    assert_eq!(partial.footer, None);
    assert_eq!(partial.message, None);
    let json = serde_json::to_string(&partial).require("serialize");
    let back: ErrorRecord = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back.ts, "t");
    assert_eq!(back.exit, 2);
    assert_eq!(back.kind, "bug");
    assert_eq!((back.footer, back.message), (None, None));
}

/// Unique tool name per test: label + pid + a per-process counter.
///
/// Same pattern as `feedback::tests::unique_tool_name` (genesis-kpv): the
/// scratch store is keyed by tool name, so parallel tests in this process
/// must never share one — pid alone is not enough.
fn unique_tool_name(label: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    format!(
        "_test_{label}_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    )
}

/// Writes and reads a record through the scratch store for one tool.
#[test]
fn test_write_and_read_last_error() {
    let tool = unique_tool_name("write_read");
    cleanup_scratch(&tool);
    let rec = record("2026-07-28T00:00:00Z", 1, "Test", vec!["test".into()]);
    write_scratch_best_effort(&tool, &rec);
    let last = read_last_error(&tool);
    assert!(last.is_some());
    assert_eq!(last.require("value").exit, 1);
    cleanup_scratch(&tool);
}

#[test]
fn test_read_last_error_nonexistent() {
    let tool = "_test_nonexistent_tool";
    let last = read_last_error(tool);
    assert!(last.is_none());
}

#[test]
fn test_read_all_errors() {
    let dir = tempfile::tempdir().require("tempdir");
    let path = dir.path().join("errors.jsonl");
    append_test_records(&path, 3);

    let content = std::fs::read_to_string(&path).require("value");
    let all: Vec<ErrorRecord> = content
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].exit, 0);
    assert_eq!(all[2].exit, 2);
}

mod cap_tests;
mod sink_tests;

mod paths;
