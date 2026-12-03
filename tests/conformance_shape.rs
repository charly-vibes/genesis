//! RED tests for the conformance kit's shape check.
//!
//! Task 1.1 of `add-envelope-conformance-kit` (beads genesis-ffc).
//!
//! Spec delta: `openspec/changes/add-envelope-conformance-kit/specs/conformance/spec.md`
//! — "Envelope shape conformance": a captured output carrying a genesis-shaped
//! envelope passes the shape check; an envelope missing `envelope_kind` (and
//! each other member in turn) fails, and the failure names the missing member.

use genesis::conformance::{Property, conformance_report};
use genesis::envelope::{Envelope, EnvelopeKind};

/// A genesis-shaped envelope, serialized exactly as a tool would print it.
fn genesis_envelope_stdout() -> String {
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

/// Scenario: a conforming envelope passes the shape check.
#[test]
fn conforming_envelope_passes_the_shape_check() {
    let report = conformance_report(&genesis_envelope_stdout(), 0);
    assert!(
        report.is_conforming(Property::Shape),
        "a genesis-shaped envelope must pass the shape check; failures: {:?}",
        report.failures()
    );
}

/// Scenario: an envelope missing a member fails the shape check, and the
/// failure names the missing member — each member removed in turn.
#[test]
fn missing_member_fails_the_shape_check_and_names_it() {
    let members = [
        "ok",
        "envelope_version",
        "cli_version",
        "envelope_kind",
        "data",
    ];
    let full: serde_json::Value =
        serde_json::from_str(&genesis_envelope_stdout()).expect("parse envelope");

    for member in members {
        let mut value = full.clone();
        value
            .as_object_mut()
            .expect("envelope is an object")
            .remove(member);
        let stdout = serde_json::to_string(&value).expect("serialize envelope");
        let report = conformance_report(&stdout, 0);

        let shape_failures: Vec<_> = report
            .failures()
            .iter()
            .filter(|f| f.property == Property::Shape)
            .collect();
        assert!(
            !shape_failures.is_empty(),
            "removing `{member}` must fail the shape check; serialized: {stdout}"
        );
        assert!(
            shape_failures.iter().all(|f| f.message.contains(member)),
            "the shape failure must name the missing member `{member}`; got: {:?}",
            shape_failures
        );
    }
}

/// A preamble before the envelope does not break the shape check — the
/// kit reads from the first `{`, like the shared reader.
#[test]
fn preamble_before_the_envelope_is_tolerated() {
    let stdout = format!(
        "Using default project name: wai\n{}",
        genesis_envelope_stdout()
    );
    let report = conformance_report(&stdout, 0);
    assert!(
        report.is_conforming(Property::Shape),
        "a preamble before a genesis-shaped envelope must not fail the shape check; \
         failures: {:?}",
        report.failures()
    );
}
