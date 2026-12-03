//! RED tests for the conformance kit's error-channel and hint-channel checks.
//!
//! Task 1.3 of `add-envelope-conformance-kit` (beads genesis-ffc).
//!
//! Spec delta: `openspec/changes/add-envelope-conformance-kit/specs/conformance/spec.md`
//! — "Error channel conformance" and "Hint channel conformance": an error
//! envelope with `data.remediation` passes both; absent or empty remediation
//! fails the error check; an envelope naming no command in any channel fails
//! the hint check; the hint check resolves through
//! `genesis::evals::parse_envelope`.

use genesis::conformance::{Property, conformance_report};

/// An error envelope with a remediation entry naming a command.
fn error_envelope_with_remediation() -> String {
    r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": {
            "code": "ERR_TEST",
            "message": "something broke",
            "remediation": [
                { "command": "my-tool fix", "description": "run the fixer" }
            ]
        }
    }"#
    .to_string()
}

/// Scenario: a conforming error envelope passes the error check.
#[test]
fn conforming_error_envelope_passes_the_error_check() {
    let report = conformance_report(&error_envelope_with_remediation(), 1);
    assert!(
        report.is_conforming(Property::Error),
        "an error envelope with data.remediation must pass the error check; failures: {:?}",
        report.failures()
    );
}

/// Scenario: a resolvable remediation passes the hint check.
#[test]
fn conforming_error_envelope_passes_the_hint_check() {
    let report = conformance_report(&error_envelope_with_remediation(), 1);
    assert!(
        report.is_conforming(Property::Hint),
        "an error envelope whose remediation names a command must pass the hint check; \
         failures: {:?}",
        report.failures()
    );
}

/// Scenario: an error envelope without remediation fails the error check,
/// and the failure says the error carries no remediation.
#[test]
fn absent_remediation_fails_the_error_check() {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": { "code": "ERR_TEST", "message": "something broke" }
    }"#;
    let report = conformance_report(stdout, 1);
    let error_failures: Vec<_> = report
        .failures()
        .iter()
        .filter(|f| f.property == Property::Error)
        .collect();
    assert!(
        !error_failures.is_empty(),
        "an error envelope without remediation must fail the error check"
    );
    assert!(
        error_failures
            .iter()
            .all(|f| f.message.contains("no remediation")),
        "the failure must say the error carries no remediation; got: {:?}",
        error_failures
    );
}

/// An empty `data.remediation` array is no remediation either.
#[test]
fn empty_remediation_fails_the_error_check() {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": { "code": "ERR_TEST", "remediation": [] }
    }"#;
    let report = conformance_report(stdout, 1);
    assert!(
        !report.is_conforming(Property::Error),
        "an error envelope with empty remediation must fail the error check; failures: {:?}",
        report.failures()
    );
}

/// Remediation entries exist but none names a command — the error check
/// fails (no entry with a non-empty command) and so does the hint check.
#[test]
fn remediation_without_a_command_fails_the_hint_check() {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": {
            "code": "ERR_TEST",
            "remediation": [{ "description": "good luck" }]
        }
    }"#;
    let report = conformance_report(stdout, 1);
    assert!(
        !report.is_conforming(Property::Error),
        "remediation naming no command must fail the error check; failures: {:?}",
        report.failures()
    );
    assert!(
        !report.is_conforming(Property::Hint),
        "remediation naming no command must fail the hint check; failures: {:?}",
        report.failures()
    );
}

/// Scenario: an unresolvable remediation fails the hint check — an error
/// envelope with neither channel names no command at all.
#[test]
fn envelope_naming_no_command_in_any_channel_fails_the_hint_check() {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": { "code": "ERR_TEST" }
    }"#;
    let report = conformance_report(stdout, 1);
    assert!(
        !report.is_conforming(Property::Hint),
        "an error envelope naming no command in any channel must fail the hint check; \
         failures: {:?}",
        report.failures()
    );
}

/// The writer/reader split is deliberate: a tool emitting the legacy
/// top-level `hints` error channel passes the hint check (the shared reader
/// `genesis::evals::parse_envelope` tolerates and resolves it) but fails the
/// error check (`data.remediation` missing).
#[test]
fn legacy_top_level_hints_pass_hint_but_fail_error_check() {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": { "code": "ERR_TEST" },
        "hints": [{ "command": "my-tool fix", "description": "run the fixer" }]
    }"#;
    let report = conformance_report(stdout, 1);
    assert!(
        report.is_conforming(Property::Hint),
        "legacy top-level hints must still resolve through the shared reader; \
         failures: {:?}",
        report.failures()
    );
    assert!(
        !report.is_conforming(Property::Error),
        "a legacy error-path hint array is not the writer contract; failures: {:?}",
        report.failures()
    );
}
