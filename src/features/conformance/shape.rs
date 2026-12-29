//! The shape property: the envelope's required members exist and are
//! well-typed.

use serde_json::Value;

use super::{ConformanceFailure, Property, failure};

/// Shape check for the envelope's required members.
///
/// Boolean `ok`, non-empty `envelope_version`, `cli_version`, and
/// `envelope_kind`, and a `data` member — one failure per violated member,
/// each naming the member.
pub(super) fn shape_failures(value: Option<&Value>) -> Vec<ConformanceFailure> {
    let Some(value) = value else {
        return vec![failure(
            Property::Shape,
            "output carries no JSON envelope (nothing parseable from the first `{`)",
        )];
    };
    let missing_data = if value.get("data").is_none() {
        vec![failure(Property::Shape, "missing member `data`")]
    } else {
        Vec::new()
    };
    missing_required_members(value)
        .into_iter()
        .chain(missing_data)
        .collect()
}

/// Failures for the scalar members: the non-boolean `ok` and the empty
/// version/kind strings, in member order.
fn missing_required_members(value: &Value) -> Vec<ConformanceFailure> {
    let ok_failure = if value.get("ok").and_then(Value::as_bool).is_none() {
        vec![failure(
            Property::Shape,
            "missing or non-boolean member `ok`",
        )]
    } else {
        Vec::new()
    };
    ok_failure
        .into_iter()
        .chain(empty_string_member_failures(value))
        .collect()
}

/// Failures for the string members, in member order.
fn empty_string_member_failures(value: &Value) -> Vec<ConformanceFailure> {
    ["envelope_version", "cli_version", "envelope_kind"]
        .into_iter()
        .filter(|member| empty_string_member(value, member))
        .map(|member| {
            failure(
                Property::Shape,
                format!("missing or empty member `{member}`"),
            )
        })
        .collect()
}

/// A string member is violated when absent, non-string, or empty.
fn empty_string_member(value: &Value, member: &str) -> bool {
    value
        .get(member)
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
}
