//! RED tests for the conformance kit's aggregating entry points.
//!
//! Task 1.7 of `add-envelope-conformance-kit` (beads genesis-ffc).
//!
//! Spec delta: `openspec/changes/add-envelope-conformance-kit/specs/conformance/spec.md`
//! — "One-call use from a tool's own suite": when a captured output violates
//! the shape, error, hint and exit-code properties at once, one kit
//! invocation reports each violated property and does not stop at the first.

use genesis::conformance::{Property, assert_conforms, conformance_report};

/// One captured output violating everything at once: no `envelope_kind` and
/// no `data` (shape), no remediation on a failure envelope (error), no
/// command in any channel (hint), and exit 0 on a failure envelope (exit).
fn everything_violated() -> (String, i32) {
    let stdout = r#"{
        "ok": false,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0"
    }"#;
    (stdout.to_string(), 0)
}

/// Scenario: a single call reports every violated property.
#[test]
fn one_invocation_reports_every_violated_property() {
    let (stdout, exit_code) = everything_violated();
    let report = conformance_report(&stdout, exit_code);

    for property in [
        Property::Shape,
        Property::Error,
        Property::Hint,
        Property::Exit,
    ] {
        assert!(
            !report.is_conforming(property),
            "one invocation must report the violated `{property}` property; failures: {:?}",
            report.failures()
        );
    }
    // The shape check contributes one failure per missing member; the point
    // here is that every property is evaluated — nothing stops at the first.
    assert!(
        report.failures().len() >= 4,
        "each violated property is reported; failures: {:?}",
        report.failures()
    );
}

/// `assert_conforms` aggregates: its error lists every violation, not just
/// the first.
#[test]
fn assert_conforms_lists_every_violation() {
    let (stdout, exit_code) = everything_violated();
    let report = conformance_report(&stdout, exit_code);
    let err = assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect_err("the fully violated output must not conform");
    let message = err.to_string();

    for property in ["shape", "error", "hint", "exit"] {
        assert!(
            message.contains(property),
            "the aggregate error must name the `{property}` violation; got: {message}"
        );
    }
}

/// A conforming output passes the whole contract in one call.
#[test]
fn conforming_output_passes_in_one_call() {
    let stdout = r#"{
        "ok": true,
        "envelope_version": "0.1",
        "cli_version": "my-tool/1.0.0",
        "envelope_kind": "ok",
        "data": { "rows": 3 }
    }"#;
    let report = conformance_report(stdout, 0);
    assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect("a conforming success output must pass the whole contract");
    assert!(
        report.failures().is_empty(),
        "a conforming output must produce no failures: {:?}",
        report.failures()
    );

    // A subset of properties is equally valid — a success-only command may
    // owe no error/hint checks.
    assert_conforms(&report, &["shape", "exit"]).expect("subset assertion holds");
}

/// An unknown property name is a usage error naming the known properties.
#[test]
fn unknown_property_name_is_a_usage_error() {
    let report = conformance_report(r#"{"ok": true, "data": {}}"#, 0);
    let err = assert_conforms(&report, &["silhouette"])
        .expect_err("an unknown property must not assert anything");
    assert!(
        err.to_string().contains("shape"),
        "the usage error must list the known properties; got: {err}"
    );
}
