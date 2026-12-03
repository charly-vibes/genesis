//! P1: error envelope exposes its fix.

use super::TestUnwrap;

use genesis::envelope::{
    Envelope, EnvelopeOutcome, ErrorResult, RemediationEntry, parse_envelope_value,
};
use hegel::TestCase;
use hegel::generators as gs;

const REMEDIATION_COMMANDS: [&str; 3] = [
    "genesis doctor --fix",
    "genesis doctor",
    "genesis status --json",
];

fn remediation_entry(command: &str) -> RemediationEntry {
    RemediationEntry {
        command: command.to_string(),
        description: "run the suggested fix".to_string(),
    }
}

/// Parse an error envelope, returning its `hint_commands`; an `Ok` outcome
/// is a contract violation.
fn parse_error_hints(json: serde_json::Value, context: &str) -> Vec<String> {
    match parse_envelope_value(&json).require("envelope parses") {
        EnvelopeOutcome::Error { hint_commands, .. } => hint_commands,
        EnvelopeOutcome::Ok => panic!("{context}: ok:false envelope parsed as Ok"),
    }
}

/// Every remediation command must be visible in `hint_commands`.
fn assert_commands_visible(entries: &[RemediationEntry], hint_commands: &[String], context: &str) {
    for entry in entries {
        assert!(
            hint_commands.iter().any(|c| c.contains(&entry.command)),
            "{context} lost remediation command {:?}: {hint_commands:?}",
            entry.command
        );
    }
}

/// Property `error-envelope-exposes-its-fix` (GREEN, constructor→reader and
/// serde-roundtrip paths): for every `ErrorResult` the constructor can
/// build, every `data.remediation[].command` appears in
/// `parse_envelope_value`'s `hint_commands` — both straight from the
/// constructor and after a serde roundtrip through `Envelope<ErrorResult>`.
#[hegel::test(test_cases = 100)]
fn error_envelope_exposes_every_remediation_command(tc: TestCase) {
    let picks: Vec<usize> = tc.draw(
        gs::vecs(gs::integers::<usize>().max_value(2))
            .min_size(1)
            .max_size(3),
    );
    let entries: Vec<RemediationEntry> = picks
        .iter()
        .map(|i| remediation_entry(REMEDIATION_COMMANDS[*i]))
        .collect();

    let err = ErrorResult::new(
        "E_TEST",
        "something failed",
        None,
        None,
        None,
        vec![],
        entries.clone(),
    )
    .require("constructor accepts non-empty remediation");
    let env = Envelope::error("1.0.0", "hegel-props/0.1.0", err, vec![]);

    let json = serde_json::to_value(&env).require("envelope serializes");
    let direct = parse_error_hints(json, "direct");
    assert!(
        !entries.is_empty(),
        "generator must draw at least one remediation entry"
    );
    assert!(
        !direct.is_empty(),
        "an error envelope with remediation must expose at least one hint command"
    );
    assert_commands_visible(&entries, &direct, "direct");
    assert_exposes_fix_after_roundtrip(&env, &entries);
}

/// The same visibility contract after a serde roundtrip: serialization
/// must not lose the error channel the reader unions.
fn assert_exposes_fix_after_roundtrip(env: &Envelope<ErrorResult>, entries: &[RemediationEntry]) {
    let text = serde_json::to_string(env).require("envelope serializes to text");
    let back: Envelope<ErrorResult> = serde_json::from_str(&text).require("envelope roundtrips");
    let json2 = serde_json::to_value(&back).require("roundtripped envelope serializes");
    let roundtripped = parse_error_hints(json2, "roundtrip");
    assert_commands_visible(entries, &roundtripped, "roundtrip");
}

/// Property `error-envelope-exposes-its-fix` (GREEN, P1c): an error envelope
/// that names no fix anywhere reports zero commands — the reader never
/// synthesizes phantom commands — and entries without commands are counted
/// as `malformed_hints`, not silently dropped into the command list.
#[test]
fn error_envelope_with_no_fix_reports_zero_commands_faithfully() {
    let envelope_json = r#"{
        "ok": false,
        "envelope_version": "1.0.0",
        "cli_version": "t/0.1.0",
        "envelope_kind": "error",
        "data": {
            "code": "E_X",
            "message": "m",
            "rule_name": null,
            "spec_ref": null,
            "entity_id": null,
            "unmet_clauses": [],
            "remediation": []
        },
        "warnings": [],
        "hints": null,
        "meta": { "duration_ms": 0, "tx": null, "request_id": null }
    }"#;
    let value: serde_json::Value =
        serde_json::from_str(envelope_json).require("fixture is valid JSON");
    match parse_envelope_value(&value).require("envelope parses") {
        EnvelopeOutcome::Error {
            hint_commands,
            malformed_hints,
            ..
        } => {
            assert!(
                hint_commands.is_empty(),
                "phantom commands synthesized from an empty envelope: {hint_commands:?}"
            );
            assert_eq!(
                malformed_hints, 0,
                "empty remediation miscounted as malformed"
            );
        }
        EnvelopeOutcome::Ok => panic!("ok:false envelope parsed as Ok"),
    }

    let no_command = envelope_json.replace(
        r#""remediation": []"#,
        r#""remediation": [{"description": "no command here"}]"#,
    );
    let value: serde_json::Value =
        serde_json::from_str(&no_command).require("fixture is valid JSON");
    match parse_envelope_value(&value).require("envelope parses") {
        EnvelopeOutcome::Error {
            hint_commands,
            malformed_hints,
            ..
        } => {
            assert!(
                hint_commands.is_empty(),
                "command-less entry became a command: {hint_commands:?}"
            );
            assert_eq!(
                malformed_hints, 1,
                "command-less entry not reported as malformed"
            );
        }
        EnvelopeOutcome::Ok => panic!("ok:false envelope parsed as Ok"),
    }
}
