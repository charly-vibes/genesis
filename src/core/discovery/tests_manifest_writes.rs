//! Manifest write-path tests: register/unregister refuse to clobber an
//! unreadable manifest, and behave sensibly when no manifest exists.

// pretender: role=test
use super::tests::{seed_manifest, tmp};
use super::*;

use crate::core::testutil::TestUnwrap;
use tempfile::TempDir;

/// Manifest that parses as TOML but carries a malformed contract entry
/// (a `produces` artifact with both `path` and `symbol`).
const OTHER_TOOL_BAD_CONTRACT: &str = r#"[tools.other]
description = "Other tool"
detector = { type = "directory", path = ".other" }

[tools.other.contract]
produces = [{ path = "A.md", symbol = "a" }]
"#;

/// TOML that does not parse at all.
const INVALID_TOML: &str = "not [ valid toml";

/// Run `register` against `dir`'s manifest, asserting it fails and
/// leaves the file byte-identical. Returns the error text.
fn assert_register_refuses(dir: &TempDir, original: &str) -> String {
    let before = std::fs::read(dir.path().join(MANIFEST_FILENAME)).require("read manifest");
    let result = register(dir.path(), "new-tool", "New tool", "directory", ".new-tool");
    assert!(
        result.is_err(),
        "register must fail on an unparseable manifest"
    );
    let after = std::fs::read(dir.path().join(MANIFEST_FILENAME)).require("read manifest back");
    assert_eq!(
        before, after,
        "register must leave the manifest byte-identical"
    );
    assert_eq!(after, original.as_bytes(), "manifest bytes unchanged");
    result.unwrap_err()
}

#[test]
fn test_register_refuses_on_malformed_contract_entry() {
    let dir = tmp();
    seed_manifest(&dir, OTHER_TOOL_BAD_CONTRACT);
    let err = assert_register_refuses(&dir, OTHER_TOOL_BAD_CONTRACT);
    assert!(
        err.contains("tools.other"),
        "error must name the tool: {err}"
    );
}

#[test]
fn test_register_refuses_on_invalid_toml() {
    let dir = tmp();
    seed_manifest(&dir, INVALID_TOML);
    let err = assert_register_refuses(&dir, INVALID_TOML);
    assert!(
        err.contains("invalid manifest"),
        "error must be a parse error: {err}"
    );
}

#[test]
fn test_unregister_refuses_on_unparseable_manifest() {
    let dir = tmp();
    seed_manifest(&dir, INVALID_TOML);
    let before = std::fs::read(dir.path().join(MANIFEST_FILENAME)).require("read manifest");
    let result = unregister(dir.path(), "other");
    assert!(
        result.is_err(),
        "unregister must fail on an unparseable manifest"
    );
    let after = std::fs::read(dir.path().join(MANIFEST_FILENAME)).require("read manifest back");
    assert_eq!(
        before, after,
        "unregister must leave the manifest byte-identical"
    );
    let err = result.unwrap_err();
    assert!(
        err.contains("invalid manifest"),
        "error must be a parse error: {err}"
    );
}

#[test]
fn test_register_without_manifest_still_creates_it() {
    let dir = tmp();
    register(
        dir.path(),
        "fresh-tool",
        "Fresh tool",
        "directory",
        ".fresh",
    )
    .require("value");
    let manifest = read_manifest(dir.path()).require("value");
    assert_eq!(manifest.tools.len(), 1);
    assert!(manifest.tools.contains_key("fresh-tool"));
}

#[test]
fn test_unregister_without_manifest_is_noop() {
    let dir = tmp();
    unregister(dir.path(), "ghost").require("value");
    assert!(!has_manifest(dir.path()));
}
