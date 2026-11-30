//! Scanning a project for the tools the manifest declares, by probing
//! each detector's marker on disk.

use super::{DetectedTool, DetectorDef, ToolEntry};
use std::io::Write;
use std::path::Path;

/// Scan a project root for all genesis-based tools defined in the manifest.
///
/// Returns an empty vec if the manifest doesn't exist (no error — it's
/// normal for projects that don't use genesis tools yet).
pub fn scan(project_root: &Path) -> Vec<DetectedTool> {
    let Some(manifest) = super::read_manifest(project_root) else {
        return Vec::new();
    };
    manifest
        .tools
        .iter()
        .map(|(name, entry)| detect_tool(project_root, name, entry))
        .collect()
}

/// Probe one manifest entry: does its detector's marker exist on disk?
fn detect_tool(project_root: &Path, name: &str, entry: &ToolEntry) -> DetectedTool {
    DetectedTool {
        name: name.to_string(),
        description: entry.description.clone(),
        detected: marker_exists(project_root, name, &entry.detector),
    }
}

/// Does the detector's marker exist, given a non-empty relative path?
///
/// An empty path never matches; an unknown detector type logs a note and
/// reports `false` so tools degrade gracefully instead of erroring.
fn marker_exists(project_root: &Path, name: &str, detector: &DetectorDef) -> bool {
    if detector.path.is_empty() {
        return false;
    }
    let marker_path = project_root.join(&detector.path);
    match detector.detector_type.as_str() {
        "directory" => marker_path.is_dir(),
        "file" => marker_path.is_file(),
        other => {
            log_unknown_detector(other, name);
            false
        }
    }
}

/// Note an unknown detector type on stderr; best-effort, never fatal.
fn log_unknown_detector(detector_type: &str, tool_name: &str) {
    let _ = writeln!(
        std::io::stderr(),
        "genesis: unknown detector type '{}' for tool '{}' (expected 'directory' or 'file')",
        detector_type,
        tool_name,
    );
}
