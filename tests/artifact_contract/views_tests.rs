//! Accessor (2.3): `contract_views` pairs tools with their contracts
//! and installed versions.

use super::manifest_text;

/// Each registered tool gets one view carrying its contract and version.
#[test]
fn contract_views_pair_tools_with_contracts() {
    let manifest = genesis::discovery::parse_manifest(&manifest_text()).unwrap();
    let views = manifest.contract_views();
    assert_eq!(views.len(), 2);
    let wai = views.iter().find(|v| v.tool == "wai").unwrap();
    assert!(wai.contract.is_some());
    assert_eq!(wai.installed_version.as_deref(), Some("0.6.1"));
}
