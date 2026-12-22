//! Manifest integration (2.1): contract entries parse, malformed
//! artifact entries are labeled errors, legacy manifests are unchanged.

use genesis::artifact_contract::DeclaredArtifact;
use genesis::discovery::{Manifest, parse_manifest};

use super::manifest_text;

/// An unknown key in a contract entry is refused naming it, not
/// silently ignored.
#[test]
fn unknown_key_in_entry_is_refused() {
    let err: Result<DeclaredArtifact, _> =
        serde_json::from_str(r#"{"path":"AGENTS.md","symbl":"agents-md"}"#);
    let err = err.unwrap_err().to_string();
    assert!(err.contains("symbl"), "error must name the key: {err}");
    assert!(
        err.contains("unknown key"),
        "error must say the key is unknown: {err}"
    );
}

/// A repeated key in an entry is a labeled error naming it, not an
/// overwrite of the earlier value.
#[test]
fn repeated_key_in_entry_is_refused() {
    let err: Result<DeclaredArtifact, _> = serde_json::from_str(r#"{"path":"a.md","path":"b.md"}"#);
    let err = err.unwrap_err();
    assert!(
        err.to_string().contains("path"),
        "error must name the key: {err}"
    );
    assert!(
        err.to_string().contains("repeated key"),
        "error must say the key is repeated: {err}"
    );
}

/// A strict entry is unchanged: exactly `path` or exactly `symbol`
/// parses as before.
#[test]
fn strict_single_key_entries_parse_unchanged() {
    let path: DeclaredArtifact = serde_json::from_str(r#"{"path":"AGENTS.md"}"#).unwrap();
    assert_eq!(path, DeclaredArtifact::Path("AGENTS.md".into()));

    let symbol: DeclaredArtifact = serde_json::from_str(r#"{"symbol":"agents-md"}"#).unwrap();
    assert_eq!(symbol, DeclaredArtifact::Symbol("agents-md".into()));
}

/// Both keys still fail with the same message as before.
#[test]
fn both_keys_still_fail_with_unchanged_message() {
    let err: Result<DeclaredArtifact, _> = serde_json::from_str(r#"{"path":"a.md","symbol":"a"}"#);
    let err = err.unwrap_err().to_string();
    assert!(
        err.contains("artifact entry must set exactly one of 'path' or 'symbol'"),
        "unexpected message: {err}"
    );
}

/// A refused entry in a real manifest is labeled end to end: tool and
/// entry index.
#[test]
fn unknown_key_entry_is_labeled_in_manifest() {
    let bad = r#"
[tools.wai]
description = "x"
contract = { produces = [{ path = "AGENTS.md", symbl = "agents-md" }] }
"#;
    let err = parse_manifest(bad).unwrap_err();
    assert!(
        err.starts_with("tools.wai.contract.produces[0]:"),
        "error must label tool and entry: {err}"
    );
}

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
