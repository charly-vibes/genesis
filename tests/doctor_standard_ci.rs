//! Standard battery: the CI-workflow check.
//!
//! bd genesis-ykp — tasks 2.7/2.8.

use genesis::doctor::{CheckStatus, CiWorkflowCheck, DoctorRunner};
use std::path::PathBuf;

fn doctor_ci_runner(path: Option<PathBuf>) -> DoctorRunner {
    DoctorRunner::new(vec![Box::new(CiWorkflowCheck::new(path))])
}

#[test]
fn doctor_ci_present_workflow_is_healthy() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".github/workflows")).unwrap();
    std::fs::write(dir.path().join(".github/workflows/ci.yml"), "on: push\n").unwrap();
    let report = doctor_ci_runner(Some(".github/workflows/ci.yml".into()))
        .run(dir.path(), false)
        .unwrap();
    assert_eq!(report.checks[0].status, CheckStatus::Pass);
    assert!(report.is_healthy());
}

#[test]
fn doctor_ci_missing_workflow_fails_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let report = doctor_ci_runner(Some(".github/workflows/ci.yml".into()))
        .run(dir.path(), false)
        .unwrap();
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(
        report.checks[0]
            .message
            .contains(".github/workflows/ci.yml"),
        "failure must name the workflow: {}",
        report.checks[0].message
    );
    assert!(report.summary.has_failures());
}

#[test]
fn doctor_ci_unconfigured_workflow_is_not_applicable() {
    let dir = tempfile::tempdir().unwrap();
    let report = doctor_ci_runner(None).run(dir.path(), false).unwrap();
    assert_eq!(report.checks[0].status, CheckStatus::NotApplicable);
    assert_ne!(report.checks[0].status, CheckStatus::Pass);
    assert!(!report.summary.has_failures());
    assert_eq!(report.summary.not_applicable, 1);
}
