//! Registering and unregistering tools in the manifest.

use super::{DetectorDef, MANIFEST_FILENAME, Manifest, ToolEntry};
use crate::core::artifact_contract::ContractDef;
use std::path::Path;

/// Register a tool in the genesis manifest.
///
/// Creates the `.genesis/` directory and `tools.toml` file if they don't
/// exist, and adds/updates the tool entry.
///
/// Tools should call this during their `init` command.
pub fn register(
    project_root: &Path,
    name: &str,
    description: &str,
    detector_type: &str,
    detector_path: &str,
) -> Result<(), String> {
    register_with_contract(
        project_root,
        name,
        description,
        detector_type,
        detector_path,
        None,
        None,
    )
}

/// Register a tool in the genesis manifest, recording the tool's own
/// version and (optionally) its artifact contract.
///
/// `tool_version` is the version of the calling tool — the version that
/// wrote this entry, which the `stale-contract` check compares against
/// the contract's recorded version. Tools should call this during their
/// `init` command.
#[allow(clippy::too_many_arguments)]
pub fn register_with_contract(
    project_root: &Path,
    name: &str,
    description: &str,
    detector_type: &str,
    detector_path: &str,
    tool_version: Option<&str>,
    contract: Option<ContractDef>,
) -> Result<(), String> {
    let manifest = super::read_manifest_checked(project_root)?.unwrap_or_default();
    let spec = ToolSpec {
        name,
        description,
        detector_type,
        detector_path,
        tool_version,
    };
    let entry = upsert_tool(manifest, &spec, contract);
    write_manifest(&manifest_path(project_root)?, &entry)
}

/// The manifest path, with its `.genesis/` parent created on demand.
fn manifest_path(project_root: &Path) -> Result<std::path::PathBuf, String> {
    let path = project_root.join(MANIFEST_FILENAME);
    ensure_manifest_dir(&path)?;
    Ok(path)
}

/// Create the manifest's parent directory (`.genesis/`) on demand.
fn ensure_manifest_dir(manifest_path: &Path) -> Result<(), String> {
    if let Some(parent) = manifest_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create .genesis/ directory: {e}"))?;
    }
    Ok(())
}

/// The registration arguments a tool passes to `register`; a plain bundle
/// so call sites stay short and `upsert_tool` keeps few parameters.
struct ToolSpec<'a> {
    name: &'a str,
    description: &'a str,
    detector_type: &'a str,
    detector_path: &'a str,
    tool_version: Option<&'a str>,
}

fn upsert_tool(
    mut manifest: Manifest,
    spec: &ToolSpec<'_>,
    contract: Option<ContractDef>,
) -> Manifest {
    let contract = stamped_contract(contract, spec.tool_version);
    let entry = tool_entry(spec, contract);
    manifest.tools.insert(spec.name.to_string(), entry);
    manifest
}

/// The contract to store: the writing tool stamps its own version onto
/// the declaration, so staleness stays reportable. A contract that
/// already carries a stamp keeps it.
fn stamped_contract(
    contract: Option<ContractDef>,
    tool_version: Option<&str>,
) -> Option<ContractDef> {
    contract.map(|mut c| {
        if c.version.is_none() {
            c.version = tool_version.map(str::to_string);
        }
        c
    })
}

/// The manifest entry for a freshly registered tool.
fn tool_entry(spec: &ToolSpec<'_>, contract: Option<ContractDef>) -> ToolEntry {
    ToolEntry {
        description: spec.description.to_string(),
        detector: DetectorDef {
            detector_type: spec.detector_type.to_string(),
            path: spec.detector_path.to_string(),
        },
        version: spec.tool_version.map(str::to_string),
        contract,
    }
}

/// Serialize the manifest to TOML and write it to `manifest_path`.
pub(crate) fn write_manifest(manifest_path: &Path, manifest: &Manifest) -> Result<(), String> {
    let content = toml::to_string_pretty(manifest)
        .map_err(|e| format!("failed to serialize manifest: {e}"))?;
    std::fs::write(manifest_path, &content)
        .map_err(|e| format!("failed to write manifest: {e}"))?;
    Ok(())
}

/// Remove a tool from the genesis manifest.
///
/// Useful for `deinit` or uninstall workflows. A missing manifest is a
/// no-op success: there is nothing to remove and none must be created.
pub fn unregister(project_root: &Path, name: &str) -> Result<(), String> {
    let Some(mut manifest) = super::read_manifest_checked(project_root)? else {
        return Ok(());
    };
    manifest.tools.remove(name);
    let manifest_path = project_root.join(MANIFEST_FILENAME);
    if manifest.tools.is_empty() {
        remove_manifest_and_dir(&manifest_path)
    } else {
        write_manifest(&manifest_path, &manifest)
    }
}

/// Delete the manifest file, then the `.genesis/` parent if it is now empty.
fn remove_manifest_and_dir(manifest_path: &Path) -> Result<(), String> {
    std::fs::remove_file(manifest_path).map_err(|e| format!("failed to remove manifest: {e}"))?;
    if let Some(parent) = manifest_path.parent() {
        let _ = std::fs::remove_dir(parent);
    }
    Ok(())
}

/// List all tool names registered in the manifest.
pub fn list_tools(project_root: &Path) -> Vec<String> {
    match super::read_manifest(project_root) {
        Some(m) => m.tools.into_keys().collect(),
        None => Vec::new(),
    }
}

/// Check if the genesis manifest exists at the project root.
pub fn has_manifest(project_root: &Path) -> bool {
    project_root.join(MANIFEST_FILENAME).exists()
}
