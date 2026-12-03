//! Integration test for the fleet reference registry
//! (populate-tool-registry task 2.1).
//!
//! Contract: this repo's `.genesis/tools.toml` contains an entry for each
//! Rust CLI in the suite, each with a description and a detector; every
//! detector names a supported kind and a non-empty path.

use std::collections::BTreeSet;

use genesis::discovery::{ToolStatus, parse_manifest, scan};

/// The fleet: every Rust CLI in the suite (`fotos`, the GUI app, and
/// genesis itself excluded).
const FLEET: [&str; 18] = [
    "wai",
    "dont",
    "dulce-de-leche",
    "testeruda",
    "espectacular",
    "pretender",
    "specodelic",
    "whisper",
    "vampiro",
    "podras",
    "evallerina",
    "bajan",
    "sad",
    "gently",
    "kaya",
    "wild",
    "sunshine",
    "funkalization",
];

const SUPPORTED_KINDS: [&str; 3] = ["file", "directory", "command"];

/// The repo's own manifest, as text (read from source; scan goes through
/// the same parse path).
fn fleet_manifest_text() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".genesis/tools.toml");
    std::fs::read_to_string(&path).expect("read .genesis/tools.toml")
}

/// Scenario: the fleet registry lists the suite's CLIs — an entry for each
/// Rust CLI, each with a description and a detector.
#[test]
fn fleet_registry_lists_every_cli_with_description_and_detector() {
    let manifest = parse_manifest(&fleet_manifest_text()).expect("fleet manifest parses");

    let declared: BTreeSet<&str> = manifest.tools.keys().map(String::as_str).collect();
    let missing: Vec<&str> = FLEET
        .iter()
        .copied()
        .filter(|t| !declared.contains(t))
        .collect();
    assert!(
        missing.is_empty(),
        "fleet registry is missing entries: {missing:?}"
    );

    for name in FLEET {
        let entry = &manifest.tools[name];
        assert!(
            !entry.description.trim().is_empty(),
            "{name}: fleet entries carry a description"
        );
        assert!(
            SUPPORTED_KINDS.contains(&entry.detector.detector_type.as_str()),
            "{name}: detector kind '{}' must be one of {SUPPORTED_KINDS:?}",
            entry.detector.detector_type
        );
        assert!(
            !entry.detector.path.trim().is_empty(),
            "{name}: detector path must be non-empty (an empty path is invalid)"
        );
    }
}

/// Every fleet entry is parseable by the same machinery tools use, and
/// none is invalid on shape — so scanning this repo reports every tool as
/// declared, with only installed/not-installed findings.
#[test]
fn fleet_scan_reports_only_healthy_or_absent_entries() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = genesis::discovery::scan_report(root);

    assert!(
        report.diagnostics.is_empty(),
        "fleet manifest must not produce diagnostics: {:?}",
        report.diagnostics
    );
    for tool in &report.tools {
        assert!(
            !tool.is_invalid(),
            "{}: fleet entries must never be invalid: {:?}",
            tool.name,
            tool.status
        );
        assert!(tool.declared);
        assert!(
            matches!(
                tool.status,
                ToolStatus::Installed { .. } | ToolStatus::NotInstalled
            ),
            "{}: {:?}",
            tool.name,
            tool.status
        );
    }
}

/// Scanning a project whose tools are all installed must not error — the
/// acceptance check that absence (here: tools like `testeruda` whose
/// markers are absent in this working copy) stays a finding.
#[test]
fn fleet_scan_never_fails_on_absence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tools = scan(root);
    assert!(
        tools.len() >= FLEET.len(),
        "the fleet reference copy declares at least the fleet: {} tools",
        tools.len()
    );
}
