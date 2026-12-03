//! P2a: managed blocks — clean-file inject is unique, ordered, idempotent.

use std::path::Path;

use super::TestUnwrap;

use genesis::managed_block::{BlockDef, BlockInjector, BlockRegistry};
use hegel::TestCase;
use hegel::generators as gs;

const START_MARKER: &str = "<!-- WAI:START -->";
const END_MARKER: &str = "<!-- WAI:END -->";
const GENERATED: &str = "generated content\n";
const FILE_NAME: &str = "AGENTS.md";

/// Marker-free line pool: prose, heading, blank.
///
/// Marker-bearing lines are excluded — those inputs are the RED modes
/// reported separately.
const CLEAN_POOL: [&str; 3] = ["plain prose line\n", "# a heading\n", "\n"];

fn injector() -> BlockInjector {
    let mut reg = BlockRegistry::new();
    reg.register(BlockDef::new("WAI"));
    BlockInjector::new(reg)
}

/// Inject `GENERATED` under `WAI` and read the file back.
fn inject_and_read(path: &Path) -> String {
    injector()
        .inject(path, "WAI", GENERATED)
        .require("inject into clean file");
    std::fs::read_to_string(path).require("read after inject")
}

/// Exactly one START/END pair, in order.
fn assert_unique_and_ordered(content: &str) {
    assert_eq!(
        content.matches(START_MARKER).count(),
        1,
        "inject produced {}/START markers",
        content.matches(START_MARKER).count()
    );
    assert_eq!(
        content.matches(END_MARKER).count(),
        1,
        "inject produced {} END markers",
        content.matches(END_MARKER).count()
    );
    let start = content.find(START_MARKER).require("START marker present");
    let end = content.find(END_MARKER).require("END marker present");
    assert!(start < end, "START marker after END marker");
}

/// Every non-blank pre-existing line survives the injection.
fn assert_preexisting_lines_preserved(body: &str, content: &str) {
    for line in body.lines() {
        if line.trim().is_empty() {
            continue;
        }
        assert!(
            content.contains(line),
            "pre-existing line {line:?} destroyed by inject"
        );
    }
}

/// Property `managed-block-markers-stay-unique-and-idempotent` (GREEN, P2a):
/// injecting into a marker-free file yields exactly one START/END pair in
/// order, preserves every pre-existing line, and re-injecting identical
/// content is byte-identical.
#[hegel::test(test_cases = 100)]
fn inject_into_clean_file_is_unique_ordered_and_idempotent(tc: TestCase) {
    let picks: Vec<usize> = tc.draw(gs::vecs(gs::integers::<usize>().max_value(2)).max_size(8));
    let body: String = picks.iter().map(|i| CLEAN_POOL[*i]).collect();

    let dir = tempfile::tempdir().require("tempdir");
    let path = dir.path().join(FILE_NAME);
    std::fs::write(&path, &body).require("seed clean file");

    let once = inject_and_read(&path);
    assert_unique_and_ordered(&once);
    assert_preexisting_lines_preserved(&body, &once);

    // Fixpoint: second inject of identical content changes nothing.
    let twice = inject_and_read(&path);
    assert_eq!(once, twice, "re-inject not byte-identical");
}
