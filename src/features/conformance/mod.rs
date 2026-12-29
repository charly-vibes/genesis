//! The conformance kit: one call asserting the fleet-wide output contract.
//!
//! genesis-ffc (`openspec/changes/add-envelope-conformance-kit`). Every tool
//! that adopts the shared envelope used to hand-write its own compatibility
//! test, each asserting a different subset — a tool could claim conformance
//! while emitting an envelope a fleet reader cannot parse. This module is the
//! shared statement: a tool captures one command invocation's stdout and exit
//! code, calls [`conformance_report`], and asserts the properties it owes
//! with [`assert_conforms`]:
//!
//! - **shape** — a boolean `ok`, non-empty `envelope_version`,
//!   `cli_version`, and `envelope_kind`, and a `data` member;
//! - **error** — for an envelope reporting failure, a `data.remediation`
//!   carrying at least one entry with a non-empty command;
//! - **hint** — for an envelope reporting failure, a non-empty command list
//!   resolved through [`crate::core::evals::parse_envelope`], the same reader the
//!   fleet's evaluations use;
//! - **exit** — `ok: true` exits zero, `ok: false` exits non-zero
//!   (compared as success/non-success, never the exact code).
//!
//! ## Design notes
//!
//! - **Library, not CLI.** The assertions run inside the consumer's test
//!   process, where its types and fixtures live. A subprocess CLI would need
//!   a serialization contract for the failures — more surface, less signal.
//! - **Assert through the shared reader.** The hint check goes through
//!   [`crate::core::evals::parse_envelope`], never a private copy of the parsing
//!   logic — private copies are exactly how the three hint-channel variants
//!   appeared in the first place.
//! - **Report all violations, not the first.** [`conformance_report`]
//!   evaluates every property; the checks are independent, and
//!   short-circuiting hides the second bug until the next run.
//! - **Writer shape, reader tolerance.** A tool that emits the legacy
//!   top-level `hints` error channel passes the hint check (the shared
//!   reader tolerates it) but fails the error check (remediation missing).
//!   The reader is tolerant for legacy producers; the kit holds new
//!   producers to the contract.
//!
//! The kit asserts presence and resolvability, never content quality —
//! whether a remediation is a *good* suggestion is not the output
//! contract's business.

mod error;
mod exit_code;
mod hint;
mod shape;

use serde_json::Value;

/// Every property the kit can check, in report order.
pub const ALL_PROPERTIES: &[&str] = &["shape", "error", "hint", "exit"];

/// One of the four properties the kit asserts.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    /// The envelope shape: `ok`, `envelope_version`, `cli_version`,
    /// `envelope_kind`, `data`.
    Shape,
    /// The error channel.
    ///
    /// A failing envelope carries remediation with a command.
    Error,
    /// The hint channel: a failing envelope's hints resolve through the
    /// shared reader.
    Hint,
    /// The exit-code mapping: success exits zero, failure exits non-zero.
    Exit,
}

impl Property {
    /// The property's name as used in [`assert_conforms`] and
    /// [`ALL_PROPERTIES`].
    pub fn name(self) -> &'static str {
        match self {
            Property::Shape => "shape",
            Property::Error => "error",
            Property::Hint => "hint",
            Property::Exit => "exit",
        }
    }

    /// The property named `name`, or `None` when no property bears it.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "shape" => Some(Property::Shape),
            "error" => Some(Property::Error),
            "hint" => Some(Property::Hint),
            "exit" => Some(Property::Exit),
            _ => None,
        }
    }
}

impl std::fmt::Display for Property {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One violated property, naming what the kit saw.
///
#[derive(Debug, Clone)]
pub struct ConformanceFailure {
    /// The property that was violated.
    pub property: Property,
    /// What the kit saw, naming the missing member or channel.
    pub message: String,
}

impl std::fmt::Display for ConformanceFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.property, self.message)
    }
}

/// The result of running every check against one captured invocation.
#[derive(Debug, Clone)]
pub struct ConformanceReport {
    failures: Vec<ConformanceFailure>,
}

impl ConformanceReport {
    /// Every violated property, in [`ALL_PROPERTIES`] order.
    pub fn failures(&self) -> &[ConformanceFailure] {
        &self.failures
    }

    /// Whether the property passed (no failure names it).
    pub fn is_conforming(&self, property: Property) -> bool {
        self.failures.iter().all(|f| f.property != property)
    }
}

/// Why an assertion did not hold: every violation of the checked
/// properties, one line each.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ConformanceError(String);

/// Run every check against one captured invocation.
///
/// `stdout` is the captured standard output (preamble tolerated — the first
/// `{` starts the payload, mirroring the shared reader) and `exit_code` the
/// invocation's exit status. Every property is evaluated; use
/// [`assert_conforms`] to select the subset the caller owes.
pub fn conformance_report(stdout: &str, exit_code: i32) -> ConformanceReport {
    let value: Option<Value> = serde_json::from_str(payload_of(stdout)).ok();
    let mut failures = Vec::new();
    failures.extend(shape::shape_failures(value.as_ref()));
    failures.extend(error::error_failures(value.as_ref()));
    failures.extend(hint::hint_failures(stdout));
    failures.extend(exit_code::exit_failures(value.as_ref(), exit_code));
    ConformanceReport { failures }
}

/// Assert that the report carries no violation of the named properties.
///
/// `checked` names properties from [`ALL_PROPERTIES`]; an unknown name is a
/// usage error listing the known ones. On violation, the error lists every
/// failure of the checked properties — never just the first.
pub fn assert_conforms(
    report: &ConformanceReport,
    checked: &[&str],
) -> Result<(), ConformanceError> {
    let checked_properties = checked_properties(checked)?;
    let violations: Vec<&ConformanceFailure> = report
        .failures
        .iter()
        .filter(|f| checked_properties.contains(&f.property))
        .collect();
    if violations.is_empty() {
        return Ok(());
    }
    Err(conformance_error(&checked_properties, &violations))
}

/// The [`Property`] list named by `checked`, deduplicated in order.
fn checked_properties(checked: &[&str]) -> Result<Vec<Property>, ConformanceError> {
    let mut properties = Vec::new();
    for name in checked {
        let property = Property::from_name(name).ok_or_else(|| unknown_property(name))?;
        if !properties.contains(&property) {
            properties.push(property);
        }
    }
    Ok(properties)
}

/// The usage error for a property name the kit does not know.
fn unknown_property(name: &str) -> ConformanceError {
    ConformanceError(format!(
        "unknown conformance property `{name}`; known properties: {}",
        ALL_PROPERTIES.join(", ")
    ))
}

/// The assertion error: every violation of the checked properties, one
/// line each, under the violated-count summary.
fn conformance_error(checked: &[Property], violations: &[&ConformanceFailure]) -> ConformanceError {
    let checked_names: Vec<&str> = checked.iter().map(|p| p.name()).collect();
    ConformanceError(format!(
        "output does not conform ({} of {} properties violated):{}",
        violations.len(),
        checked_names.join(", "),
        violations
            .iter()
            .map(|f| format!("\n  {f}"))
            .collect::<String>(),
    ))
}

/// The envelope payload of captured stdout: everything from the first `{`,
/// or the whole output when no `{` is present (the shared reader's rule).
fn payload_of(stdout: &str) -> &str {
    match stdout.find('{') {
        Some(start) => &stdout[start..],
        None => stdout,
    }
}

fn failure(property: Property, message: impl Into<String>) -> ConformanceFailure {
    ConformanceFailure {
        property,
        message: message.into(),
    }
}
