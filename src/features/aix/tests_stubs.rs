// pretender: role=test
//! Tests for the `aix::stubs` module: stub format, ownership, install,
//! and remove. Discovery, collision policy, and status verdicts live in
//! `tests_stubs_discovery`.

use super::stubs::{
    ForeignReason, InstallIdentity, InstallOutcome, RemoveOutcome, StubParams, install,
    parse_stamp, remove, render_stub,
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

// ── Format (task 1.1) ──────────────────────────────────────────────

#[test]
fn test_render_stub_has_stamp_frontmatter() {
    let stub = render_stub(&params("wai-guide", &sha("a")));
    assert!(stub.starts_with("---\ntool: wai\nskill: wai-guide\nversion: 0.1.0\n"));
    assert!(stub.contains(&format!("content_sha256: {}", sha("a"))));
    assert!(stub.contains("installed_by: ddl\n"));
}

#[test]
fn test_render_stub_h1_matches_skill() {
    let stub = render_stub(&params("wai-guide", &sha("a")));
    assert!(stub.contains("\n# wai-guide\n"));
}

#[test]
fn test_render_stub_pointer_names_guide_command() {
    let stub = render_stub(&params("wai-guide", &sha("a")));
    assert!(stub.contains("`wai agents-doc`"));
}

#[test]
fn test_render_stub_is_deterministic() {
    let a = render_stub(&params("wai-guide", &sha("a")));
    let b = render_stub(&params("wai-guide", &sha("a")));
    assert_eq!(a, b);
    assert!(!a.contains("generated") && !a.contains("20"));
}

#[test]
fn test_parse_stamp_roundtrip() {
    let stub = render_stub(&params("wai-guide", &sha("a")));
    let stamp = parse_stamp(&stub).require("stamp");
    assert_eq!(stamp.tool, "wai");
    assert_eq!(stamp.skill, "wai-guide");
    assert_eq!(stamp.version, "0.1.0");
    assert_eq!(stamp.content_sha256, sha("a"));
    assert_eq!(stamp.installed_by, "ddl");
}

#[test]
fn test_parse_stamp_rejects_plain_markdown() {
    assert!(parse_stamp("# just prose\nno frontmatter\n").is_none());
    assert!(parse_stamp("---\ntool: wai\n---\npartial keys\n").is_none());
}

// ── Install (task 1.2) ─────────────────────────────────────────────

#[test]
fn test_install_writes_stub_at_skill_md() {
    let dir = tmp();
    let out = install(&params("wai-guide", &sha("a")), dir.path(), false, false).require("install");
    assert_eq!(
        out,
        InstallOutcome {
            path: dir.path().join("wai-guide.md"),
            replaced: false,
            dry_run: false,
        }
    );
    let on_disk = std::fs::read_to_string(dir.path().join("wai-guide.md")).require("read");
    assert_eq!(on_disk, render_stub(&params("wai-guide", &sha("a"))));
}

#[test]
fn test_install_is_dry_run_noop() {
    let dir = tmp();
    let out = install(&params("wai-guide", &sha("a")), dir.path(), true, false).require("install");
    assert!(out.dry_run);
    assert!(!dir.path().join("wai-guide.md").exists());
    assert!(!dir.path().join(".agents").exists());
}

#[test]
fn test_install_refuses_foreign_same_name() {
    let dir = tmp();
    install(&foreign_params("wai-guide"), dir.path(), false, false).require("seed foreign");
    let err = install(&params("wai-guide", &sha("a")), dir.path(), false, false)
        .expect_err("must refuse foreign");
    let (path, reason) = match err {
        super::stubs::StubError::Foreign { path, reason, .. } => (path, reason),
        other => panic!("expected Foreign, got {other:?}"),
    };
    assert_eq!(path, dir.path().join("wai-guide.md"));
    assert_eq!(reason, ForeignReason::OtherInstaller);
    // Foreign file untouched.
    let still = std::fs::read_to_string(dir.path().join("wai-guide.md")).require("read");
    assert!(parse_stamp(&still).require("stamp").installed_by == "someone-else");
}

#[test]
fn test_install_refuses_unstamped_same_name() {
    let dir = tmp();
    std::fs::write(dir.path().join("wai-guide.md"), "# hand-written\n").require("seed");
    let err = install(&params("wai-guide", &sha("a")), dir.path(), false, false)
        .expect_err("must refuse unstamped");
    assert!(matches!(
        err,
        super::stubs::StubError::Foreign {
            reason: ForeignReason::NoStamp,
            ..
        }
    ));
}

#[test]
fn test_install_force_replaces_foreign_and_restamps() {
    let dir = tmp();
    install(&foreign_params("wai-guide"), dir.path(), false, false).require("seed foreign");
    let out =
        install(&params("wai-guide", &sha("a")), dir.path(), false, true).require("forced install");
    assert!(out.replaced);
    let on_disk = std::fs::read_to_string(dir.path().join("wai-guide.md")).require("read");
    assert_eq!(on_disk, render_stub(&params("wai-guide", &sha("a"))));
}

#[test]
fn test_install_owned_replacement_is_allowed_without_force() {
    let dir = tmp();
    install(&params("wai-guide", &sha("old")), dir.path(), false, false).require("seed owned");
    let out =
        install(&params("wai-guide", &sha("new")), dir.path(), false, false).require("reinstall");
    assert!(out.replaced);
    let stamp =
        parse_stamp(&std::fs::read_to_string(dir.path().join("wai-guide.md")).require("read"))
            .require("stamp");
    assert_eq!(stamp.content_sha256, sha("new"));
}

#[test]
fn test_install_creates_target_dir_atomically_whole() {
    let dir = tmp();
    let target = dir.path().join(".agents").join("skills");
    install(&params("wai-guide", &sha("a")), &target, false, false).require("install");
    let on_disk = std::fs::read_to_string(target.join("wai-guide.md")).require("read");
    assert!(on_disk.ends_with("points at.\n"));
}

// ── Remove (task 1.3) ──────────────────────────────────────────────

#[test]
fn test_remove_deletes_owned_file() {
    let dir = tmp();
    install(&params("wai-guide", &sha("a")), dir.path(), false, false).require("install");
    let path = dir.path().join("wai-guide.md");
    assert!(matches!(
        remove(&path, &InstallIdentity::new("ddl", "9.9.9"), "wai", false),
        RemoveOutcome::Removed { dry_run: false, .. }
    ));
    assert!(!path.exists());
}

#[test]
fn test_remove_dry_run_keeps_file() {
    let dir = tmp();
    install(&params("wai-guide", &sha("a")), dir.path(), false, false).require("install");
    let path = dir.path().join("wai-guide.md");
    assert!(matches!(
        remove(&path, &InstallIdentity::new("ddl", "0.5.2"), "wai", true),
        RemoveOutcome::Removed { dry_run: true, .. }
    ));
    assert!(path.exists());
}

#[test]
fn test_remove_reports_missing() {
    let dir = tmp();
    assert!(matches!(
        remove(
            &dir.path().join("wai-guide.md"),
            &InstallIdentity::new("ddl", "0.5.2"),
            "wai",
            false
        ),
        RemoveOutcome::Missing { .. }
    ));
}

#[test]
fn test_remove_retains_foreign_files() {
    let dir = tmp();
    let path = dir.path().join("wai-guide.md");

    std::fs::write(&path, "# hand-written\n").require("seed unstamped");
    assert_eq!(
        remove(&path, &InstallIdentity::new("ddl", "0.5.2"), "wai", false),
        RemoveOutcome::Foreign {
            path: path.clone(),
            reason: ForeignReason::NoStamp,
        }
    );
    assert!(path.exists());

    install(&foreign_params("wai-guide"), dir.path(), false, true).require("seed foreign");
    assert_eq!(
        remove(&path, &InstallIdentity::new("ddl", "0.5.2"), "wai", false),
        RemoveOutcome::Foreign {
            path: path.clone(),
            reason: ForeignReason::OtherInstaller,
        }
    );
    assert!(path.exists());
}
