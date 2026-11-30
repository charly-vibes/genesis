//! Wiring: suite_linter and doctor (3.2) — both checks run from a
//! manifest on disk and surface their findings.

use genesis::artifact_contract::{ContractLint, DanglingConsumer};
use genesis::doctor::DoctorRunner;
use genesis::suite_linter::LintCheck;

use super::scratch;

/// A manifest with two producers of one artifact reaches the suite
/// linter check as a `duplicate-producer` finding.
#[test]
fn suite_linter_check_reports_findings_from_manifest() {
    let root = scratch("linter");
    std::fs::create_dir_all(root.join(".genesis")).unwrap();
    std::fs::write(
        root.join(".genesis/tools.toml"),
        r#"
[tools.a]
description = "a"
contract = { produces = [{ path = "AGENTS.md" }] }

[tools.b]
description = "b"
contract = { produces = [{ path = "AGENTS.md" }] }
"#,
    )
    .unwrap();
    let results = ContractLint.run(&root).unwrap();
    assert!(
        results
            .iter()
            .any(|r| r.message.contains("duplicate-producer"))
    );
}

/// A manifest with an unproduced consumption reaches the doctor check
/// as a `dangling-consumer` finding.
#[test]
fn doctor_dangling_consumer_reports() {
    let root = scratch("doctor");
    std::fs::create_dir_all(root.join(".genesis")).unwrap();
    std::fs::write(
        root.join(".genesis/tools.toml"),
        r#"
[tools.a]
description = "a"
contract = { consumes = [{ path = "plan.json" }] }
"#,
    )
    .unwrap();
    let runner = DoctorRunner::new(vec![Box::new(DanglingConsumer)]);
    let report = runner.run(&root, false).unwrap();
    assert!(
        report
            .checks
            .iter()
            .any(|e| e.message.contains("dangling-consumer"))
    );
}
