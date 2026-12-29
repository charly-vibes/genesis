//! Stub removal: delete the stub at a path only when its stamp names the
//! caller as the owner; foreign files are reported and never touched.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::format::{ForeignReason, InstallIdentity, Stamp, parse_stamp};

/// What one removal found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RemoveOutcome {
    /// The owned stub was deleted (or would be, under dry-run).
    Removed {
        /// The deleted path.
        path: PathBuf,
        /// Whether this was a dry run: nothing was deleted.
        dry_run: bool,
    },
    /// No file at the target path.
    Missing {
        /// The absent path.
        path: PathBuf,
    },
    /// A file exists that the caller does not own; left in place.
    Foreign {
        /// The retained path.
        path: PathBuf,
        /// Why the file counts as foreign.
        reason: ForeignReason,
    },
}

/// Remove the stub at `path` — but only if its stamp names `installer` as
/// the owner.
///
/// Foreign files are reported in the outcome and never deleted. With
/// `dry_run`, nothing is deleted and the outcome reports what would have
/// happened.
pub fn remove(
    path: &Path,
    installer: &InstallIdentity,
    tool: &str,
    dry_run: bool,
) -> RemoveOutcome {
    let foreign = |reason| RemoveOutcome::Foreign {
        path: path.into(),
        reason,
    };
    let stamp = match read_stamp(path) {
        Ok(Some(stamp)) => stamp,
        Ok(None) => return RemoveOutcome::Missing { path: path.into() },
        Err(reason) => return foreign(reason),
    };
    if !stamp.owned_by(installer, tool) {
        return foreign(ForeignReason::OtherInstaller);
    }
    delete_owned(path, dry_run)
}

/// Read and parse the stamp at `path`: `Ok(None)` when the file cannot be
/// read, `Err(ForeignReason::NoStamp)` when it exists without a stamp.
fn read_stamp(path: &Path) -> Result<Option<Stamp>, ForeignReason> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(None);
    };
    parse_stamp(&String::from_utf8_lossy(&bytes))
        .map(Some)
        .ok_or(ForeignReason::NoStamp)
}

/// Remove an already-owned stub at `path`, reporting a dry run without
/// touching the file; an unloadable file counts as missing.
fn delete_owned(path: &Path, dry_run: bool) -> RemoveOutcome {
    if dry_run {
        return RemoveOutcome::Removed {
            path: path.into(),
            dry_run: true,
        };
    }
    match std::fs::remove_file(path) {
        Ok(()) => RemoveOutcome::Removed {
            path: path.into(),
            dry_run: false,
        },
        Err(_) => RemoveOutcome::Missing { path: path.into() },
    }
}
