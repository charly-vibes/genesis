//! Stub installation: render a stub and write it atomically to
//! `<target_dir>/<skill>.md`, refusing unprefixed skill names and
//! unowned replacements.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::format::{ForeignReason, StubError, StubParams, parse_stamp, render_stub};

/// What one install did (or would do, under dry-run).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstallOutcome {
    /// The stub's target path: `<target_dir>/<skill>.md`.
    pub path: PathBuf,
    /// Whether an existing file was replaced (owned replacement or force).
    pub replaced: bool,
    /// Whether this was a dry run: nothing was written.
    pub dry_run: bool,
}

/// Install a stub at `<target_dir>/<skill>.md`.
///
/// Refuses an unprefixed skill name before touching the filesystem
/// (collision policy). Refuses to replace a same-named file the caller
/// does not own — no stamp, or stamped by another installer — unless
/// `force` is set; a forced install replaces and restamps the foreign
/// file. Writes atomically via [`crate::core::fs::atomic_write`], creating
/// `target_dir` first when needed. With `dry_run`, no file or directory is
/// created and the outcome reports what would have happened.
pub fn install(
    params: &StubParams,
    target_dir: &Path,
    dry_run: bool,
    force: bool,
) -> Result<InstallOutcome, StubError> {
    check_prefix(params)?;
    let path = target_dir.join(format!("{}.md", params.skill));
    refuse_foreign(&path, params, force)?;
    write_stub(&path, target_dir, params, dry_run)
}

/// Refuse to replace `path` when it is foreign to `params` and `force`
/// is not set (collision policy).
fn refuse_foreign(path: &Path, params: &StubParams, force: bool) -> Result<(), StubError> {
    if let Some(reason) = foreign_reason(path, params)?
        && !force
    {
        return Err(StubError::Foreign {
            path: path.to_path_buf(),
            installer: params.installer.name.clone(),
            reason,
        });
    }
    Ok(())
}

/// The would-be outcome of a dry run: nothing is written.
fn dry_run_outcome(path: &Path, replaced: bool) -> InstallOutcome {
    InstallOutcome {
        path: path.to_path_buf(),
        replaced,
        dry_run: true,
    }
}

/// Write the rendered stub to `path` (creating `target_dir` first); `dry_run` reports without writing.
fn write_stub(
    path: &Path,
    target_dir: &Path,
    params: &StubParams,
    dry_run: bool,
) -> Result<InstallOutcome, StubError> {
    let replaced = std::fs::symlink_metadata(path).is_ok();
    if dry_run {
        return Ok(dry_run_outcome(path, replaced));
    }
    std::fs::create_dir_all(target_dir)?;
    crate::core::fs::atomic_write(path, render_stub(params).as_bytes())?;
    Ok(InstallOutcome {
        path: path.to_path_buf(),
        replaced,
        dry_run: false,
    })
}

/// Reject a skill name that does not start with `<tool>-`, before any
/// filesystem access (collision policy).
fn check_prefix(params: &StubParams) -> Result<(), StubError> {
    let prefix = format!("{}-", params.tool);
    if params.skill.starts_with(&prefix) {
        Ok(())
    } else {
        Err(StubError::NotPrefixed {
            skill: params.skill.clone(),
            prefix,
        })
    }
}

/// Why `path` is foreign to `params`, or `None` when the caller owns it
/// (or nothing is there).
fn foreign_reason(path: &Path, params: &StubParams) -> Result<Option<ForeignReason>, StubError> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(None);
    };
    let markdown = String::from_utf8_lossy(&bytes);
    Ok(match parse_stamp(&markdown) {
        None => Some(ForeignReason::NoStamp),
        Some(stamp) if !stamp.owned_by(&params.installer, &params.tool) => {
            Some(ForeignReason::OtherInstaller)
        }
        Some(_) => None,
    })
}
