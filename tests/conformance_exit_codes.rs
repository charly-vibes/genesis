//! RED tests for the conformance kit's exit-code check.
//!
//! Task 1.5 of `add-envelope-conformance-kit` (beads genesis-ffc).
//!
//! Spec delta: `openspec/changes/add-envelope-conformance-kit/specs/conformance/spec.md`
//! — "Exit-code mapping conformance": success exits zero, failure exits
//! non-zero. The comparison is success/non-success, never the exact code —
//! a tool mapping "needs attention" to exit 2 conforms.

use genesis::conformance::{Property, conformance_report};
use genesis::envelope::{Envelope, EnvelopeKind};

fn success_stdout() -> String {
    let env = Envelope::success(
        "0.1",
        "my-tool/1.0.0",
        EnvelopeKind::Ok,
        "done",
        vec![],
        vec![],
    );
    serde_json::to_string(&env).expect("serialize envelope")
}

fn failure_stdout() -> String {
    r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "error",
        "data": {
            "code": "ERR_TEST",
            "remediation": [{ "command": "my-tool fix", "description": "run the fixer" }]
        }
    }"#
    .to_string()
}

/// Scenario: a success exit-code matches the envelope.
#[test]
fn success_envelope_with_exit_zero_passes() {
    let report = conformance_report(&success_stdout(), 0);
    assert!(
        report.is_conforming(Property::Exit),
        "an `ok: true` envelope with exit 0 must pass the exit check; failures: {:?}",
        report.failures()
    );
}

/// Scenario: a failure exit-code matches the envelope.
#[test]
fn failure_envelope_with_nonzero_exit_passes() {
    let report = conformance_report(&failure_stdout(), 1);
    assert!(
        report.is_conforming(Property::Exit),
        "an `ok: false` envelope with exit 1 must pass the exit check; failures: {:?}",
        report.failures()
    );
}

/// Scenario: a mismatched exit-code fails the check — a failure envelope
/// that exits zero lies to shell scripts and CI.
#[test]
fn failure_envelope_with_exit_zero_fails() {
    let report = conformance_report(&failure_stdout(), 0);
    let exit_failures: Vec<_> = report
        .failures()
        .iter()
        .filter(|f| f.property == Property::Exit)
        .collect();
    assert!(
        !exit_failures.is_empty(),
        "an `ok: false` envelope with exit 0 must fail the exit check"
    );
}

/// The mapping compares success/non-success, not the exact code: a failure
/// envelope exiting 2 ("needs attention") still conforms.
#[test]
fn failure_envelope_with_exit_two_passes() {
    let report = conformance_report(&failure_stdout(), 2);
    assert!(
        report.is_conforming(Property::Exit),
        "an `ok: false` envelope with exit 2 must pass the exit check; failures: {:?}",
        report.failures()
    );
}
