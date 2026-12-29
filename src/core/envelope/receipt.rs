//! Receipt metadata for envelopes: terminal outcome, retry identity, and
//! user-visible evidence of a command run (add-aix-eval-loop D1).

use crate::core::digest::Digest;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

/// Terminal outcome of a command run, recorded in a [`ReceiptMeta`].
///
/// Every external boundary needs an ending — silence cannot be neutral
/// (B173). Timeout is explicit so a deadline hit is never mistaken for a
/// silent failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalOutcome {
    /// The run completed successfully.
    Success,
    /// The run completed with a failure.
    Failure,
    /// The run hit its deadline. Independent of the envelope's `ok` field:
    /// a delivered result with a timed-out follow-up is representable.
    Timeout,
    /// The run was cancelled before reaching a terminal state.
    Cancelled,
}

/// Receipt metadata recording the terminal outcome, retry identity, and
/// user-visible evidence of a command run (add-aix-eval-loop D1).
///
/// Attached to an envelope via
/// [`Envelope::with_receipt`](super::Envelope::with_receipt); tools decide
/// which commands qualify as mutating and what evidence means for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptMeta {
    /// How the run ended.
    pub terminal_outcome: TerminalOutcome,
    /// 1-based attempt counter; retried runs of the same mutating command
    /// carry increasing numbers.
    pub attempt: u32,
    /// Optional key shared by attempts of the same logical command, so
    /// duplicates and retries are distinguishable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Optional verifiable statement of the user-visible edge — typed
    /// receipt evidence, not free-form narrative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<ReceiptEvidence>,
}

/// Typed receipt evidence (add-typed-receipt-evidence): exactly one of a
/// file (with an optional algorithm-tagged digest), a commit revision, or a
/// command line with its exit code. Serializes as an object with exactly
/// one key naming the variant; unknown variants, ambiguous multi-key
/// objects, and unknown fields inside a variant are refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "RawEvidence"
)]
pub enum ReceiptEvidence {
    /// A file at `path`, optionally with its content digest. `path` is
    /// absolute or repository-root-relative and never escapes via `..`.
    File {
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        digest: Option<Digest>,
    },
    /// A git revision that carries the change.
    Commit { rev: String },
    /// A command line, with the exit code when the process exited.
    Command {
        line: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        exit_code: Option<i32>,
    },
}

/// Deserialization shim: serde's derived impl cannot validate, so the raw
/// shape is decoded first and [`ReceiptEvidence::try_from`] enforces the
/// path rule before the typed value exists.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum RawEvidence {
    File {
        path: String,
        digest: Option<Digest>,
    },
    Commit {
        rev: String,
    },
    Command {
        line: String,
        exit_code: Option<i32>,
    },
}

impl TryFrom<RawEvidence> for ReceiptEvidence {
    type Error = String;

    fn try_from(raw: RawEvidence) -> Result<Self, String> {
        match raw {
            RawEvidence::File { path, digest } => {
                validate_file_path(&path)?;
                Ok(ReceiptEvidence::File { path, digest })
            }
            RawEvidence::Commit { rev } => Ok(ReceiptEvidence::Commit { rev }),
            RawEvidence::Command { line, exit_code } => {
                Ok(ReceiptEvidence::Command { line, exit_code })
            }
        }
    }
}

impl ReceiptEvidence {
    /// File evidence for `path`, refused when the path is empty or a
    /// relative path escaping the repository root.
    pub fn file(path: impl Into<String>, digest: Option<Digest>) -> Result<Self, String> {
        let path = path.into();
        validate_file_path(&path)?;
        Ok(ReceiptEvidence::File { path, digest })
    }

    /// Commit evidence for a git revision.
    pub fn commit(rev: impl Into<String>) -> Self {
        ReceiptEvidence::Commit { rev: rev.into() }
    }

    /// Command evidence for `line`, with the exit code when the process
    /// exited (None for a timed-out or cancelled run).
    pub fn command(line: impl Into<String>, exit_code: Option<i32>) -> Self {
        ReceiptEvidence::Command {
            line: line.into(),
            exit_code,
        }
    }
}

/// A file evidence path is absolute or repository-root-relative; a relative
/// path must not contain a `..` component, and an empty path is refused.
/// The error names the offending component so the fix is visible at the
/// producer.
fn validate_file_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("file evidence path must not be empty".to_string());
    }
    let escapes = Path::new(path)
        .components()
        .any(|c| c == Component::ParentDir);
    if escapes {
        return Err(format!(
            "relative file evidence path must not contain a `..` component: {path:?}"
        ));
    }
    Ok(())
}
