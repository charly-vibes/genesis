//! register writes the version (2b.2): `register_with_contract` stamps
//! the writing tool's version onto the declaration, and the roundtrip
//! is silent.

use genesis::artifact_contract::{
    ContractDef, DeclaredArtifact, check_all, dangling_consumer_findings,
};
use genesis::discovery::register_with_contract;

use super::scratch;

/// Registering with a contract records the tool version, stamps the
/// contract's version, and the roundtrip fires no checks.
#[test]
fn register_with_contract_writes_version() {
    let root = scratch("register");
    let contract = ContractDef {
        produces: vec![DeclaredArtifact::Path("AGENTS.md".into())],
        ..ContractDef::default()
    };
    register_with_contract(
        &root,
        "my-tool",
        "My tool",
        "directory",
        ".my-tool",
        Some("0.6.1"),
        Some(contract.clone()),
    )
    .unwrap();

    let manifest = genesis::discovery::read_manifest(&root).unwrap();
    let entry = manifest.tools.get("my-tool").unwrap();
    assert_eq!(entry.version.as_deref(), Some("0.6.1"));
    let mut stamped = contract.clone();
    stamped.version = Some("0.6.1".into());
    assert_eq!(entry.contract, Some(stamped));

    let views = manifest.contract_views();
    assert!(check_all(&views).is_empty());
    assert!(dangling_consumer_findings(&views).is_empty());
}
