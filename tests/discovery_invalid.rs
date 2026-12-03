//! Integration tests for invalid-entry reporting
//! (populate-tool-registry task 1.5).
//!
//! Contract: an entry without a detector path is invalid; an unknown
//! detector kind is invalid (a distinct state from "not installed"); a
//! malformed manifest yields a report — not an error, not a panic.

mod common;

use common::TestUnwrap;

use std::fs;
use std::path::Path;

use genesis::discovery::{ToolStatus, scan, scan_report};

/// Write `.genesis/tools.toml` under `root`.
fn seed_manifest(root: &Path, toml: &str) {
    let path = root.join(".genesis/tools.toml");
    fs::create_dir_all(path.parent().require("fixture ok")).require("fixture ok");
    fs::write(&path, toml).require("fixture ok");
}

/// Scenario: an entry without a detector is invalid — an entry that cannot
/// be detected cannot answer "installed".
#[test]
fn entry_without_detector_path_is_invalid() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.broken]
description = "declared but undetectable"

[tools.broken.detector]
type = "directory"
"#,
    );

    let tools = scan(dir.path());
    assert_eq!(tools.len(), 1, "the entry is still reported");
    assert!(tools[0].declared);
    assert!(!tools[0].installed());
    assert!(
        tools[0].is_invalid(),
        "no detector path => invalid: {:?}",
        tools[0].status
    );
    let ToolStatus::Invalid { reason } = &tools[0].status else {
        panic!("expected Invalid, got {:?}", tools[0].status);
    };
    assert!(
        reason.contains("broken"),
        "the reason names the tool: {reason}"
    );
}

/// An entry with no detector table at all is invalid too (the detector
/// deserializes to its empty default).
#[test]
fn entry_without_detector_table_is_invalid() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.broken]
description = "declared but undetectable"
"#,
    );

    let tools = scan(dir.path());
    assert!(tools[0].is_invalid(), "{:?}", tools[0].status);
}

/// Scenario: an unknown detector kind is invalid — a distinct state from
/// "not installed", so a caller can tell a manifest error from an absent
/// tool.
#[test]
fn unknown_kind_is_invalid_distinct_from_not_installed() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.foo]
description = "f"

[tools.foo.detector]
type = "magic"
path = ".foo"
"#,
    );

    let tools = scan(dir.path());
    assert_ne!(
        tools[0].status,
        ToolStatus::NotInstalled,
        "invalid is a distinct state, not a silent not-installed"
    );
    assert!(tools[0].is_invalid());
}

/// Valid and invalid entries coexist: one broken entry must not hide the
/// healthy ones.
#[test]
fn invalid_entry_does_not_mask_healthy_entries() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.broken]
description = "b"

[tools.broken.detector]
type = "magic"
path = ".broken"

[tools.wai]
description = "w"

[tools.wai.detector]
type = "directory"
path = ".wai"
"#,
    );
    fs::create_dir(dir.path().join(".wai")).require("fixture ok");

    let tools = scan(dir.path());
    assert_eq!(tools.len(), 2);
    let wai = tools.iter().find(|t| t.name == "wai").require("fixture ok");
    assert!(wai.installed(), "the healthy entry still detects");
    let broken = tools
        .iter()
        .find(|t| t.name == "broken")
        .require("fixture ok");
    assert!(broken.is_invalid());
}

/// Scenario: a malformed manifest yields a report, not an error and not a
/// panic.
#[test]
fn malformed_manifest_yields_a_report_not_an_error() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(dir.path(), "not [ valid toml =");

    let tools = scan(dir.path());
    assert!(
        tools.is_empty(),
        "no findings can come from an unreadable manifest"
    );

    // The report form surfaces the parse failure as a diagnostic.
    let report = scan_report(dir.path());
    assert!(report.tools.is_empty());
    assert_eq!(
        report.diagnostics.len(),
        1,
        "the parse failure is reported as a diagnostic: {:?}",
        report.diagnostics
    );
    assert!(
        report.diagnostics[0].contains("invalid manifest"),
        "the diagnostic is labeled: {}",
        report.diagnostics[0]
    );
}

/// An entry whose `type` is not a string, or a manifest whose tools table
/// is the wrong shape, is reported — never a panic.
#[test]
fn structurally_wrong_manifest_is_reported_not_panicking() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.broken]
description = "b"

[tools.broken.detector]
type = 7
path = ".broken"
"#,
    );

    let tools = scan(dir.path());
    assert!(tools.is_empty(), "the manifest cannot parse: {:?}", tools);
    let report = scan_report(dir.path());
    assert!(!report.diagnostics.is_empty(), "the failure is reported");
}
