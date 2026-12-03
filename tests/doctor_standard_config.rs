//! Standard battery: the config check.
//!
//! bd genesis-ykp — tasks 2.1/2.2.

mod common;

use common::TestUnwrap;

use genesis::doctor::{CheckStatus, ConfigCheck, DoctorRunner};
use std::path::PathBuf;

fn doctor_config_runner(path: Option<PathBuf>) -> DoctorRunner {
    DoctorRunner::new(vec![Box::new(ConfigCheck::new(path))])
}

#[test]
fn doctor_config_existing_valid_config_passes() {
    let dir = tempfile::tempdir().require("fixture ok");
    std::fs::write(dir.path().join("tool.toml"), "key = \"value\"\n").require("fixture ok");
    let report = doctor_config_runner(Some("tool.toml".into()))
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks.len(), 1);
    assert_eq!(report.checks[0].status, CheckStatus::Pass);
    assert!(report.is_healthy());
}

#[test]
fn doctor_config_missing_config_fails_naming_the_file() {
    let dir = tempfile::tempdir().require("fixture ok");
    let report = doctor_config_runner(Some("tool.toml".into()))
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(
        report.checks[0].message.contains("tool.toml"),
        "failure must name the file: {}",
        report.checks[0].message
    );
    assert!(report.summary.has_failures());
}

#[test]
fn doctor_config_unparsable_config_fails_naming_the_file() {
    let dir = tempfile::tempdir().require("fixture ok");
    std::fs::write(
        dir.path().join("tool.toml"),
        "not [ valid toml".to_string() + "\n",
    )
    .require("fixture ok");
    let report = doctor_config_runner(Some("tool.toml".into()))
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(report.checks[0].message.contains("tool.toml"));
}

#[test]
fn doctor_config_unconfigured_config_is_not_applicable() {
    let dir = tempfile::tempdir().require("fixture ok");
    let report = doctor_config_runner(None)
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::NotApplicable);
    // Never claims health for something not examined.
    assert_ne!(report.checks[0].status, CheckStatus::Pass);
    assert!(!report.summary.has_failures());
    assert_eq!(report.summary.not_applicable, 1);
    assert_eq!(report.summary.pass, 0);
}
