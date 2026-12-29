//! The exit property: the envelope's `ok` agrees with the invocation's
//! exit status.

use serde_json::Value;

use super::{ConformanceFailure, Property, failure};

/// Exit-code check: `ok` must agree with the invocation's exit status.
///
/// Compared as success/non-success only — a tool mapping "needs attention"
/// to exit 2 conforms.
pub(super) fn exit_failures(value: Option<&Value>, exit_code: i32) -> Vec<ConformanceFailure> {
    let Some(value) = value else {
        return Vec::new();
    };
    match value.get("ok").and_then(Value::as_bool) {
        Some(true) if exit_code == 0 => Vec::new(),
        Some(true) => vec![failure(
            Property::Exit,
            format!("envelope reports success (`ok: true`) but exited {exit_code}"),
        )],
        Some(false) if exit_code != 0 => Vec::new(),
        Some(false) => vec![failure(
            Property::Exit,
            "envelope reports failure (`ok: false`) but exited 0",
        )],
        None => Vec::new(),
    }
}
