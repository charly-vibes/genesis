//! The hint property: a failing envelope's hint commands resolve through
//! the shared reader to a non-empty list.

use super::{ConformanceFailure, Property, failure};

/// Hint-channel check: for an envelope reporting failure, the hint commands
/// non-empty list via the shared reader.
///
/// The hints resolve through [`crate::core::evals::parse_envelope`]; an output the
/// shared reader cannot read fails here too — that is the property the
/// fleet's evaluations depend on.
pub(super) fn hint_failures(stdout: &str) -> Vec<ConformanceFailure> {
    match crate::core::evals::parse_envelope(stdout) {
        Err(e) => vec![failure(
            Property::Hint,
            format!("the shared reader cannot resolve the envelope's hints: {e}"),
        )],
        Ok(crate::core::evals::EnvelopeOutcome::Ok) => Vec::new(),
        Ok(crate::core::evals::EnvelopeOutcome::Error {
            hint_commands,
            malformed_hints,
            ..
        }) => missing_hints(&hint_commands, malformed_hints),
    }
}

/// The hint-channel outcome for a parsed error envelope: pass when at
/// least one command resolves, otherwise fail naming the entries dropped
/// for naming no command.
fn missing_hints(hint_commands: &[String], malformed_hints: usize) -> Vec<ConformanceFailure> {
    if !hint_commands.is_empty() {
        return Vec::new();
    }
    let dropped = if malformed_hints > 0 {
        format!(" ({malformed_hints} entries were dropped for naming no command)")
    } else {
        String::new()
    };
    vec![failure(
        Property::Hint,
        format!(
            "error envelope names no command in any hint channel \
             (`data.remediation` and top-level `hints`){dropped}"
        ),
    )]
}
