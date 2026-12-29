//! Receipt metadata tests: terminal outcome serialization, round-trips,
//! and receipt-carrying envelopes (add-aix-eval-loop §1).

// pretender: role=test
use super::*;

// ── Receipt metadata (add-aix-eval-loop §1) ─────────────────────

#[test]
fn test_terminal_outcome_variants_serialize_snake_case() {
    let cases = vec![
        (TerminalOutcome::Success, "success"),
        (TerminalOutcome::Failure, "failure"),
        (TerminalOutcome::Timeout, "timeout"),
        (TerminalOutcome::Cancelled, "cancelled"),
    ];

    for (outcome, expected) in cases {
        let json = serde_json::to_string(&outcome).require("value");
        assert_eq!(json, format!("\"{}\"", expected), "variant {:?}", outcome);
        let back: TerminalOutcome = serde_json::from_str(&json).require("value");
        assert_eq!(back, outcome, "round-trip of {:?}", outcome);
    }
}

#[test]
fn test_receipt_meta_round_trips() {
    let receipt = ReceiptMeta {
        terminal_outcome: TerminalOutcome::Timeout,
        attempt: 3,
        idempotency_key: Some("deploy-config-v2".into()),
        evidence: Some(ReceiptEvidence::file("/tmp/out.txt", None).require("build file evidence")),
    };

    let json = serde_json::to_string(&receipt).require("value");
    let back: ReceiptMeta = serde_json::from_str(&json).require("value");
    assert_eq!(back, receipt);
}

/// Exhaustive over the receipt field space: every terminal outcome ×
/// optionality of `idempotency_key` and `evidence`. Stands in for a
/// property test without adding a proptest dev-dependency.
#[test]
fn test_receipt_round_trip_preserves_all_fields() {
    let outcomes = [
        TerminalOutcome::Success,
        TerminalOutcome::Failure,
        TerminalOutcome::Timeout,
        TerminalOutcome::Cancelled,
    ];
    let optionals = [
        (None, None),
        (Some("idem-key".to_string()), None),
        (None, Some(typed_evidence())),
        (Some("idem-key".to_string()), Some(typed_evidence())),
    ];
    for outcome in outcomes {
        for (key, evidence) in optionals.iter() {
            let receipt = ReceiptMeta {
                terminal_outcome: outcome,
                attempt: 7,
                idempotency_key: key.clone(),
                evidence: evidence.clone(),
            };
            let json = serde_json::to_string(&receipt).require("serialize receipt");
            let back: ReceiptMeta = serde_json::from_str(&json).require("deserialize receipt");
            assert_eq!(back, receipt, "round-trip with {outcome:?}");
        }
    }
}

/// One typed evidence value reused across exhaustive round-trip cases.
fn typed_evidence() -> ReceiptEvidence {
    ReceiptEvidence::file("AGENTS.md", Some(digest())).require("build file evidence")
}

fn digest() -> crate::core::digest::Digest {
    use crate::core::digest::DigestAlgo;
    crate::core::digest::Digest::new(DigestAlgo::Sha256, &"a".repeat(64)).require("build digest")
}

// ── Typed receipt evidence (add-typed-receipt-evidence) ──────────

#[test]
fn file_evidence_carries_optional_digest() {
    let evidence = ReceiptEvidence::file("AGENTS.md", Some(digest())).require("build");
    let json = serde_json::to_string(&evidence).require("serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("parse");
    assert_eq!(
        parsed,
        serde_json::json!({
            "file": {
                "path": "AGENTS.md",
                "digest": format!("sha256:{}", "a".repeat(64)),
            }
        })
    );
    let back: ReceiptEvidence = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back, evidence);
}

#[test]
fn file_evidence_without_digest_omits_digest_key() {
    let evidence = ReceiptEvidence::file("AGENTS.md", None).require("build");
    let json = serde_json::to_string(&evidence).require("serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("parse");
    assert_eq!(parsed, serde_json::json!({"file": {"path": "AGENTS.md"}}));
    assert!(parsed["file"].get("digest").is_none());
    let back: ReceiptEvidence = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back, evidence);
}

#[test]
fn commit_evidence_serializes_single_key() {
    let evidence = ReceiptEvidence::commit("0f2fd34");
    let json = serde_json::to_string(&evidence).require("serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("parse");
    assert_eq!(parsed, serde_json::json!({"commit": {"rev": "0f2fd34"}}));
    let back: ReceiptEvidence = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back, evidence);
}

#[test]
fn command_evidence_records_exit_code() {
    let evidence = ReceiptEvidence::command("wai sync", Some(0));
    let json = serde_json::to_string(&evidence).require("serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("parse");
    assert_eq!(
        parsed,
        serde_json::json!({"command": {"line": "wai sync", "exit_code": 0}})
    );
    let back: ReceiptEvidence = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back, evidence);
}

#[test]
fn timed_out_command_evidence_has_no_exit_code() {
    let receipt = ReceiptMeta {
        terminal_outcome: TerminalOutcome::Timeout,
        attempt: 1,
        idempotency_key: None,
        evidence: Some(ReceiptEvidence::command("wai sync", None)),
    };
    let json = serde_json::to_string(&receipt).require("serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("parse");
    assert!(parsed["evidence"]["command"].get("exit_code").is_none());
    let back: ReceiptMeta = serde_json::from_str(&json).require("deserialize");
    assert_eq!(back, receipt);
    assert_eq!(back.terminal_outcome, TerminalOutcome::Timeout);
}

#[test]
fn relative_path_escaping_the_repository_is_refused() {
    let escaped = "../other/AGENTS.md";
    let built = ReceiptEvidence::file(escaped, None)
        .err()
        .require("expected refusal");
    assert!(
        built.contains(".."),
        "error must name the component: {built}"
    );
    let raw = serde_json::json!({"file": {"path": escaped}});
    let json = serde_json::to_string(&raw).require("serialize probe");
    let parsed = serde_json::from_str::<ReceiptEvidence>(&json)
        .err()
        .require("expected refusal");
    assert!(parsed.to_string().contains(".."), "error: {parsed}");
    assert!(ReceiptEvidence::file("src/main.rs", None).is_ok());
    assert!(ReceiptEvidence::file("/tmp/out.txt", None).is_ok());
}

#[test]
fn empty_file_evidence_path_is_refused() {
    let built = ReceiptEvidence::file("", None)
        .err()
        .require("expected refusal");
    assert!(!built.is_empty());
    let json = serde_json::to_string(&serde_json::json!({"file": {"path": ""}}))
        .require("serialize probe");
    assert!(serde_json::from_str::<ReceiptEvidence>(&json).is_err());
}

#[test]
fn unknown_evidence_variant_is_refused_by_the_genesis_type() {
    let json = serde_json::to_string(&serde_json::json!({"note": "looks fine"}))
        .require("serialize probe");
    let err = serde_json::from_str::<ReceiptEvidence>(&json)
        .err()
        .require("expected refusal");
    let message = err.to_string();
    assert!(
        message.contains("file") && message.contains("commit") && message.contains("command"),
        "error must name allowed variants: {message}"
    );
}

#[test]
fn ambiguous_evidence_object_is_refused() {
    let raw = serde_json::json!({
        "file": {"path": "AGENTS.md"},
        "commit": {"rev": "0f2fd34"},
    });
    let json = serde_json::to_string(&raw).require("serialize probe");
    assert!(serde_json::from_str::<ReceiptMeta>(&json).is_err());
    assert!(serde_json::from_str::<ReceiptEvidence>(&json).is_err());
}

#[test]
fn unknown_field_inside_evidence_variant_is_refused() {
    let raw = serde_json::json!({"file": {"path": "AGENTS.md", "size": 12}});
    let json = serde_json::to_string(&raw).require("serialize probe");
    assert!(serde_json::from_str::<ReceiptEvidence>(&json).is_err());
}

#[test]
fn receipt_round_trip_preserves_typed_evidence() {
    let receipt = ReceiptMeta {
        terminal_outcome: TerminalOutcome::Success,
        attempt: 2,
        idempotency_key: Some("sync-agent".into()),
        evidence: Some(
            ReceiptEvidence::file("AGENTS.md", Some(digest())).require("build file evidence"),
        ),
    };
    let env = Envelope::success(
        "0.1",
        "my-tool/1.0.0",
        EnvelopeKind::Ok,
        "hello",
        vec![],
        vec![],
    )
    .with_receipt(receipt.clone());
    let json = serde_json::to_string(&env).require("serialize envelope");
    let back: Envelope<String> = serde_json::from_str(&json).require("deserialize envelope");
    assert_eq!(back.receipt, Some(receipt));
}

#[test]
fn test_envelope_without_receipt_has_no_receipt_key() {
    let env = Envelope::success(
        "0.1",
        "my-tool/1.0.0",
        EnvelopeKind::Ok,
        "hello",
        vec![],
        vec![],
    );
    let json = serde_json::to_string(&env).require("value");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("value");
    assert!(parsed.get("receipt").is_none());
}

/// Proves `parse_envelope` stays lenient: an enriched envelope (receipt set)
/// must parse with no change to its return type.
#[test]
fn test_with_receipt_builder_round_trips_through_parse_envelope() {
    let receipt = ReceiptMeta {
        terminal_outcome: TerminalOutcome::Failure,
        attempt: 1,
        idempotency_key: Some("mutating-cmd".into()),
        evidence: Some(ReceiptEvidence::command("wai sync", None)),
    };
    let env = Envelope::success(
        "0.1",
        "my-tool/1.0.0",
        EnvelopeKind::Ok,
        "hello",
        vec![],
        vec![],
    )
    .with_receipt(receipt);
    assert!(env.receipt.is_some());

    let json = serde_json::to_string(&env).require("value");
    let outcome = crate::core::evals::parse_envelope(&json).require("value");
    assert_eq!(outcome, crate::core::evals::EnvelopeOutcome::Ok);

    // Full serde round-trip preserves the receipt.
    let back: Envelope<String> = serde_json::from_str(&json).require("value");
    assert_eq!(
        back.receipt.as_ref().map(|r| r.terminal_outcome),
        Some(TerminalOutcome::Failure)
    );
    assert_eq!(back.receipt.as_ref().map(|r| r.attempt), Some(1));
}

#[test]
fn test_receipt_optional_fields_omitted_when_none() {
    let receipt = ReceiptMeta {
        terminal_outcome: TerminalOutcome::Success,
        attempt: 1,
        idempotency_key: None,
        evidence: None,
    };
    let json = serde_json::to_string(&receipt).require("value");
    let parsed: serde_json::Value = serde_json::from_str(&json).require("value");
    assert!(parsed.get("idempotency_key").is_none());
    assert!(parsed.get("evidence").is_none());
}
