//! Stub currency: compare each installed stub's stamped content sha
//! against caller-supplied expectations and report a verdict per path.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::format::{InstallIdentity, parse_stamp};

/// One path to check: where the stub would live and which guide sha the
/// caller expects there.
#[derive(Debug, Clone)]
pub struct StatusCheck {
    /// The stub's path, typically from a prior install or discovery.
    pub path: PathBuf,
    /// The content sha256 the caller expects the stub to point at.
    pub expected_sha256: String,
}

/// Currency verdict for one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StatusVerdict {
    /// No file at the path.
    Missing,
    /// Owned stamp whose content sha matches the expected sha.
    Current,
    /// Owned stamp whose content sha differs from the expected sha.
    Stale,
    /// A same-named file exists without a stamp owned by the caller.
    Foreign,
}

/// The verdict for one [`StatusCheck`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusOutcome {
    /// The checked path.
    pub path: PathBuf,
    /// The verdict.
    pub verdict: StatusVerdict,
}

/// Check currency of an installed stub set.
///
/// For each check: `missing` when no file exists, `current` when the owned
/// stamp's sha matches the expected sha, `stale` when it differs, and
/// `foreign` when the file exists without a stamp owned by `installer`.
/// Structured results only; nothing is printed (design D5). This module
/// never fetches content — callers supply the expected shas (design D3).
pub fn status(
    checks: &[StatusCheck],
    installer: &InstallIdentity,
    tool: &str,
) -> Vec<StatusOutcome> {
    checks
        .iter()
        .map(|check| StatusOutcome {
            path: check.path.clone(),
            verdict: verdict(&check.path, &check.expected_sha256, installer, tool),
        })
        .collect()
}

/// The currency verdict for one stub file: `missing` when unreadable,
/// `foreign` when no stamp owned by `installer` is present, otherwise
/// `current` or `stale` by comparing the stamped sha to `expected_sha256`.
fn verdict(
    path: &Path,
    expected_sha256: &str,
    installer: &InstallIdentity,
    tool: &str,
) -> StatusVerdict {
    let Ok(bytes) = std::fs::read(path) else {
        return StatusVerdict::Missing;
    };
    let Some(stamp) = parse_stamp(&String::from_utf8_lossy(&bytes)) else {
        return StatusVerdict::Foreign;
    };
    if !stamp.owned_by(installer, tool) {
        return StatusVerdict::Foreign;
    }
    sha_verdict(&stamp.content_sha256, expected_sha256)
}

/// `current` when the two shas match, `stale` otherwise.
fn sha_verdict(stamped_sha256: &str, expected_sha256: &str) -> StatusVerdict {
    if stamped_sha256 == expected_sha256 {
        StatusVerdict::Current
    } else {
        StatusVerdict::Stale
    }
}

/// Convenience: build [`StatusCheck`]s from a skill→path map and a
/// skill→expected-sha map, keyed by skill name.
///
/// Paths for skills absent from `paths` are skipped; checks whose skill has
/// no expected sha are skipped — the caller always supplies expectations.
pub fn status_checks(
    paths: &HashMap<String, PathBuf>,
    expected: &HashMap<String, String>,
) -> Vec<StatusCheck> {
    paths
        .iter()
        .filter_map(|(skill, path)| {
            expected.get(skill).map(|sha| StatusCheck {
                path: path.clone(),
                expected_sha256: sha.clone(),
            })
        })
        .collect()
}
