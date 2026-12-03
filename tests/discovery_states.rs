//! Integration tests for the declared/installed split
//! (populate-tool-registry task 1.1).
//!
//! Contract: a declared tool whose marker is absent is reported as
//! declared and not installed — a finding, never an error; a present
//! marker reports declared and installed.

use std::fs;
use std::path::Path;

use genesis::discovery::{scan, scan_report};

/// Write `.genesis/tools.toml` under `root`.
fn seed_manifest(root: &Path, toml: &str) {
    let path = root.join(".genesis/tools.toml");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, toml).unwrap();
}

/// Scenario: a declared but absent tool is reported as not installed, and
/// discovery does not fail.
#[test]
fn declared_but_absent_is_not_installed_and_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "Workflow manager for AI-assisted development"

[tools.wai.detector]
type = "directory"
path = ".wai"
"#,
    );

    // `scan` returns findings; it does not error (it cannot — it has no
    // error type) and does not panic on the absent marker.
    let tools = scan(dir.path());
    assert_eq!(tools.len(), 1);
    let wai = &tools[0];
    assert_eq!(wai.name, "wai");
    assert!(wai.declared, "a manifest entry is declared");
    assert!(
        !wai.installed(),
        "absent marker must not count as installed"
    );
    assert!(
        !wai.is_invalid(),
        "absence is a finding, not an invalid entry"
    );
    assert_eq!(
        wai.status,
        genesis::discovery::ToolStatus::NotInstalled,
        "absent marker is reported not installed"
    );

    // The report form names the missing tool too.
    let report = scan_report(dir.path());
    assert!(report.diagnostics.is_empty(), "absence is not a diagnostic");
    assert_eq!(
        report.tool("wai").unwrap().status,
        genesis::discovery::ToolStatus::NotInstalled
    );
}

/// Scenario: a present tool is reported as declared and installed.
#[test]
fn present_marker_is_declared_and_installed() {
    let dir = tempfile::tempdir().unwrap();
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "Workflow manager for AI-assisted development"

[tools.wai.detector]
type = "directory"
path = ".wai"
"#,
    );
    fs::create_dir(dir.path().join(".wai")).unwrap();

    let tools = scan(dir.path());
    assert_eq!(tools.len(), 1);
    assert!(tools[0].declared);
    assert!(tools[0].installed());
}

/// Scenario: an absent tool yields a report, not an error — discovery of a
/// working copy missing every declared tool still lists all of them.
#[test]
fn all_tools_absent_still_reports_every_declaration() {
    let dir = tempfile::tempdir().unwrap();
    seed_manifest(
        dir.path(),
        r#"[tools.wai]
description = "w"

[tools.wai.detector]
type = "directory"
path = ".wai"

[tools.dont]
description = "d"

[tools.dont.detector]
type = "directory"
path = ".dont"
"#,
    );

    let tools = scan(dir.path());
    assert_eq!(tools.len(), 2, "every declared tool is reported");
    assert!(tools.iter().all(|t| t.declared && !t.installed()));
}
