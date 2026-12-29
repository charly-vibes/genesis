//! ErrorSink capture-site test for `feedback::scratch`: the persisted
//! record must carry the rendered error message.

use super::{cleanup_scratch, read_last_error, unique_tool_name};
use crate::core::testutil::TestUnwrap;

#[test]
fn test_error_sink_record_carries_message() {
    let tool = unique_tool_name("record_carries_message");
    cleanup_scratch(&tool);
    run_error_sink(&tool);
    assert_sink_record_carries_message(&tool);
    let record = read_last_error(&tool).require("scratch record");
    assert_eq!(
        record.message.as_deref(),
        Some("something broke badly"),
        "the scratch record carries the rendered error message"
    );
    cleanup_scratch(&tool);
}

/// Feed one io::Error through the genesis-owned capture site.
fn run_error_sink(tool: &str) {
    let sink = crate::features::guide::ErrorSink::new(tool);
    let err = std::io::Error::other("something broke badly");
    let mut stderr = Vec::new();
    sink.handle(&err, &mut stderr);
}

/// genesis-xxx: the genesis-owned capture site (`guide::ErrorSink`) must
/// persist a scratch record carrying the rendered error message.
fn assert_sink_record_carries_message(tool: &str) {
    let record = read_last_error(tool).require("scratch record");
    assert_eq!(record.message.as_deref(), Some("something broke badly"));
    assert_eq!(record.kind, "error");
    assert_eq!(record.exit, 1);
    assert_eq!(record.argv, vec![tool.to_string()]);
    assert!(
        record.ts.ends_with('Z'),
        "ts must be ISO 8601: {}",
        record.ts
    );
}
