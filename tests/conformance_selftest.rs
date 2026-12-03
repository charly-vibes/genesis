//! Genesis-side self-test: the kit runs against genesis's own fixtures.
//!
//! Tasks 3.1–3.2 of `add-envelope-conformance-kit` (beads genesis-ffc).
//!
//! Envelopes built with genesis's own constructors — not hand-written JSON —
//! must pass the kit's whole contract, so the kit cannot rot against the
//! real writer. A deliberately malformed envelope must be reported as
//! non-conforming.

use genesis::conformance::{assert_conforms, conformance_report};
use genesis::envelope::{Envelope, EnvelopeKind, ErrorResult, RemediationEntry, UnmetClause};

/// A genesis-built success envelope, serialized exactly as a tool prints it.
fn genesis_success_stdout() -> String {
    let env = Envelope::success(
        "0.1",
        "genesis-vibes/0.16.0",
        EnvelopeKind::Ok,
        "done",
        vec![],
        vec![],
    );
    serde_json::to_string(&env).expect("serialize envelope")
}

/// A genesis-built error envelope: `ErrorResult` carries one remediation
/// entry (Invariant 3.2.5 — a bare error without a fix is never emitted).
fn genesis_error_stdout() -> String {
    let err = ErrorResult::new(
        "ERR_CONFIG_MISSING",
        "no .genesis/tools.toml found",
        None,
        None,
        None,
        Vec::<UnmetClause>::new(),
        vec![RemediationEntry {
            command: "genesis init".to_string(),
            description: "scaffold the manifest".to_string(),
        }],
    )
    .expect("remediation is non-empty");
    let env = Envelope::error("0.1", "genesis-vibes/0.16.0", err, Vec::new());
    serde_json::to_string(&env).expect("serialize envelope")
}

/// Task 3.1: genesis's own success envelope conforms to the whole contract.
#[test]
fn genesis_built_success_envelope_conforms() {
    let report = conformance_report(&genesis_success_stdout(), 0);
    assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect("a genesis-built success envelope must conform");
    assert!(
        report.failures().is_empty(),
        "a genesis-built success envelope must produce no failures: {:?}",
        report.failures()
    );
}

/// Task 3.1: genesis's own error envelope conforms to the whole contract.
#[test]
fn genesis_built_error_envelope_conforms() {
    let report = conformance_report(&genesis_error_stdout(), 1);
    assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect("a genesis-built error envelope must conform");
    assert!(
        report.failures().is_empty(),
        "a genesis-built error envelope must produce no failures: {:?}",
        report.failures()
    );
}

/// Task 3.2: a deliberately malformed envelope is reported as
/// non-conforming — the kit cannot rot into approving anything.
#[test]
fn malformed_envelope_is_reported_non_conforming() {
    let report = conformance_report("panic: boom", 101);
    let err = assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect_err("a non-JSON panic line must not conform");
    assert!(
        err.to_string().contains("shape"),
        "the report must name the violated shape property; got: {err}"
    );

    // An envelope-shaped payload missing members fails too.
    let report = conformance_report(r#"{"ok": false}"#, 1);
    assert_conforms(&report, &["shape", "error", "hint", "exit"])
        .expect_err("an `ok: false` envelope with no other members must not conform");
}
