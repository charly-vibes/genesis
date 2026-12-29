//! Version sources: one "latest published version" question, three answerers.
//!
//! Purpose: resolve a published version from the publisher a
//! [`VersionSource`] names (openspec change `add-version-source-abstraction`).
//! Responsibilities: crates.io via the shared cached fetch pipeline, GitHub
//! via the releases API (`tag_name`, leading `v` trimmed), npm via the npm
//! CLI (`npm view <pkg> version`, `cmd /C` on Windows). Rationale: an enum of
//! publishers, not a trait registry — the fleet needs three, and an enum
//! keeps the fail-silent guarantee provable: every error maps to `None`,
//! never a panic.

use std::path::Path;
use std::process::Command;

use super::CRATES_IO_API;
use super::fetch::fetch_latest;
use super::http::http_get_body;
use super::{cache_path, debug_emit, is_valid_crate_name};

/// Base URL of the GitHub releases API (`{base}/{repo}/releases/latest`).
pub const GITHUB_API: &str = "https://api.github.com/repos";

/// npm CLI binary invoked for npm packages — the transport ddL already
/// trusts (design decision, add-version-source-abstraction).
const DEFAULT_NPM_BIN: &str = "npm";

/// A publisher that can answer "latest published version of X".
///
/// Each variant is identified by the coordinate it needs: a crate name for
/// [`VersionSource::CratesIo`], an `owner/repo` path for
/// [`VersionSource::GitHubRelease`], a package name for [`VersionSource::Npm`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionSource {
    /// The crates.io registry.
    CratesIo,
    /// A GitHub repository's latest release.
    GitHubRelease,
    /// The npm registry (resolved through the npm CLI).
    Npm,
}

/// Resolve the latest published version for `id` from `source`.
///
/// Fail-silent: any error — unreachable publisher, HTTP error, malformed
/// response, missing npm CLI — yields `None`, never a panic. Feature-gated
/// behind `update-check` like the rest of the module: dependents that do not
/// opt in compile none of this and perform no lookup.
pub(super) fn latest_version_with(
    source: VersionSource,
    id: &str,
    cache_dir: Option<&Path>,
    api_base: Option<&str>,
    npm_bin: Option<&str>,
) -> Option<String> {
    match source {
        VersionSource::CratesIo => {
            latest_from_crates_io(id, cache_dir, api_base.unwrap_or(CRATES_IO_API))
        }
        VersionSource::GitHubRelease => {
            latest_from_github(id, cache_dir, api_base.unwrap_or(GITHUB_API))
        }
        VersionSource::Npm => latest_from_npm(id, npm_bin.unwrap_or(DEFAULT_NPM_BIN)),
    }
}

/// crates.io: reuse the cached fetch pipeline, so the source's TTL, backoff,
/// and latest-stable selection are identical to [`super::check`]'s.
fn latest_from_crates_io(
    crate_name: &str,
    cache_dir: Option<&Path>,
    api_base: &str,
) -> Option<String> {
    if !is_valid_crate_name(crate_name) {
        debug_emit("rejecting invalid crate name");
        return None;
    }
    let cache_file = match cache_dir {
        Some(dir) => dir.join(format!("{crate_name}.json")),
        None => cache_path(crate_name)?,
    };
    fetch_latest(api_base, crate_name, &cache_file, None).and_then(|outcome| outcome.latest)
}

/// GitHub releases: GET `{base}/{repo}/releases/latest`, take `tag_name`,
/// and trim a leading `v` (ddL byte-compat, `tag.trim_start_matches('v')`).
fn latest_from_github(repo: &str, cache_dir: Option<&Path>, api_base: &str) -> Option<String> {
    if !is_valid_repo(repo) {
        debug_emit("rejecting invalid repository coordinate");
        return None;
    }
    let url = format!("{api_base}/{repo}/releases/latest");
    let body = http_get_body(
        &url,
        cache_dir.map(|d| d.join("github-backoff.json")).as_deref(),
        None,
    )?;
    let parsed = serde_json::from_str::<serde_json::Value>(&body).ok()?;
    let tag = parsed.get("tag_name")?.as_str()?;
    let version = tag.trim().trim_start_matches('v').to_string();
    (!version.is_empty()).then_some(version)
}

/// npm registry through the npm CLI (`npm view <pkg> version`), as ddL does;
/// on Windows the CLI is routed via `cmd /C` (BatBadBut mitigation).
fn latest_from_npm(package: &str, npm_bin: &str) -> Option<String> {
    if !is_valid_package(package) {
        debug_emit("rejecting invalid npm package name");
        return None;
    }
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(npm_bin);
        c
    } else {
        Command::new(npm_bin)
    };
    let output = cmd.args(["view", package, "version"]).output().ok()?;
    if !output.status.success() {
        debug_emit(&format!("npm view failed for {package}"));
        return None;
    }
    let version = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (!version.is_empty()).then_some(version)
}

/// A GitHub repository coordinate: `owner/repo`, both halves non-empty and
/// URL-safe, so interpolation into the API path cannot inject separators.
fn is_valid_repo(repo: &str) -> bool {
    let (owner, name) = match repo.split_once('/') {
        Some(parts) => parts,
        None => return false,
    };
    !owner.is_empty()
        && !name.is_empty()
        && owner.chars().all(is_repo_char)
        && name.chars().all(is_repo_char)
}

fn is_repo_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')
}

/// An npm package name: non-empty, optional `@scope/` prefix, then URL-safe
/// name characters.
fn is_valid_package(package: &str) -> bool {
    if package.is_empty() {
        return false;
    }
    let name = match package.strip_prefix('@') {
        Some(rest) => rest.split_once('/').map(|(_, n)| n).unwrap_or(""),
        None => package,
    };
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
