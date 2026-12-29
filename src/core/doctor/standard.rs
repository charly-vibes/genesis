//! Standard doctor battery: the four checks every fleet tool can share.
//!
//! Each check is parameterized by the tool's own inputs — config path,
//! managed-block names, CI workflow path. A check the tool did not configure
//! reports not-applicable (never healthy), so reports stay comparable across
//! tools without lying about what was examined.
//!
//! # Examples
//!
//! ```rust
//! use genesis::doctor::{DoctorRunner, StandardBatteryConfig, standard_battery};
//! use genesis::managed_block::BlockDef;
//! use std::path::PathBuf;
//!
//! let battery = StandardBatteryConfig {
//!     config_path: Some(PathBuf::from("tool.toml")),
//!     managed_blocks: vec![],
//!     ci_workflow: Some(PathBuf::from(".github/workflows/ci.yml")),
//! };
//! let runner = DoctorRunner::new(standard_battery(&battery));
//! ```

use super::check::DoctorCheck;
use crate::core::managed_block::{BlockDef, BlockInjector, BlockRegistry};
use crate::core::suite_linter::{LintResult, Severity};
use std::path::{Path, PathBuf};

// ── Config check ──────────────────────────────────────────────────────

/// Check that the tool's config file exists and parses as TOML.
///
/// Reports not-applicable when no config path is configured.
pub struct ConfigCheck {
    path: Option<PathBuf>,
}

impl ConfigCheck {
    /// Configure the check with the tool's config path (relative paths are
    /// resolved against the repo root).
    pub fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl DoctorCheck for ConfigCheck {
    fn name(&self) -> &'static str {
        "config"
    }

    fn description(&self) -> &'static str {
        "Config file exists and parses"
    }

    fn not_applicable(&self) -> Option<String> {
        if self.path.is_some() {
            None
        } else {
            Some("no config file configured".to_string())
        }
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let path = self.path.as_ref().ok_or("config check is not configured")?;
        let full = resolve(repo_root, path);
        if !full.exists() {
            return Ok(vec![LintResult::new(
                format!("config file not found: {}", full.display()),
                Severity::Error,
            )]);
        }
        let text = std::fs::read_to_string(&full)?;
        if let Err(e) = text.parse::<toml::Value>() {
            return Ok(vec![LintResult::new(
                format!("config file does not parse: {}: {e}", full.display()),
                Severity::Error,
            )]);
        }
        Ok(vec![])
    }
}

// ── Git-repository check ──────────────────────────────────────────────

/// Check that the working directory is inside a Git repository.
///
/// Uses [`crate::core::git::repo_root_from`] (read-only walk, never invokes git).
pub struct InGitRepoCheck;

impl DoctorCheck for InGitRepoCheck {
    fn name(&self) -> &'static str {
        "git-repo"
    }

    fn description(&self) -> &'static str {
        "Working directory is inside a Git repository"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        match crate::core::git::repo_root_from(repo_root) {
            Ok(_) => Ok(vec![]),
            Err(_) => Ok(vec![LintResult::new(
                format!("not inside a Git repository: {}", repo_root.display()),
                Severity::Error,
            )]),
        }
    }
}

// ── Managed-block drift check ─────────────────────────────────────────

/// One configured managed block: file, block definition, expected content.
///
#[derive(Debug, Clone)]
pub struct ManagedBlockSpec {
    /// File the block lives in (relative paths are resolved against the
    /// repo root).
    pub path: PathBuf,
    /// Block definition (name and markers).
    pub block: BlockDef,
    /// The content the tool would inject today.
    pub content: String,
}

/// Check that configured managed blocks match their injected state.
///
/// Reports not-applicable when no blocks are configured.
pub struct ManagedBlocksCheck {
    blocks: Vec<ManagedBlockSpec>,
}

impl ManagedBlocksCheck {
    /// Configure the check with the tool's managed blocks.
    pub fn new(blocks: Vec<ManagedBlockSpec>) -> Self {
        Self { blocks }
    }
}

impl DoctorCheck for ManagedBlocksCheck {
    fn name(&self) -> &'static str {
        "managed-blocks"
    }

    fn description(&self) -> &'static str {
        "Managed blocks match their injected state"
    }

    fn not_applicable(&self) -> Option<String> {
        if self.blocks.is_empty() {
            Some("no managed blocks configured".to_string())
        } else {
            None
        }
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let results = self
            .blocks
            .iter()
            .filter_map(|spec| block_drift(repo_root, spec))
            .collect();
        Ok(results)
    }
}

// ── CI-workflow check ─────────────────────────────────────────────────

/// Check that the configured CI workflow file exists.
///
/// Reports not-applicable when no workflow path is configured.
pub struct CiWorkflowCheck {
    path: Option<PathBuf>,
}

impl CiWorkflowCheck {
    /// Configure the check with the workflow path (relative paths are
    /// resolved against the repo root).
    pub fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl DoctorCheck for CiWorkflowCheck {
    fn name(&self) -> &'static str {
        "ci-workflow"
    }

    fn description(&self) -> &'static str {
        "CI workflow file exists"
    }

    fn not_applicable(&self) -> Option<String> {
        if self.path.is_some() {
            None
        } else {
            Some("no CI workflow configured".to_string())
        }
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let path = self
            .path
            .as_ref()
            .ok_or("CI workflow check is not configured")?;
        let full = resolve(repo_root, path);
        if full.exists() {
            Ok(vec![])
        } else {
            Ok(vec![LintResult::new(
                format!("CI workflow not found: {}", full.display()),
                Severity::Error,
            )])
        }
    }
}

// ── Battery ───────────────────────────────────────────────────────────

/// The tool's own configuration for the standard battery.
///
/// Fields left `None`/empty make the corresponding check report
/// not-applicable instead of running.
#[derive(Debug, Clone, Default)]
pub struct StandardBatteryConfig {
    /// The tool's config file, if it has one.
    pub config_path: Option<PathBuf>,
    /// The tool's managed blocks, if it injects any.
    pub managed_blocks: Vec<ManagedBlockSpec>,
    /// The tool's CI workflow file, if it ships one.
    pub ci_workflow: Option<PathBuf>,
}

/// The four standard checks: config, git-repo, managed-blocks, ci-workflow.
///
/// The git-repository check is always applicable (it takes no tool input).
pub fn standard_battery(config: &StandardBatteryConfig) -> Vec<Box<dyn DoctorCheck>> {
    vec![
        Box::new(ConfigCheck::new(config.config_path.clone())),
        Box::new(InGitRepoCheck),
        Box::new(ManagedBlocksCheck::new(config.managed_blocks.clone())),
        Box::new(CiWorkflowCheck::new(config.ci_workflow.clone())),
    ]
}

/// The drift result for one configured block: the block is missing or
/// has drifted, or `None` when it matches its injected state.
fn block_drift(repo_root: &Path, spec: &ManagedBlockSpec) -> Option<LintResult> {
    let full = resolve(repo_root, &spec.path);
    let injector = block_injector(spec);
    let expected = injected_content(spec);
    match injector.read_block(&full, &spec.block.name) {
        None => Some(block_problem(spec, &full, "not found in")),
        Some(current) if current != expected => Some(block_problem(spec, &full, "has drifted in")),
        Some(_) => None,
    }
}

/// An injector holding exactly `spec`'s block.
fn block_injector(spec: &ManagedBlockSpec) -> BlockInjector {
    let mut registry = BlockRegistry::new();
    registry.register(spec.block.clone());
    BlockInjector::new(registry)
}

/// The content the tool would inject for `spec` today.
fn injected_content(spec: &ManagedBlockSpec) -> String {
    format!(
        "{}{}{}",
        spec.block.start_marker, spec.content, spec.block.end_marker
    )
}

/// The error result naming `spec`'s block and file with the problem seen.
fn block_problem(spec: &ManagedBlockSpec, path: &Path, problem: &str) -> LintResult {
    LintResult::new(
        format!(
            "managed block '{}' {problem} {}",
            spec.block.name,
            path.display()
        ),
        Severity::Error,
    )
}

/// Resolve a configured path against the repo root; absolute paths pass
/// through unchanged.
fn resolve(repo_root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        repo_root.join(path)
    }
}
