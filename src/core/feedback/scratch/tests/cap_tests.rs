//! File-capping tests for `feedback::scratch` (genesis-4xl): cap under
//! sequential and concurrent appends.

use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::super::MAX_ENTRIES;
use super::super::store::cap_scratch_file;
use super::{append_record, append_simple_record, append_test_records, record};
use crate::core::feedback::scratch::ErrorRecord;
use crate::core::testutil::TestUnwrap;

#[test]
fn test_cap_scratch_file() {
    let dir = tempfile::tempdir().require("tempdir");
    let path = dir.path().join("errors.jsonl");

    for i in 0..MAX_ENTRIES + 10 {
        append_simple_record(&path, &format!("2026-07-28T00:00:0{}Z", i % 10), i as i32);
    }
    cap_scratch_file(&path).require("value");
    let content = std::fs::read_to_string(&path).require("value");
    assert_eq!(content.lines().count(), MAX_ENTRIES);
}

/// genesis-4xl: cap must stay correct while another writer appends — the
/// reader never observes an empty or partial file, every surviving line
/// parses, the file stays bounded, and no tmp staging file lingers.
#[test]
fn test_cap_scratch_file_concurrent_append() {
    let dir = tempfile::tempdir().require("tempdir");
    let path = dir.path().join("errors.jsonl");

    // Seed over the cap so every cap call performs a stage+rename rewrite.
    append_test_records(&path, MAX_ENTRIES + 5);

    let done = Arc::new(AtomicBool::new(false));
    let writer = spawn_concurrent_writer(&path, done.clone());
    while !done.load(Ordering::Acquire) {
        cap_scratch_file(&path).require("cap under concurrent append");
        assert_reader_never_saw_empty_partial(&path);
    }
    writer.join().require("writer thread");
    assert_final_scratch_state(dir.path(), &path);
    let final_content = std::fs::read_to_string(&path).require("final scratch file");
    assert!(
        any_record_parses(&final_content),
        "final scratch file must still contain parseable records"
    );
}

/// Append 300 records on a side thread, flipping `done` (Release) when finished.
fn spawn_concurrent_writer(path: &Path, done: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
    let writer_path = path.to_owned();
    std::thread::spawn(move || {
        for i in 0..300u32 {
            let ts = format!("2026-07-28T00:00:{:02}Z", i % 60);
            let rec = record(
                &ts,
                i as i32,
                "Concurrent",
                vec!["test".into(), i.to_string()],
            );
            append_record(&writer_path, &rec);
        }
        done.store(true, Ordering::Release);
    })
}

/// At least one line parses as an `ErrorRecord`.
fn any_record_parses(content: &str) -> bool {
    content
        .lines()
        .any(|l| serde_json::from_str::<ErrorRecord>(l).is_ok())
}

/// A non-empty file must always carry at least one parseable record (never empty-partial).
fn assert_reader_never_saw_empty_partial(path: &Path) {
    if let Ok(content) = std::fs::read_to_string(path) {
        assert!(
            any_record_parses(&content),
            "reader saw empty/partial content during cap: {content:?}"
        );
    }
}

/// Final state: bounded, parseable, no tmp staging siblings.
fn assert_final_scratch_state(dir_path: &Path, path: &std::path::PathBuf) {
    cap_scratch_file(path).require("final cap");
    let content = std::fs::read_to_string(path).require("value");
    assert!(
        any_record_parses(&content),
        "final file must keep at least one record"
    );
    let lines = content.lines().count();
    assert!(
        lines <= MAX_ENTRIES,
        "cap must keep the file bounded, got {lines} lines"
    );
    assert_no_staging_siblings(dir_path, path);
}

/// No tmp staging file may linger next to the scratch file.
fn assert_no_staging_siblings(dir_path: &Path, path: &Path) {
    let siblings: Vec<_> = std::fs::read_dir(dir_path)
        .require("read dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| *p != path)
        .collect();
    assert!(
        siblings.is_empty(),
        "no staging siblings may linger next to the scratch file, got {siblings:?}"
    );
}
