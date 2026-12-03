//! Status bridge: a registered doctor runner contributes its findings;
//! not-applicable rows produce no failure item; severity is preserved.
//!
//! bd genesis-ykp — tasks 3.1/3.2.

use genesis::doctor::{DoctorCheck, DoctorRunner};
use genesis::status::{StatusBuilder, StatusLevel};
use genesis::suite_linter::{LintResult, Severity};
use std::path::Path;

struct WarnCheck;
impl DoctorCheck for WarnCheck {
    fn name(&self) -> &'static str {
        "warn-check"
    }
    fn description(&self) -> &'static str {
        "Always warns"
    }
    fn run(&self, _: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        Ok(vec![LintResult::new(
            "kind of a concern",
            Severity::Warning,
        )])
    }
}

struct FailCheck;
impl DoctorCheck for FailCheck {
    fn name(&self) -> &'static str {
        "fail-check"
    }
    fn description(&self) -> &'static str {
        "Always fails"
    }
    fn run(&self, _: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        Ok(vec![LintResult::new("definitely broken", Severity::Error)])
    }
}

/// Unconfigured config check: reports not-applicable via the runner.
fn doctor_bridge_bridge_runner() -> DoctorRunner {
    DoctorRunner::new(vec![
        Box::new(WarnCheck),
        Box::new(FailCheck),
        Box::new(genesis::doctor::ConfigCheck::new(None)),
    ])
}

#[test]
fn doctor_findings_reach_the_dashboard() {
    let mut builder = StatusBuilder::new();
    builder.register_doctor("my-tool", doctor_bridge_bridge_runner());
    let root = std::env::current_dir().unwrap();
    let status = builder.build(&root).unwrap();
    assert_eq!(status.sections.len(), 1);
    let section = &status.sections[0];

    let labels: Vec<&str> = section.items.iter().map(|i| i.label.as_str()).collect();
    assert!(labels.contains(&"warn-check"), "items: {labels:?}");
    assert!(labels.contains(&"fail-check"), "items: {labels:?}");
    // Not-applicable row produces no item.
    assert!(!labels.contains(&"config"), "items: {labels:?}");
}

#[test]
fn doctor_bridge_severity_is_preserved() {
    let mut builder = StatusBuilder::new();
    builder.register_doctor("my-tool", doctor_bridge_bridge_runner());
    let root = std::env::current_dir().unwrap();
    let status = builder.build(&root).unwrap();
    let level_of = |label: &str| {
        status.sections[0]
            .items
            .iter()
            .find(|i| i.label == label)
            .map(|i| i.level)
            .unwrap()
    };
    assert_eq!(level_of("warn-check"), StatusLevel::Warning);
    assert_eq!(level_of("fail-check"), StatusLevel::Error);
    assert_eq!(status.sections[0].level, StatusLevel::Error);
}

#[test]
fn doctor_bridge_all_not_applicable_doctor_is_healthy_in_the_dashboard() {
    let mut builder = StatusBuilder::new();
    builder.register_doctor(
        "my-tool",
        DoctorRunner::new(vec![Box::new(genesis::doctor::ConfigCheck::new(None))]),
    );
    let root = std::env::current_dir().unwrap();
    let status = builder.build(&root).unwrap();
    let section = &status.sections[0];
    assert!(section.items.is_empty());
    assert_eq!(section.level, StatusLevel::Healthy);
}
