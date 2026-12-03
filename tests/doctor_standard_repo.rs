//! Standard battery: the Git-repository check.
//!
//! bd genesis-ykp — tasks 2.3/2.4.

use genesis::doctor::{CheckStatus, DoctorRunner, InGitRepoCheck};

#[test]
fn doctor_repo_inside_a_repository_is_healthy() {
    // The test process runs inside this repository.
    let root = std::env::current_dir().unwrap();
    let report = DoctorRunner::new(vec![Box::new(InGitRepoCheck)])
        .run(&root, false)
        .unwrap();
    assert_eq!(report.checks[0].status, CheckStatus::Pass);
    assert!(report.is_healthy());
}

#[test]
fn doctor_repo_outside_a_repository_fails_naming_the_condition() {
    let dir = tempfile::tempdir().unwrap();
    let report = DoctorRunner::new(vec![Box::new(InGitRepoCheck)])
        .run(dir.path(), false)
        .unwrap();
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(
        report.checks[0]
            .message
            .contains("not inside a Git repository"),
        "failure must name the condition: {}",
        report.checks[0].message
    );
    assert!(report.summary.has_failures());
}
