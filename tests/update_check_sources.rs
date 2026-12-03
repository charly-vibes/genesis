//! Integration tests for the `VersionSource` publishers
//! (openspec change add-version-source-abstraction).
//!
//! All HTTP goes against a local throwaway TCP server (hermetic); npm is
//! resolved through a fake CLI script so no registry or npm install is
//! needed.

#![cfg(feature = "update-check")]

mod common;

use common::TestUnwrap;

#[path = "update_check/util.rs"]
mod update_check_util;

#[allow(unused_imports)]
use update_check_util::*;

use genesis::update_check::{VersionSource, latest_version_with};

fn resolve(source: VersionSource, id: &str, api_base: Option<&str>) -> Option<String> {
    latest_version_with(source, id, Some(&temp_cache_dir()), api_base, None)
}

#[test]
fn crates_io_source_resolves_published_version() {
    let server = TestServer::spawn("HTTP/1.1 200 OK", crates_io_payload(&[("2.3.4", false)]));

    let version = resolve(VersionSource::CratesIo, "srctool", Some(&server.url));

    assert_eq!(version.require("published version"), "2.3.4");
}

#[test]
fn crates_io_source_yields_nothing_for_unknown_crate() {
    let server = TestServer::spawn("HTTP/1.1 200 OK", r#"{"versions":[]}"#);

    let version = resolve(VersionSource::CratesIo, "ghost-crate", Some(&server.url));

    assert!(version.is_none(), "no versions published -> no version");
}

#[test]
fn github_release_source_strips_v_prefix() {
    let server = TestServer::spawn("HTTP/1.1 200 OK", r#"{"tag_name":"v1.2.3"}"#);

    let version = resolve(
        VersionSource::GitHubRelease,
        "owner/repo",
        Some(&server.url),
    );

    assert_eq!(version.require("release version"), "1.2.3");
    assert!(
        server.last_request_contains("/owner/repo/releases/latest"),
        "must hit the latest-release endpoint, got: {}",
        server.last_request()
    );
}

#[test]
#[cfg(unix)]
fn npm_source_resolves_version() {
    let bin = temp_cache_dir().join("npm");
    std::fs::write(&bin, "#!/bin/sh\necho 0.9.1\n").require("write fake npm");
    make_executable(&bin);

    let version = latest_version_with(
        VersionSource::Npm,
        "some-pkg",
        None,
        None,
        Some(&bin.to_string_lossy()),
    );

    assert_eq!(version.require("npm version"), "0.9.1");
}

#[test]
fn unreachable_publisher_yields_no_version() {
    // Port 9 (discard) is refused locally; no listener, no panic, no version.
    let dead = "http://127.0.0.1:9";

    assert!(resolve(VersionSource::CratesIo, "srctool", Some(dead)).is_none());
    assert!(resolve(VersionSource::GitHubRelease, "owner/repo", Some(dead)).is_none());
}

fn make_executable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path)
        .require("stat fake npm")
        .permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).require("chmod fake npm");
}
