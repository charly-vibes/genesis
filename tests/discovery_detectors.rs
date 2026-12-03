//! Integration tests for the detector kinds
//! (populate-tool-registry task 1.3).
//!
//! Contract: file, directory, and command detectors resolve; an unknown
//! detector kind is reported invalid and never as installed.

mod common;

use common::TestUnwrap;

use std::fs;
use std::path::Path;

use genesis::discovery::{ToolStatus, scan};

/// Write `.genesis/tools.toml` under `root`.
fn seed_manifest(root: &Path, toml: &str) {
    let path = root.join(".genesis/tools.toml");
    fs::create_dir_all(path.parent().require("fixture ok")).require("fixture ok");
    fs::write(&path, toml).require("fixture ok");
}

/// Scenario: a file detector resolves on a present file.
#[test]
fn file_detector_resolves_on_present_file() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.t]
description = "t"

[tools.t.detector]
type = "file"
path = "testaruda.toml"
"#,
    );
    fs::write(dir.path().join("testaruda.toml"), "").require("fixture ok");

    let tools = scan(dir.path());
    assert!(tools[0].installed(), "present file marker => installed");
}

/// A file detector does not resolve on a directory of the same name.
#[test]
fn file_detector_rejects_a_directory_marker() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.t]
description = "t"

[tools.t.detector]
type = "file"
path = "marker"
"#,
    );
    fs::create_dir(dir.path().join("marker")).require("fixture ok");

    let tools = scan(dir.path());
    assert_eq!(tools[0].status, ToolStatus::NotInstalled);
}

/// Scenario: a directory detector resolves on a present directory.
#[test]
fn directory_detector_resolves_on_present_directory() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "w"

[tools.wai.detector]
type = "directory"
path = ".wai"
"#,
    );
    fs::create_dir(dir.path().join(".wai")).require("fixture ok");

    let tools = scan(dir.path());
    assert!(
        tools[0].installed(),
        "present directory marker => installed"
    );
}

/// A directory detector does not resolve on a file of the same name.
#[test]
fn directory_detector_rejects_a_file_marker() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "w"

[tools.wai.detector]
type = "directory"
path = ".wai"
"#,
    );
    fs::write(dir.path().join(".wai"), "").require("fixture ok");

    let tools = scan(dir.path());
    assert_eq!(tools[0].status, ToolStatus::NotInstalled);
}

/// Scenario: a command detector resolves on the executable path, and the
/// resolved path is reported so a reader can see which binary matched.
#[test]
fn command_detector_resolves_and_reports_the_path() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "w"

[tools.wai.detector]
type = "command"
path = "cargo"
"#,
    );

    let tools = scan(dir.path());
    match &tools[0].status {
        ToolStatus::Installed { resolved_path } => {
            let resolved = resolved_path
                .as_deref()
                .require("command resolves to a path");
            assert!(!resolved.is_empty(), "the resolved path is reported");
            assert!(
                resolved.ends_with("cargo"),
                "resolved path names the matched binary: {resolved}"
            );
            assert!(Path::new(resolved).is_file(), "the reported path exists");
        }
        other => panic!("command detector must resolve `cargo` on PATH, got {other:?}"),
    }
}

/// A command detector whose binary is not on `PATH` reports not
/// installed — a finding, not an error.
#[test]
fn command_detector_absent_binary_is_not_installed() {
    let dir = tempfile::tempdir().require("fixture ok");
    seed_manifest(
        dir.path(),
        r#"[tools.ghost]
description = "g"

[tools.ghost.detector]
type = "command"
path = "no-such-genesis-binary-anywhere"
"#,
    );

    let tools = scan(dir.path());
    assert_eq!(tools[0].status, ToolStatus::NotInstalled);
    assert!(!tools[0].installed());
}

/// Scenario: an unknown detector kind is rejected — invalid, never
/// installed.
#[test]
fn unknown_detector_kind_is_invalid_and_never_installed() {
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
    // The marker exists — the unknown kind must not count as installed.
    fs::create_dir(dir.path().join(".foo")).require("fixture ok");

    let tools = scan(dir.path());
    assert!(
        !tools[0].installed(),
        "unknown kind must never be installed"
    );
    assert!(
        tools[0].is_invalid(),
        "unknown kind is reported invalid: {:?}",
        tools[0].status
    );
    let ToolStatus::Invalid { reason } = &tools[0].status else {
        panic!("expected Invalid, got {:?}", tools[0].status);
    };
    assert!(
        reason.contains("magic"),
        "the invalid reason names the unknown kind: {reason}"
    );
}
