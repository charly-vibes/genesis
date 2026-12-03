//! The battery: exactly the four standard checks; applicable and
//! not-applicable rows are distinguishable in one report.
//!
//! bd genesis-ykp — tasks 2.9/2.10.

mod common;

use common::TestUnwrap;

use genesis::doctor::{
    CheckStatus, DoctorRunner, ManagedBlockSpec, StandardBatteryConfig, standard_battery,
};
use genesis::managed_block::BlockDef;
use std::path::PathBuf;

const NAMES: [&str; 4] = ["config", "git-repo", "managed-blocks", "ci-workflow"];

#[test]
fn doctor_battery_battery_enumerates_exactly_the_four_standard_checks() {
    let battery = standard_battery(&StandardBatteryConfig::default());
    assert_eq!(battery.len(), 4);
    let mut names: Vec<&str> = battery.iter().map(|c| c.name()).collect();
    names.sort_unstable();
    let mut expected = NAMES;
    expected.sort_unstable();
    assert_eq!(names, expected);
}

/// Fixture directory: config file present, one managed block injected.
fn partially_configured_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().require("tempdir");
    std::fs::write(dir.path().join("tool.toml"), "key = 1\n").require("write config fixture");
    let mut registry = genesis::managed_block::BlockRegistry::new();
    registry.register(BlockDef::new("TOOL"));
    genesis::managed_block::BlockInjector::new(registry)
        .inject(&dir.path().join("README.md"), "TOOL", "x")
        .require("inject managed block fixture");
    dir
}

/// Battery config matching the partially configured directory.
fn partially_configured_battery_config() -> StandardBatteryConfig {
    StandardBatteryConfig {
        config_path: Some(PathBuf::from("tool.toml")),
        managed_blocks: vec![ManagedBlockSpec {
            path: PathBuf::from("README.md"),
            block: BlockDef::new("TOOL"),
            content: "x".to_string(),
        }],
        ci_workflow: None,
    }
}

/// Fixture: config file present, one managed block injected, CI unset.
fn partially_configured_fixture() -> (tempfile::TempDir, genesis::doctor::DoctorReport) {
    let dir = partially_configured_dir();
    let report = DoctorRunner::new(standard_battery(&partially_configured_battery_config()))
        .run(dir.path(), false)
        .require("run battery");
    (dir, report)
}

/// Row lookup by check name; panics like the inline `find` it replaces.
fn row_status(checks: &[(String, CheckStatus)], name: &str) -> CheckStatus {
    checks
        .iter()
        .find(|(n, _)| n == name)
        .require("battery row present")
        .1
}

#[test]
fn doctor_battery_partially_configured_battery_distinguishes_rows() {
    let (_dir, report) = partially_configured_fixture();
    assert_eq!(report.checks.len(), 4);
    let mut by_name: Vec<(String, CheckStatus)> = report
        .checks
        .iter()
        .map(|c| (c.name.clone(), c.status))
        .collect();
    by_name.sort_by(|a, b| a.0.cmp(&b.0));

    assert_eq!(row_status(&by_name, "config"), CheckStatus::Pass);
    assert_eq!(row_status(&by_name, "managed-blocks"), CheckStatus::Pass);
    assert_eq!(
        row_status(&by_name, "ci-workflow"),
        CheckStatus::NotApplicable
    );
    assert_eq!(row_status(&by_name, "git-repo"), CheckStatus::Fail);

    // A reader can tell applicable from not-applicable rows.
    assert_eq!(report.summary.not_applicable, 1);
    assert_eq!(report.summary.pass, 2);
    assert_eq!(report.summary.fail, 1);
    assert!(report.summary.has_failures());
}
