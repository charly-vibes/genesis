//! Standard battery: the managed-block drift check.
//!
//! bd genesis-ykp — tasks 2.5/2.6.

mod common;

use common::TestUnwrap;

use genesis::doctor::{CheckStatus, DoctorRunner, ManagedBlockSpec, ManagedBlocksCheck};
use genesis::managed_block::{BlockDef, BlockInjector, BlockRegistry};
use std::path::PathBuf;

const NAME: &str = "TOOL";
const CONTENT: &str = "injected content";

fn doctor_blocks_spec(path: PathBuf) -> ManagedBlockSpec {
    ManagedBlockSpec {
        path,
        block: BlockDef::new(NAME),
        content: CONTENT.to_string(),
    }
}

fn doctor_blocks_runner(blocks: Vec<ManagedBlockSpec>) -> DoctorRunner {
    DoctorRunner::new(vec![Box::new(ManagedBlocksCheck::new(blocks))])
}

fn doctor_blocks_injected_file(dir: &std::path::Path, content: &str) -> PathBuf {
    let path = dir.join("README.md");
    let mut registry = BlockRegistry::new();
    registry.register(BlockDef::new(NAME));
    let injector = BlockInjector::new(registry);
    injector.inject(&path, NAME, content).require("fixture ok");
    path
}

#[test]
fn doctor_blocks_matching_block_is_healthy() {
    let dir = tempfile::tempdir().require("fixture ok");
    let path = doctor_blocks_injected_file(dir.path(), CONTENT);
    let report = doctor_blocks_runner(vec![doctor_blocks_spec(path)])
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::Pass);
    assert!(report.is_healthy());
}

#[test]
fn doctor_blocks_drifted_block_fails_naming_the_block() {
    let dir = tempfile::tempdir().require("fixture ok");
    let path = doctor_blocks_injected_file(dir.path(), "hand-edited content");
    let report = doctor_blocks_runner(vec![doctor_blocks_spec(path)])
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(
        report.checks[0].message.contains(NAME),
        "failure must name the block: {}",
        report.checks[0].message
    );
    assert!(report.summary.has_failures());
}

#[test]
fn doctor_blocks_missing_block_fails_naming_the_block() {
    let dir = tempfile::tempdir().require("fixture ok");
    let path = dir.path().join("README.md");
    std::fs::write(&path, "no block here").require("fixture ok");
    let report = doctor_blocks_runner(vec![doctor_blocks_spec(path)])
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::Fail);
    assert!(report.checks[0].message.contains(NAME));
}

#[test]
fn doctor_blocks_no_configured_blocks_is_not_applicable() {
    let dir = tempfile::tempdir().require("fixture ok");
    let report = doctor_blocks_runner(vec![])
        .run(dir.path(), false)
        .require("fixture ok");
    assert_eq!(report.checks[0].status, CheckStatus::NotApplicable);
    assert_ne!(report.checks[0].status, CheckStatus::Pass);
    assert!(!report.summary.has_failures());
    assert_eq!(report.summary.not_applicable, 1);
}
