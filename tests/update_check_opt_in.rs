//! Opt-in guard for the version sources: without the `update-check` feature
//! the HTTP stack is absent from the dependency graph, so no version lookup
//! is possible (spec: Sources stay opt-in). Runs ungated on purpose — it
//! must pass precisely when the feature is NOT enabled.

use std::process::Command;

fn normal_deps(feature: &str) -> String {
    let output = Command::new("cargo")
        .arg("tree")
        .args(feature.split_whitespace())
        .args(["-e", "normal"])
        .output()
        .expect("spawn cargo tree");
    assert!(
        output.status.success(),
        "cargo tree {feature} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("cargo tree output is UTF-8")
}

#[test]
fn http_stack_absent_without_feature() {
    let tree = normal_deps("--no-default-features");
    for crate_ in ["ureq", "semver"] {
        assert!(
            !tree.contains(crate_),
            "{crate_} must not be in the dependency graph without the update-check feature"
        );
    }
}

#[test]
fn feature_selects_the_http_stack() {
    let tree = normal_deps("--features update-check");
    for crate_ in ["ureq", "semver"] {
        assert!(
            tree.contains(crate_),
            "{crate_} must be pulled by the update-check feature"
        );
    }
}
