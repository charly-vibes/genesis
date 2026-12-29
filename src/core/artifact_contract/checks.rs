//! Pure checks: declarations in, findings out. Each check turns
//! [`ContractView`]s into [`LintResult`]s with no filesystem probing.

use super::{
    ContractDef, ContractView, DANGLING_CONSUMER, DUPLICATE_PRODUCER, NO_CONTRACT, STALE_CONTRACT,
};
use crate::core::suite_linter::{LintResult, Severity};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// Check one in-code contract implementation (trait object, no
/// generics). Reports `no-contract` when the contract declares nothing.
pub fn check_contract(tool: &str, contract: &dyn super::ArtifactContract) -> Vec<LintResult> {
    let def = ContractDef {
        consumes: contract.consumes().to_vec(),
        produces: contract.produces().to_vec(),
        derived_from: contract.derived_from().to_vec(),
        version: None,
    };
    if def.is_empty() {
        vec![no_contract_result(tool)]
    } else {
        Vec::new()
    }
}

/// Run the manifest contract checks over `(tool, contract)` pairs:
/// `no-contract`, `duplicate-producer`, `stale-contract`, and
/// `derivation-cycle`. `dangling-consumer` is `doctor`'s check and lives
/// in [`dangling_consumer_findings`].
pub fn check_all(views: &[ContractView]) -> Vec<LintResult> {
    let mut findings = Vec::new();
    findings.extend(no_contract_findings(views));
    findings.extend(duplicate_producer_findings(views));
    findings.extend(stale_contract_findings(views));
    findings.extend(super::cycle::derivation_cycle_findings(views));
    findings
}

/// `no-contract` — a registered tool with no contract (advisory).
fn no_contract_findings(views: &[ContractView]) -> Vec<LintResult> {
    views
        .iter()
        .filter(|v| v.contract.as_ref().is_none_or(ContractDef::is_empty))
        .map(|v| no_contract_result(&v.tool))
        .collect()
}

fn no_contract_result(tool: &str) -> LintResult {
    LintResult::new(
        format!("{NO_CONTRACT}: tool '{tool}' declares no artifact contract"),
        Severity::Advisory,
    )
}

/// `duplicate-producer` — two tools producing the same artifact (a
/// finding, not a warning). Only same-kind declarations collide: a path
/// and a symbol never match, whatever their text.
fn duplicate_producer_findings(views: &[ContractView]) -> Vec<LintResult> {
    collect_producers(views)
        .into_values()
        .filter_map(|(artifact, tools)| producer_result(&artifact, &tools))
        .collect()
}

/// Producers per artifact key: the artifact's display name and the
/// tools that declare they produce it.
fn collect_producers(views: &[ContractView]) -> BTreeMap<String, (String, Vec<String>)> {
    let mut producers: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    for v in views {
        let Some(contract) = &v.contract else {
            continue;
        };
        for artifact in &contract.produces {
            producers
                .entry(artifact.key())
                .or_insert_with(|| (artifact.to_string(), Vec::new()))
                .1
                .push(v.tool.clone());
        }
    }
    producers
}

/// The finding for one artifact produced by two or more tools.
fn producer_result(artifact: &str, tools: &[String]) -> Option<LintResult> {
    if tools.len() < 2 {
        return None;
    }
    let names: Vec<String> = tools.iter().map(|t| format!("'{t}'")).collect();
    Some(LintResult::new(
        format!(
            "{DUPLICATE_PRODUCER}: {} both produce {artifact}",
            names.join(" and ")
        ),
        Severity::Error,
    ))
}

/// `dangling-consumer` — a declared consumed artifact that no registered
/// tool produces. Reported by `doctor`; needs no filesystem probing.
pub fn dangling_consumer_findings(views: &[ContractView]) -> Vec<LintResult> {
    let produced = produced_keys(views);
    views
        .iter()
        .flat_map(|v| dangling_in_view(v, &produced))
        .collect()
}

/// Keys of every artifact any registered tool produces.
fn produced_keys(views: &[ContractView]) -> BTreeSet<String> {
    views
        .iter()
        .filter_map(|v| v.contract.as_ref())
        .flat_map(|c| c.produces.iter().map(|a| a.key()))
        .collect()
}

/// Every consumption of `view`'s contract that nothing produces.
fn dangling_in_view(view: &ContractView, produced: &BTreeSet<String>) -> Vec<LintResult> {
    let Some(contract) = view.contract.as_ref() else {
        return Vec::new();
    };
    contract
        .consumes
        .iter()
        .filter(|a| !produced.contains(&a.key()))
        .map(|artifact| {
            LintResult::new(
                format!(
                    "{DANGLING_CONSUMER}: tool '{}' consumes {artifact} but no registered tool produces it",
                    view.tool
                ),
                Severity::Error,
            )
        })
        .collect()
}

/// `stale-contract` — the declared contract version does not match the
/// installed tool version. An entry with no recorded version is also
/// stale: the declaration is a derived artifact and absence is not a
/// pass. A matching version is silent: both the declared and the
/// installed version must be recorded and equal for an entry to pass.
fn stale_contract_findings(views: &[ContractView]) -> Vec<LintResult> {
    views.iter().filter_map(stale_result).collect()
}

/// The staleness finding for one view, if its contract is stale.
fn stale_result(view: &ContractView) -> Option<LintResult> {
    let contract = view.contract.as_ref()?;
    let declared = contract.version.as_deref().unwrap_or("unrecorded");
    let installed = view.installed_version.as_deref().unwrap_or("unrecorded");
    let matching =
        contract.version.is_some() && view.installed_version.is_some() && declared == installed;
    (!matching).then(|| {
        LintResult::new(
            format!(
                "{STALE_CONTRACT}: tool '{}' contract was written by version {declared} but installed version is {installed}",
                view.tool
            ),
            Severity::Warning,
        )
    })
}
