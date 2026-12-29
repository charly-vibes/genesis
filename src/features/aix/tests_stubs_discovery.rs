// pretender: role=test
//! Tests for the `aix::stubs` module: discovery, collision policy, and
//! status verdicts. Format, ownership, install, and remove live in
//! `tests_stubs`.

use std::collections::HashMap;

use super::stubs::{
    AGENT_DIRS, InstallIdentity, Scope, StatusVerdict, StubParams, discover, install, status,
};
use crate::core::testutil::TestUnwrap;
use tempfile::TempDir;

fn tmp() -> TempDir {
    tempfile::tempdir().require("tempdir")
}

fn sha(seed: &str) -> String {
    // 64 hex chars, distinct per seed, without pulling a hashing dep.
    let hex = b"0123456789abcdef";
    (0..64)
        .map(|i| {
            let byte = seed.as_bytes()[i % seed.len()];
            hex[((byte + i as u8) % 16) as usize] as char
        })
        .collect()
}

fn params(skill: &str, content_sha: &str) -> StubParams {
    StubParams {
        tool: "wai".into(),
        skill: skill.into(),
        guide_command: "wai agents-doc".into(),
        version: "0.1.0".into(),
        content_sha256: content_sha.into(),
        installer: InstallIdentity::new("ddl", "0.5.2"),
    }
}

fn foreign_params(skill: &str) -> StubParams {
    let mut p = params(skill, &sha("other"));
    p.installer = InstallIdentity::new("someone-else", "9.9.9");
    p
}

// ── Discovery (task 2.1) ───────────────────────────────────────────

#[test]
fn test_discovery_returns_existing_subset_only() {
    let home = tmp();
    std::fs::create_dir_all(home.path().join(".codex")).require("codex");
    std::fs::create_dir_all(home.path().join(".cursor")).require("cursor");
    assert_eq!(
        discover(None, home.path(), Scope::Machine),
        vec![
            home.path().join(".codex").join("skills"),
            home.path().join(".cursor").join("skills"),
        ]
    );
}

#[test]
fn test_discovery_falls_back_to_shared_dir() {
    let home = tmp();
    assert_eq!(
        discover(None, home.path(), Scope::Machine),
        vec![home.path().join(".agents").join("skills")]
    );
}

#[test]
fn test_discovery_project_scope_creates_nothing() {
    let root = tmp();
    let dirs = discover(None, root.path(), Scope::Project);
    assert_eq!(dirs, vec![root.path().join(".agents").join("skills")]);
    assert!(!root.path().join(".agents").exists());
}

#[test]
fn test_discovery_project_scope_uses_project_root_when_given() {
    let home = tmp();
    let project = tmp();
    let dirs = discover(Some(project.path()), home.path(), Scope::Project);
    assert_eq!(dirs, vec![project.path().join(".agents").join("skills")]);
}

#[test]
fn test_probe_list_is_explicit() {
    assert_eq!(
        AGENT_DIRS,
        &[
            ".claude",
            ".codex",
            ".copilot",
            ".cursor",
            ".gemini",
            ".opencode",
            ".pi"
        ]
    );
}

// ── Collision policy (task 2.2) ────────────────────────────────────

#[test]
fn test_unprefixed_skill_name_rejected_before_fs_access() {
    // The target dir does not exist; if the check ran after touching the
    // filesystem this would create it or fail with an fs error instead.
    let dir = tmp();
    let target = dir.path().join("never").join("created");
    let err = install(&params("guide", &sha("a")), &target, false, false)
        .expect_err("unprefixed name must be rejected");
    assert!(matches!(err, super::stubs::StubError::NotPrefixed { .. }));
    assert!(!target.exists());
}

#[test]
fn test_prefixed_skill_name_accepted() {
    let dir = tmp();
    assert!(install(&params("wai-guide", &sha("a")), dir.path(), false, false).is_ok());
}

// ── Status (task 2.3) ──────────────────────────────────────────────

fn status_of(path: &std::path::Path, expected: &str) -> StatusVerdict {
    let checks = vec![super::stubs::StatusCheck {
        path: path.to_path_buf(),
        expected_sha256: expected.into(),
    }];
    status(&checks, &InstallIdentity::new("ddl", "0.5.2"), "wai")
        .remove(0)
        .verdict
}

#[test]
fn test_status_reports_current_on_matching_sha() {
    let dir = tmp();
    let path = install(&params("wai-guide", &sha("a")), dir.path(), false, false)
        .require("install")
        .path;
    assert_eq!(status_of(&path, &sha("a")), StatusVerdict::Current);
}

#[test]
fn test_status_reports_stale_on_sha_drift() {
    let dir = tmp();
    let path = install(&params("wai-guide", &sha("old")), dir.path(), false, false)
        .require("install")
        .path;
    assert_eq!(status_of(&path, &sha("new")), StatusVerdict::Stale);
}

#[test]
fn test_status_reports_missing_when_absent() {
    let dir = tmp();
    assert_eq!(
        status_of(&dir.path().join("wai-guide.md"), &sha("a")),
        StatusVerdict::Missing
    );
}

#[test]
fn test_status_reports_foreign() {
    let dir = tmp();
    let path = dir.path().join("wai-guide.md");

    std::fs::write(&path, "# hand-written\n").require("seed unstamped");
    assert_eq!(status_of(&path, &sha("a")), StatusVerdict::Foreign);

    install(&foreign_params("wai-guide"), dir.path(), false, true).require("seed foreign");
    assert_eq!(status_of(&path, &sha("a")), StatusVerdict::Foreign);
}

/// Seed the mixed fixture's on-disk shapes: a current stub, a stale stub,
/// an unstamped foreign file; the missing shape stays absent on disk.
fn seed_mixed(dir: &std::path::Path) {
    install(&params("wai-guide", &sha("a")), dir, false, false).require("install");
    install(&params("wai-second", &sha("old")), dir, false, false).require("install");
    std::fs::write(dir.join("wai-fourth.md"), "# hand\n").require("seed");
}

/// The mixed fixture's skill→path map, one entry per scenario shape.
fn mixed_paths(dir: &std::path::Path) -> HashMap<String, std::path::PathBuf> {
    HashMap::from([
        ("wai-guide".to_string(), dir.join("wai-guide.md")),
        ("wai-second".to_string(), dir.join("wai-second.md")),
        ("wai-third".to_string(), dir.join("wai-third.md")),
        ("wai-fourth".to_string(), dir.join("wai-fourth.md")),
    ])
}

/// The mixed fixture's skill→expected-sha map.
fn mixed_expected() -> HashMap<String, String> {
    HashMap::from([
        ("wai-guide".to_string(), sha("a")),
        ("wai-second".to_string(), sha("new")),
        ("wai-third".to_string(), sha("a")),
        ("wai-fourth".to_string(), sha("a")),
    ])
}

fn mixed_status_outcomes(dir: &std::path::Path) -> Vec<super::stubs::StatusOutcome> {
    seed_mixed(dir);
    status(
        &super::stubs::status_checks(&mixed_paths(dir), &mixed_expected()),
        &InstallIdentity::new("ddl", "0.5.2"),
        "wai",
    )
}

#[test]
fn test_status_structured_results_shape() {
    let dir = tmp();
    let outcomes = mixed_status_outcomes(dir.path());
    assert_eq!(outcomes.len(), 4);
    // Every check that went in comes back out, keyed by path.
    let names: Vec<String> = outcomes
        .iter()
        .filter_map(|o| o.path.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    for name in ["wai-guide", "wai-second", "wai-third", "wai-fourth"] {
        assert!(names.contains(&name.to_string()));
    }
    for outcome in &outcomes {
        assert!(outcome.path.starts_with(dir.path()));
    }
}

#[test]
fn test_status_structured_results_verdict_mix() {
    let dir = tmp();
    let outcomes = mixed_status_outcomes(dir.path());
    let verdict_of = |name: &str| {
        outcomes
            .iter()
            .find(|o| o.path.file_stem() == Some(std::ffi::OsStr::new(name)))
            .require("outcome")
            .verdict
    };
    assert_eq!(verdict_of("wai-guide"), StatusVerdict::Current);
    assert_eq!(verdict_of("wai-second"), StatusVerdict::Stale);
    assert_eq!(verdict_of("wai-third"), StatusVerdict::Missing);
    assert_eq!(verdict_of("wai-fourth"), StatusVerdict::Foreign);
}
