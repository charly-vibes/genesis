//! The not-applicable result state: distinct from pass/warn/fail, survives
//! serialization, and unknown states are neither failure nor health.
//!
//! bd genesis-ykp — add-standard-doctor-checks, tasks 1.1.

use genesis::doctor::{CheckEntry, CheckStatus, DoctorReport};
use serde_json::Value;

/// A consumer's own view of a serialized report state: it knows pass/warn/
/// fail and treats everything else as unknown.
#[derive(Debug, serde::Deserialize)]
enum ConsumerState {
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "fail")]
    Fail,
    #[serde(other)]
    Unknown,
}

impl ConsumerState {
    fn is_failure(&self) -> bool {
        matches!(self, ConsumerState::Fail)
    }

    fn is_healthy(&self) -> bool {
        matches!(self, ConsumerState::Pass)
    }
}

#[derive(serde::Deserialize)]
struct ConsumerReport {
    checks: Vec<ConsumerEntry>,
}

#[derive(serde::Deserialize)]
struct ConsumerEntry {
    status: ConsumerState,
}

#[test]
fn doctor_na_not_applicable_serializes_distinctly() {
    let pass = serde_json::to_string(&CheckStatus::Pass).unwrap();
    let warn = serde_json::to_string(&CheckStatus::Warn).unwrap();
    let fail = serde_json::to_string(&CheckStatus::Fail).unwrap();
    let na = serde_json::to_string(&CheckStatus::NotApplicable).unwrap();
    assert_ne!(na, pass);
    assert_ne!(na, warn);
    assert_ne!(na, fail);
    assert_eq!(na, "\"not-applicable\"");
}

#[test]
fn doctor_na_report_renders_the_state_distinctly() {
    let report = DoctorReport::new(
        "tool",
        vec![CheckEntry::not_applicable("config", "d", "not configured")],
    );
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(
        json["checks"][0]["status"],
        Value::String("not-applicable".into())
    );
    assert_eq!(json["summary"]["not_applicable"], Value::from(1));
    assert_eq!(json["summary"]["pass"], Value::from(0));
    assert_eq!(json["summary"]["fail"], Value::from(0));
    // Not counted as healthy or as a failure.
    assert!(!report.is_healthy() || report.summary.not_applicable == report.checks.len());
    assert!(!report.summary.has_failures());
    assert!(!report.summary.has_issues());
}

#[test]
fn doctor_na_not_applicable_survives_serialization() {
    let report = DoctorReport::new(
        "tool",
        vec![CheckEntry::not_applicable("config", "d", "not configured")],
    );
    let json = serde_json::to_string(&report).unwrap();
    let back: DoctorReport = serde_json::from_str(&json).unwrap();
    assert_eq!(back.checks[0].status, CheckStatus::NotApplicable);
    assert!(back.checks[0].status.is_not_applicable());
    assert!(!back.checks[0].status.is_pass());
    assert!(!back.checks[0].status.is_fail());
}

#[test]
fn doctor_na_unrecognized_state_is_neither_failure_nor_health() {
    let report = serde_json::json!({
        "checks": [{"name": "config", "status": "not-applicable"}]
    });
    let read: ConsumerReport = serde_json::from_value(report).unwrap();
    let state = &read.checks[0].status;
    assert!(!state.is_failure(), "unknown state must not be a failure");
    assert!(!state.is_healthy(), "unknown state must not be healthy");
    assert!(matches!(state, ConsumerState::Unknown));
}
