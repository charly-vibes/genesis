//! Idempotence tests for `BlockInjector` (add-regeneration-idempotence-harness §3).
//!
//! The guarantee documented on [`BlockInjector::inject`]: injecting the same
//! block content twice leaves the file byte-identical after the first
//! injection, and changed content replaces rather than appends. Enforced
//! here where the promise lives, via the crate's shared `TreeSnapshot`.

// pretender: role=test

use super::*;
use crate::core::fixture::TreeSnapshot;
use crate::core::testutil::TestUnwrap;

use std::path::Path;

fn inject(path: &Path, content: &str) {
    let mut registry = BlockRegistry::new();
    registry.register(BlockDef::new("WAI"));
    let injector = BlockInjector::new(registry);
    injector
        .inject(path, "WAI", content)
        .require("inject block");
}

/// Injecting identical content twice is byte-identical to injecting once.
#[test]
fn second_identical_injection_is_byte_identical() {
    let dir = tmp();
    let path = dir.path().join("notes.md");
    std::fs::write(&path, "# Notes\n\nkeep me\n").require("seed file");
    let before = TreeSnapshot::capture(dir.path()).require("snapshot");

    inject(&path, "tool list v1");
    let after_first = std::fs::read(&path).require("read after first inject");
    let snapshot_first = TreeSnapshot::capture(dir.path()).require("snapshot");

    inject(&path, "tool list v1");

    assert_eq!(
        std::fs::read(&path).require("read after second inject"),
        after_first,
        "second identical injection must leave the file byte-identical"
    );
    assert_eq!(
        TreeSnapshot::capture(dir.path()).require("snapshot"),
        snapshot_first,
        "second identical injection must not change the tree snapshot"
    );
    let content = std::fs::read_to_string(&path).require("read content");
    assert_eq!(
        content.matches("tool list v1").count(),
        1,
        "block must appear exactly once"
    );
    assert!(
        before.diff(&snapshot_first).is_some(),
        "the first injection did change the file (sanity)"
    );
}

/// Injecting changed content twice yields the second content once, not a
/// concatenation of both.
#[test]
fn second_changed_injection_replaces_not_appends() {
    let dir = tmp();
    let path = dir.path().join("notes.md");
    std::fs::write(&path, "# Notes\n\nkeep me\n").require("seed file");

    inject(&path, "tool list v1");
    inject(&path, "tool list v2");

    let content = std::fs::read_to_string(&path).require("read content");
    assert_eq!(
        content.matches("tool list v").count(),
        1,
        "changed content must replace the block, not append a second one"
    );
    assert!(
        content.contains("tool list v2"),
        "second content must be present: {content}"
    );
    assert!(
        !content.contains("tool list v1"),
        "first content must be gone: {content}"
    );
    assert!(
        content.contains("keep me"),
        "text outside the block must survive: {content}"
    );
}
