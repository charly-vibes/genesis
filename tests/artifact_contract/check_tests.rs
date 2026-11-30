//! duplicate-producer / dangling-consumer (3.1): the two producer and
//! consumer checks over parsed views.

use genesis::artifact_contract::{check_all, dangling_consumer_findings};
use genesis::suite_linter::Severity;

use super::{manifest_text, views_from};

/// Two tools producing the same path are both named in one finding.
#[test]
fn duplicate_producer_names_both_tools() {
    let views = views_from(
        r#"
[tools.a]
description = "a"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "AGENTS.md" }] }

[tools.b]
description = "b"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "AGENTS.md" }] }
"#,
    );
    let findings = check_all(&views);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Error);
    assert!(findings[0].message.contains("duplicate-producer"));
    assert!(findings[0].message.contains("'a'") && findings[0].message.contains("'b'"));
    assert!(findings[0].message.contains("AGENTS.md"));
}

/// A consumed artifact with no producer names the tool and the artifact.
#[test]
fn dangling_consumer_names_tool_and_artifact() {
    let views = views_from(
        r#"
[tools.a]
description = "a"
contract = { consumes = [{ path = "plan.json" }] }
"#,
    );
    let findings = dangling_consumer_findings(&views);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.contains("dangling-consumer"));
    assert!(findings[0].message.contains("'a'"));
    assert!(findings[0].message.contains("plan.json"));
}

/// A manifest whose consumption matches production fires neither check.
#[test]
fn consistent_manifest_fires_neither() {
    let views = views_from(&manifest_text());
    let consistent: Vec<genesis::artifact_contract::ContractView> = views
        .into_iter()
        .map(|mut v| {
            if let Some(c) = v.contract.as_mut() {
                c.consumes.clear();
            }
            v
        })
        .collect();
    assert!(check_all(&consistent).is_empty());
    assert!(dangling_consumer_findings(&consistent).is_empty());
}
