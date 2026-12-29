//! Skill-directory discovery: which locations hold installed stubs, per
//! scope — probing existing agent directories, never creating them.

use std::path::{Path, PathBuf};

/// Which skill locations discovery probes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Machine scope: per-agent skill directories under the home directory.
    Machine,
    /// Project scope: `<root>/.agents/skills`; created only when an install
    /// writes there, never by discovery.
    Project,
}

/// The known agent config-directory names probed in machine scope
/// (design D4: an explicit, auditable list; unknown agents use the shared
/// fallback).
pub const AGENT_DIRS: &[&str] = &[
    ".claude",
    ".codex",
    ".copilot",
    ".cursor",
    ".gemini",
    ".opencode",
    ".pi",
];

/// Discover skill directories for `scope`.
///
/// Machine scope returns each known agent's `skills` directory
/// (`<home>/<agent>/skills`) for agents whose config directory exists —
/// only existing ones, never created. When none exists, returns the shared
/// fallback `<home>/.agents/skills`. Project scope returns
/// `<root>/.agents/skills` without probing or creating anything.
pub fn discover(project_root: Option<&Path>, home: &Path, scope: Scope) -> Vec<PathBuf> {
    match scope {
        Scope::Project => project_skills(project_root, home),
        Scope::Machine => machine_skills(home),
    }
}

/// Project-scope result: `<root>/.agents/skills`, with `home` standing in
/// when no project root is known.
fn project_skills(project_root: Option<&Path>, home: &Path) -> Vec<PathBuf> {
    let root = project_root.unwrap_or(home);
    vec![root.join(".agents").join("skills")]
}

/// Machine-scope result: the `skills` directory of every known agent whose
/// config directory exists, or the shared fallback `<home>/.agents/skills`
/// when none does. Never creates anything.
fn machine_skills(home: &Path) -> Vec<PathBuf> {
    let found: Vec<PathBuf> = AGENT_DIRS
        .iter()
        .map(|dir| home.join(dir))
        .filter(|dir| dir.is_dir())
        .map(|dir| dir.join("skills"))
        .collect();
    if found.is_empty() {
        vec![home.join(".agents").join("skills")]
    } else {
        found
    }
}
