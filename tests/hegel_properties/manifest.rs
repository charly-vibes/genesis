//! P4a: manifest registry converges.

use genesis::discovery;
use hegel::TestCase;
use hegel::generators as gs;
use std::path::Path;

const TOOLS: [(&str, &str, &str, &str); 3] = [
    ("wai", "Workflow manager", "directory", ".wai"),
    ("dont", "Decision-logged conventions", "directory", ".dont"),
    ("testaruda", "Test recorder", "file", "testaruda.toml"),
];

fn register_all(root: &Path, order: &[&str]) {
    for name in order {
        let spec = TOOLS
            .iter()
            .find(|(n, ..)| n == name)
            .require("tool name from the fixed pool");
        discovery::register(root, spec.0, spec.1, spec.2, spec.3).require("register tool");
    }
}

fn unregister_all(root: &Path, order: &[&str]) {
    for name in order {
        discovery::unregister(root, name).require("unregister tool");
    }
}

/// Property `manifest-registry-converges-byte-deterministic` (GREEN, P4a
/// convergence): registering a fixed tool set in any order, then
/// unregistering all of them in any order, leaves no manifest and no
/// `.genesis/` directory; unregistering a tool that was never registered is
/// a no-op, not an error.
#[hegel::test(test_cases = 50)]
fn manifest_register_unregister_converges_from_any_order(tc: TestCase) {
    let names: Vec<&str> = TOOLS.iter().map(|(n, ..)| *n).collect();
    let register_order: Vec<&str> = tc.draw(gs::permutations(names.clone()));
    let unregister_order: Vec<&str> = tc.draw(gs::permutations(names));

    let dir = tempfile::tempdir().require("tempdir");
    let root = dir.path();

    register_all(root, &register_order);
    assert_eq!(
        discovery::list_tools(root).len(),
        TOOLS.len(),
        "registered tool count mismatch"
    );

    unregister_all(root, &unregister_order);
    assert!(
        !discovery::has_manifest(root),
        "manifest left behind after unregistering all tools"
    );
    assert!(
        !root.join(".genesis").exists(),
        ".genesis/ directory left behind after unregistering all tools"
    );

    discovery::unregister(root, "ghost-tool").require("ghost unregister is a no-op");
    assert!(
        !discovery::has_manifest(root),
        "ghost unregister created a manifest"
    );
}
