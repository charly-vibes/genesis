//! Wiring of the contract checks into the suite linter and doctor.

use super::{check_all, dangling_consumer_findings};
use crate::core::suite_linter::LintResult;

/// Suite linter check: contract lints over the project's manifest.
///
/// Reports `no-contract`, `duplicate-producer`, `stale-contract`, and
/// `derivation-cycle`. A missing manifest is not a finding; an invalid
/// manifest is surfaced as the check's error.
pub struct ContractLint;

impl crate::core::suite_linter::LintCheck for ContractLint {
    fn name(&self) -> &'static str {
        "artifact-contracts"
    }

    fn description(&self) -> &'static str {
        "Contract lints: no-contract, duplicate-producer, stale-contract, derivation-cycle"
    }

    fn run(
        &self,
        repo_root: &std::path::Path,
    ) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        match crate::core::discovery::read_manifest_checked(repo_root)? {
            Some(manifest) => Ok(check_all(&manifest.contract_views())),
            None => Ok(Vec::new()),
        }
    }
}

/// Doctor check: consumers with no producer.
///
/// Reported from declarations alone, so no filesystem probing is needed
/// to decide.
pub struct DanglingConsumer;

impl crate::core::doctor::DoctorCheck for DanglingConsumer {
    fn name(&self) -> &'static str {
        "dangling-consumer"
    }

    fn description(&self) -> &'static str {
        "Consumed artifacts that no registered tool produces"
    }

    fn run(
        &self,
        repo_root: &std::path::Path,
    ) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        match crate::core::discovery::read_manifest_checked(repo_root)? {
            Some(manifest) => Ok(dangling_consumer_findings(&manifest.contract_views())),
            None => Ok(Vec::new()),
        }
    }
}
