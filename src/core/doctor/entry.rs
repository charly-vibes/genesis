//! Translating lint results into doctor report entries.

use super::check::DoctorCheck;
use super::report::{CheckEntry, CheckStatus};
use crate::core::suite_linter::{LintResult, Severity};

/// Joined messages when every result is advisory (or there are none).
///
/// Empty results map to the standard "no issues found" pass message;
/// callers treat `None` as "at least one non-advisory result".
pub(super) fn advisory_message(results: &[LintResult]) -> Option<String> {
    if !results.iter().all(|r| r.severity == Severity::Advisory) {
        return None;
    }
    if results.is_empty() {
        return Some("no issues found".to_string());
    }
    Some(joined_messages(results))
}

/// Aggregate a check's lint results into a single report entry.
///
/// The status comes from the worst non-advisory result via
/// [`to_check_status`]; the message carries every result's message
/// (advisory lines included) joined with `"; "`. The fix command is taken
/// from the first non-advisory result.
pub(super) fn entry_from_lints(check: &dyn DoctorCheck, results: &[LintResult]) -> CheckEntry {
    let message = joined_messages(results);
    match worst_severity(results) {
        None => CheckEntry::pass(check.name(), check.description(), message),
        Some(severity) => CheckEntry {
            name: check.name().to_string(),
            description: check.description().to_string(),
            status: to_check_status(severity),
            message,
            fix: first_fix(results),
        },
    }
}

/// Messages of all non-advisory results.
pub(super) fn failing_messages(results: &[LintResult]) -> Vec<String> {
    results
        .iter()
        .filter(|r| r.severity != Severity::Advisory)
        .map(|r| r.message.clone())
        .collect()
}

/// Map lint severity to report status.
fn to_check_status(severity: Severity) -> CheckStatus {
    match severity {
        Severity::Advisory | Severity::Warning => CheckStatus::Warn,
        Severity::Error => CheckStatus::Fail,
    }
}

/// Worst non-advisory severity across the results, if any.
fn worst_severity(results: &[LintResult]) -> Option<Severity> {
    results
        .iter()
        .filter(|r| r.severity != Severity::Advisory)
        .map(|r| r.severity)
        .max_by_key(|s| match s {
            Severity::Error => 2,
            Severity::Warning => 1,
            Severity::Advisory => 0,
        })
}

/// Fix command of the first non-advisory result, if any.
fn first_fix(results: &[LintResult]) -> Option<String> {
    results
        .iter()
        .find(|r| r.severity != Severity::Advisory)
        .and_then(|r| r.fix.clone())
}

/// Every result's message joined with `"; "`.
fn joined_messages(results: &[LintResult]) -> String {
    results
        .iter()
        .map(|r| r.message.clone())
        .collect::<Vec<_>>()
        .join("; ")
}
