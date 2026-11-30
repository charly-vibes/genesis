//! Manifest integration (2.1): contract entries parse, malformed
//! artifact entries are labeled errors, legacy manifests are unchanged.

use genesis::artifact_contract::DeclaredArtifact;
use genesis::discovery::{Manifest, parse_manifest};

use super::manifest_text;

/// A contract entry parses into its declared artifacts and versions.
#[test]
fn manifest_entry_with_contract_parses() {
    let manifest = parse_manifest(&manifest_text()).unwrap();
    let wai = manifest.tools.get("wai").unwrap();
    let contract = wai.contract.as_ref().unwrap();
    assert_eq!(
        contract.produces,
        [DeclaredArtifact::Path("AGENTS.md".into())]
    );
    assert_eq!(
        contract.consumes,
        [DeclaredArtifact::Path("plan.json".into())]
    );
    assert_eq!(contract.version.as_deref(), Some("0.6.1"));
    assert_eq!(wai.version.as_deref(), Some("0.6.1"));
}

/// A malformed artifact entry is a labeled error naming the tool and
/// the entry — both for both-keys and no-key shapes.
#[test]
fn malformed_artifact_is_a_labeled_error() {
    let bad = r#"
[tools.wai]
description = "x"
contract = { produces = [{ path = "AGENTS.md", symbol = "agents-md" }] }
"#;
    let err = parse_manifest(bad).unwrap_err();
    assert!(err.contains("wai"), "error must name the tool: {err}");
    assert!(err.contains("contract"), "error must name the entry: {err}");

    let bad_neither = r#"
[tools.wai]
description = "x"
contract = { produces = [{}] }
"#;
    assert!(parse_manifest(bad_neither).unwrap_err().contains("wai"));
}

/// A manifest predating contracts parses unchanged: no contract, no
/// version, and the empty default manifest is empty.
#[test]
fn manifest_without_contracts_parses_unchanged() {
    let legacy = r#"
[tools.wai]
description = "workflow manager"
detector = { type = "directory", path = ".wai" }
"#;
    let manifest = parse_manifest(legacy).unwrap();
    let wai = manifest.tools.get("wai").unwrap();
    assert!(wai.contract.is_none());
    assert!(wai.version.is_none());

    let empty = Manifest::default();
    assert!(empty.tools.is_empty());
}
