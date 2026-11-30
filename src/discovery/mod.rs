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
//!     println!("detected: {} (detected: {})", tool.name, tool.detected);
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
pub use scan::scan;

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
    pub fn contract_views(&self) -> Vec<crate::artifact_contract::ContractView> {
        self.tools
            .iter()
            .map(|(name, entry)| crate::artifact_contract::ContractView::from_entry(name, entry))
            .collect()
    }
}

impl crate::config::ConfigFile for Manifest {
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
    pub contract: Option<crate::artifact_contract::ContractDef>,
}

/// How to detect a tool's presence in a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectorDef {
    /// Detection strategy: `"directory"` or `"file"`.
    #[serde(rename = "type")]
    pub detector_type: String,
    /// Path relative to the project root (e.g. `".wai"`, `"testaruda.toml"`).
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
    /// Whether the tool's detector marker was found in the project.
    pub detected: bool,
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
