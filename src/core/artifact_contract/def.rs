//! Manifest-side contract types: [`ContractDef`], the
//! [`ArtifactContract`] declaration trait, and [`ContractView`].

use crate::core::artifact_contract::declared::DeclaredArtifact;
use crate::core::discovery::ToolEntry;
use serde::{Deserialize, Serialize};

/// A contract entry in `.genesis/tools.toml`.
///
/// The declaration is a derived artifact of the tool: it was written by a
/// specific version of the tool's code at `init` time, and it can
/// outlive that code. That is why it records [`ContractDef::version`],
/// and why a mismatch against the installed version is reported
/// (`stale-contract`) instead of silently trusted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContractDef {
    /// Artifacts the tool reads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumes: Vec<DeclaredArtifact>,
    /// Artifacts the tool writes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub produces: Vec<DeclaredArtifact>,
    /// Artifacts the tool's outputs are derived from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub derived_from: Vec<DeclaredArtifact>,
    /// The tool version that wrote this contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl ContractDef {
    /// Whether the contract declares nothing at all.
    pub fn is_empty(&self) -> bool {
        self.consumes.is_empty() && self.produces.is_empty() && self.derived_from.is_empty()
    }
}

/// The declaration surface a tool implements in code.
///
/// Every method returns static data and defaults to an empty slice, so a
/// tool that declares nothing adopts the trait in one line — and that
/// emptiness is then explicit and reportable (`no-contract`) instead of
/// invisible. Nothing here touches the filesystem: reality is checked by
/// the tool that owns the artifact, not by the contract.
pub trait ArtifactContract: Send + Sync {
    /// Artifacts this tool reads.
    fn consumes(&self) -> &[DeclaredArtifact] {
        &[]
    }

    /// Artifacts this tool writes.
    fn produces(&self) -> &[DeclaredArtifact] {
        &[]
    }

    /// Artifacts this tool's outputs are derived from.
    fn derived_from(&self) -> &[DeclaredArtifact] {
        &[]
    }
}

/// A `(tool, contract)` pair as the checks see it: the manifest entry's
/// contract (if any) plus the tool's installed version, both possibly
/// unrecorded — absence is never a pass.
#[derive(Debug, Clone)]
pub struct ContractView {
    /// Registered tool name.
    pub tool: String,
    /// The tool's declared contract, if it declared one.
    pub contract: Option<ContractDef>,
    /// The installed tool version, if the manifest records one.
    pub installed_version: Option<String>,
}

impl ContractView {
    /// Build a view from a manifest tool entry.
    pub fn from_entry(tool: &str, entry: &ToolEntry) -> Self {
        Self {
            tool: tool.to_string(),
            contract: entry.contract.clone(),
            installed_version: entry.version.clone(),
        }
    }
}
