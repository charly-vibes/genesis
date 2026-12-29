//! Scanning a project for the tools the manifest declares, by probing
//! each detector's marker on disk (or the tool's executable on `PATH`).

use super::{DetectedTool, DetectorDef, ToolEntry, ToolStatus};
use std::path::{Path, PathBuf};

/// A discovery pass over one project root: the per-tool findings plus any
/// non-fatal diagnostics.
///
/// Discovery never fails and never panics: a malformed manifest is a
/// diagnostic on the report, not an error, and an entry that cannot be
/// detected is reported `Invalid` rather than swallowed.
#[derive(Debug, Clone, Default)]
pub struct ScanReport {
    /// One entry per declared tool, in manifest (sorted) order.
    pub tools: Vec<DetectedTool>,
    /// Non-fatal conditions met during the scan (e.g. a manifest that
    /// failed to parse, quoted verbatim).
    pub diagnostics: Vec<String>,
}

impl ScanReport {
    /// The tool with `name`, if it is declared in the manifest.
    pub fn tool(&self, name: &str) -> Option<&DetectedTool> {
        self.tools.iter().find(|t| t.name == name)
    }
}

/// Scan a project root for all genesis-based tools defined in the manifest.
///
/// Returns an empty vec if the manifest doesn't exist (no error — it's
/// normal for projects that don't use genesis tools yet). Use
/// [`scan_report`] when a malformed manifest must be surfaced.
pub fn scan(project_root: &Path) -> Vec<DetectedTool> {
    scan_report(project_root).tools
}

/// Scan a project root and report both the per-tool findings and any
/// non-fatal diagnostics (a malformed manifest among them).
pub fn scan_report(project_root: &Path) -> ScanReport {
    let mut diagnostics = Vec::new();
    let Some(manifest) = super::read_manifest(project_root) else {
        push_manifest_diagnostics(project_root, &mut diagnostics);
        return ScanReport {
            tools: Vec::new(),
            diagnostics,
        };
    };
    ScanReport {
        tools: manifest
            .tools
            .iter()
            .map(|(name, entry)| detect_tool(project_root, name, entry))
            .collect(),
        diagnostics,
    }
}

/// Diagnose a manifest that exists but cannot be parsed; a missing
/// manifest stays silent (nothing was declared, no noise).
fn push_manifest_diagnostics(project_root: &Path, diagnostics: &mut Vec<String>) {
    if !super::has_manifest(project_root) {
        return;
    }
    if let Err(e) = super::read_manifest_checked(project_root) {
        diagnostics.push(e);
    }
}

/// Probe one manifest entry: is its detector's marker present?
fn detect_tool(project_root: &Path, name: &str, entry: &ToolEntry) -> DetectedTool {
    DetectedTool {
        name: name.to_string(),
        description: entry.description.clone(),
        declared: true,
        status: probe(project_root, name, &entry.detector),
    }
}

/// Run one entry's detector, mapping every outcome — including broken
/// entries — onto the result, never onto an error.
fn probe(project_root: &Path, name: &str, detector: &DetectorDef) -> ToolStatus {
    if detector.path.is_empty() {
        return ToolStatus::Invalid {
            reason: format!(
                "tools.{name}: no detector path (type '{}')",
                detector.detector_type
            ),
        };
    }
    resolve_detector_path(project_root, name, detector)
}

/// Per-kind resolution: directory/file existence, command on `PATH`,
/// and the invalid state for unknown kinds.
fn resolve_detector_path(project_root: &Path, name: &str, detector: &DetectorDef) -> ToolStatus {
    match detector.detector_type.as_str() {
        "directory" => exists(project_root.join(&detector.path), "directory"),
        "file" => exists(project_root.join(&detector.path), "file"),
        "command" => resolve_command(&detector.path)
            .map(|path| ToolStatus::Installed {
                resolved_path: Some(path.display().to_string()),
            })
            .unwrap_or(ToolStatus::NotInstalled),
        other => ToolStatus::Invalid {
            reason: format!(
                "tools.{name}: unknown detector type '{other}' (expected 'directory', 'file' or 'command')"
            ),
        },
    }
}

/// `Installed` with the matched path when `path` is the wanted kind.
fn exists(path: PathBuf, kind: &str) -> ToolStatus {
    let matched = match kind {
        "directory" => path.is_dir(),
        _ => path.is_file(),
    };
    if matched {
        ToolStatus::Installed {
            resolved_path: Some(path.display().to_string()),
        }
    } else {
        ToolStatus::NotInstalled
    }
}

/// Resolve an executable name against `PATH`, the way an installer's
/// lookup works. The resolved path is reported so a reader can see which
/// binary was matched.
fn resolve_command(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}
