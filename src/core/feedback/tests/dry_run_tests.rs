//! Dry-run remote-host resolution tests for `handle_feedback`
//! (genesis-ase): GHE and alternate remotes must map to the right host.

use super::*;
use crate::core::fixture::command::hermetic_git;
use crate::core::testutil::TestUnwrap;

/// Point `origin` at `url`, replacing any previous remote.
fn set_origin(dir: &std::path::Path, url: &str) {
    let _ = hermetic_git(&mut std::process::Command::new("git"))
        .args(["remote", "remove", "origin"])
        .current_dir(dir)
        .status();
    let ok = hermetic_git(&mut std::process::Command::new("git"))
        .args(["remote", "add", "origin", url])
        .current_dir(dir)
        .status()
        .require("git remote add")
        .success();
    assert!(ok, "git remote add failed for {url}");
}

/// The common dry-run invocation for one tool in `dir`.
fn dry_run_with(dir: &std::path::Path, tool: &str) -> gh::GhResult {
    let args = FeedbackArgs::new("bug", true, true);
    handle_feedback(&args, tool, "0.1.0", "owner/repo", dir).require("dry run should succeed")
}

/// The host a remote URL is expected to resolve to.
fn expected_host(url: &str) -> &str {
    match url {
        "git@ghe.corp:owner/repo.git" => "ghe.corp",
        "https://ghe.corp.example/owner/repo.git" => "ghe.corp.example",
        _ => "cv",
    }
}

/// `result` must be a `FallbackUrl` starting with `prefix`.
fn assert_fallback_starts_with(result: gh::GhResult, prefix: &str, context: &str) {
    match result {
        gh::GhResult::FallbackUrl(u) => {
            assert!(u.starts_with(prefix), "{context} gave: {u}")
        }
        other => panic!("{context}: expected FallbackUrl, got: {other:?}"),
    }
}

#[test]
fn test_handle_feedback_dry_run_uses_remote_host() {
    let dir = tmp();
    let tool = unique_tool_name("ghe-dry-run");
    write_scratch(&tool, 1);

    let ok = hermetic_git(&mut std::process::Command::new("git"))
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .require("git init")
        .success();
    assert!(ok, "git init failed");
    for url in [
        "git@ghe.corp:owner/repo.git",
        "https://ghe.corp.example/owner/repo.git",
        "git@cv:charly-vibes/genesis.git",
    ] {
        set_origin(dir.path(), url);
        let result = dry_run_with(dir.path(), &tool);
        let prefix = format!("https://{}/owner/repo/issues/new", expected_host(url));
        assert_fallback_starts_with(result, &prefix, &format!("remote {url}"));
    }
}

#[test]
fn test_handle_feedback_dry_run_without_remote_falls_back_to_github() {
    let dir = tmp();
    let tool = unique_tool_name("no-remote-dry-run");
    write_scratch(&tool, 1);

    let gh::GhResult::FallbackUrl(url) = dry_run_with(dir.path(), &tool) else {
        panic!("no remote: expected FallbackUrl");
    };
    assert!(
        url.starts_with("https://github.com/owner/repo/issues/new"),
        "no remote gave: {url}"
    );
}
