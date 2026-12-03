//! The error property: a failing envelope carries remediation naming a
//! command.

use serde_json::Value;

use super::{ConformanceFailure, Property, failure};

/// Error-channel check for failing envelopes.
///
/// For an envelope reporting failure, `data.remediation` carries at least
/// one entry with a non-empty command. Success envelopes (and unparseable
/// output, which the shape check reports) pass vacuously — the premise
/// "reports failure" does not hold.
pub(super) fn error_failures(value: Option<&Value>) -> Vec<ConformanceFailure> {
    let Some(value) = value else {
        return Vec::new();
    };
    if value.get("ok").and_then(Value::as_bool) != Some(false) {
        return Vec::new();
    }
    match value.pointer("/data/remediation").and_then(Value::as_array) {
        None => vec![failure(
            Property::Error,
            "error carries no remediation: `data.remediation` is absent or not an array",
        )],
        Some(entries) if entries.is_empty() => vec![failure(
            Property::Error,
            "error carries no remediation: `data.remediation` is empty",
        )],
        Some(entries) => remediation_without_command(entries),
    }
}

/// The failure when no remediation entry names a command; none when at
/// least one does.
fn remediation_without_command(entries: &[Value]) -> Vec<ConformanceFailure> {
    if entries.iter().any(names_command) {
        return Vec::new();
    }
    vec![failure(
        Property::Error,
        "error carries no remediation: no `data.remediation` entry names a command",
    )]
}

/// Whether a remediation/hint entry names a command: an object carrying a
/// non-empty `command`, or a bare string (the shared reader's entry
/// grammar).
fn names_command(entry: &Value) -> bool {
    let command = entry
        .get("command")
        .and_then(Value::as_str)
        .or_else(|| entry.as_str());
    command.is_some_and(|c| !c.is_empty())
}
