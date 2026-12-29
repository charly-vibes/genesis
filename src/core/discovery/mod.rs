//! Tool discovery via `.genesis/tools.toml` manifest.
//!
//! Provides a convention-based mechanism for genesis-based tools to declare
//! their presence in a project, so that orchestration tools like wai can
//! discover them without hardcoding a list.
//!
//! ## Convention
//!
//! Tools that use genesis write their metadata to `.genesis/tools.toml` at
//! the project root during their `init` command. The manifest is a simple
//! TOML file:
//!
//! ```toml
//! [tools.wai]
//! description = "Workflow manager for AI-driven development"
//! detector = { type = "directory", path = ".wai" }
//!
//! [tools.dont]
//! description = "Decision-logged conventions"
//! detector = { type = "directory", path = ".dont" }
//! ```
//!
//! ## Usage
//!
//! ```rust,no_run
//! use std::path::Path;
//! use genesis::discovery::{scan, register};
//!
//! let project = Path::new("/path/to/project");
//!
//! // Wai calls this instead of a hardcoded list:
//! let tools = scan(project);
//! for tool in &tools {
//!     println!("{}: installed = {}", tool.name, tool.installed());
//! }
//!
//! // A tool registers itself during init:
//! register(project, "my-tool", "My tool description",
//!     "directory", ".my-tool").unwrap();
//! ```

// BTreeMap so [tools.*] serializes in fully sorted key order — byte-stable
// across read+write cycles and diffs churn-free.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

mod read;
mod registry;
mod scan;

pub use read::{parse_manifest, read_manifest, read_manifest_checked};
pub use registry::{has_manifest, list_tools, register, register_with_contract, unregister};
pub use scan::{ScanReport, scan, scan_report};

/// The filename for the genesis tool manifest, relative to the project root.
pub const MANIFEST_FILENAME: &str = ".genesis/tools.toml";

/// Full manifest file contents.
///
/// The manifest stays a `config::ConfigFile`, so contracts ride the same
/// read/write/validate machinery every other declaration uses — no new
/// loader, no new format. Malformed contract entries are rejected at
/// parse time with a tool-labeled error (see [`parse_manifest`]), so the
/// default no-op `validate` is correct: a parsed `Manifest` is valid.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Manifest {
    /// Map of tool name to tool definition.
    #[serde(default)]
    pub tools: BTreeMap<String, ToolEntry>,
}

impl Manifest {
    /// One `(tool, contract)` pair per registered tool, so consumers
    /// never re-walk the manifest to run contract checks.
    pub fn contract_views(&self) -> Vec<crate::core::artifact_contract::ContractView> {
        self.tools
            .iter()
            .map(|(name, entry)| {
                crate::core::artifact_contract::ContractView::from_entry(name, entry)
            })
            .collect()
    }
}

impl crate::core::config::ConfigFile for Manifest {
    fn path(_repo_root: &Path) -> std::path::PathBuf {
        std::path::PathBuf::from(MANIFEST_FILENAME)
    }
}

/// A single tool entry in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolEntry {
    /// Human-readable description of the tool.
    #[serde(default)]
    pub description: String,
    /// How to detect whether this tool is active in a project.
    #[serde(default)]
    pub detector: DetectorDef,
    /// The tool version that registered (last wrote) this entry. A
    /// contract written by an older tool version is a derived artifact
    /// that has outlived its source — reported as `stale-contract`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The tool's artifact contract, if it declared one. Absent sections
    /// stay backward compatible with manifests predating contracts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<crate::core::artifact_contract::ContractDef>,
}

/// How to detect a tool's presence in a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectorDef {
    /// Detection strategy: `"directory"`, `"file"`, or `"command"`.
    #[serde(rename = "type")]
    pub detector_type: String,
    /// For `directory`/`file`, the path relative to the project root
    /// (e.g. `".wai"`, `"testaruda.toml"`). For `command`, the executable
    /// name looked up on `PATH` (e.g. `"wai"`). An empty path makes the
    /// entry invalid: it cannot answer "installed".
    #[serde(default)]
    pub path: String,
}

impl Default for DetectorDef {
    fn default() -> Self {
        Self {
            detector_type: "directory".to_string(),
            path: String::new(),
        }
    }
}

/// A tool that was detected (or not) in a project.
#[derive(Debug, Clone)]
pub struct DetectedTool {
    /// The tool name (e.g. `"wai"`, `"dont"`).
    pub name: String,
    /// Human-readable description.
    pub description: String,
    /// Whether the tool is declared in the manifest (it exists in the
    /// suite). Every manifest entry is declared by definition; the field
    /// keeps the declared/installed distinction explicit in reports.
    pub declared: bool,
    /// The outcome of probing this entry in the working copy at hand.
    pub status: ToolStatus,
}

/// The three detection outcomes for a declared tool.
///
/// A declared tool that is absent is [`ToolStatus::NotInstalled`] — a
/// finding, never an error. An entry that cannot be detected at all (no
/// detector path, or a detector kind that does not exist) is
/// [`ToolStatus::Invalid`], a distinct state reported rather than silently
/// collapsed into "not installed".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolStatus {
    /// The detector resolved: the tool is present in this working copy.
    /// `resolved_path` records what matched — for a `command` detector,
    /// the executable path on `PATH` it resolved to.
    Installed {
        /// The path that matched, when the detector records one.
        resolved_path: Option<String>,
    },
    /// Declared, but the detector found nothing in this working copy.
    NotInstalled,
    /// The entry itself is broken and cannot answer "installed".
    Invalid {
        /// Why the entry cannot be detected.
        reason: String,
    },
}

impl DetectedTool {
    /// Whether the tool is present in the working copy scanned.
    pub fn installed(&self) -> bool {
        matches!(self.status, ToolStatus::Installed { .. })
    }

    /// Whether the entry is invalid (cannot be detected at all).
    pub fn is_invalid(&self) -> bool {
        matches!(self.status, ToolStatus::Invalid { .. })
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[cfg(test)]
#[path = "tests_manifest_writes.rs"]
mod tests_manifest_writes;
