//! Reading and parsing the manifest, with tool-labeled errors for
//! malformed contract entries.

use super::Manifest;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Read the manifest file from a project root.
///
/// Returns `None` if the file doesn't exist or can't be parsed.
pub fn read_manifest(project_root: &Path) -> Option<Manifest> {
    let path = project_root.join(super::MANIFEST_FILENAME);
    if !path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(path).ok()?;
    parse_manifest(&content).ok()
}

/// Read the manifest file from a project root, surfacing parse errors.
///
/// Returns `Ok(None)` when the manifest doesn't exist; a malformed
/// manifest (including a malformed contract entry) is a labeled error
/// naming the tool and the entry.
pub fn read_manifest_checked(project_root: &Path) -> Result<Option<Manifest>, String> {
    let path = project_root.join(super::MANIFEST_FILENAME);
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {e}", super::MANIFEST_FILENAME))?;
    parse_manifest(&content).map(Some)
}

/// Parse manifest text, with labeled errors for malformed tool entries.
///
/// Contract entries are validated per tool, so a malformed artifact is a
/// labeled error naming the tool and the entry (e.g.
/// `tools.wai.contract.produces[0]: …`), not a bare deserializer message.
pub fn parse_manifest(content: &str) -> Result<Manifest, String> {
    toml::from_str::<Manifest>(content).map_err(|e| {
        label_contract_error(content).unwrap_or_else(|| format!("invalid manifest: {e}"))
    })
}

/// The expected shape, quoted in labeled errors.
const EXPECTED: &str = "expected `{ path = \"…\" }` or `{ symbol = \"…\" }`";

/// The manifest's tolerant re-parse shape: contract artifact entries are
/// opaque values, so their shape can be inspected for a labeled error.
#[derive(Deserialize)]
struct TolerantManifest {
    #[serde(default)]
    tools: BTreeMap<String, TolerantEntry>,
}

#[derive(Deserialize)]
struct TolerantEntry {
    #[serde(default)]
    contract: Option<TolerantContract>,
}

#[derive(Deserialize)]
struct TolerantContract {
    #[serde(default)]
    consumes: Vec<toml::Value>,
    #[serde(default)]
    produces: Vec<toml::Value>,
    #[serde(default)]
    derived_from: Vec<toml::Value>,
}

/// Re-parse manifest text with a tolerant shape to produce a labeled
/// error for a malformed contract entry, naming the tool and the entry.
fn label_contract_error(content: &str) -> Option<String> {
    let manifest: TolerantManifest = toml::from_str(content).ok()?;
    manifest
        .tools
        .iter()
        .find_map(|(name, entry)| contract_error(name, entry))
}

/// The labeled error for `name`'s malformed contract entries, if any.
fn contract_error(name: &str, entry: &TolerantEntry) -> Option<String> {
    let contract = entry.contract.as_ref()?;
    let lists = [
        ("consumes", &contract.consumes),
        ("produces", &contract.produces),
        ("derived_from", &contract.derived_from),
    ];
    for (list, values) in lists {
        if let Some((i, value)) = malformed_in(values) {
            return Some(format!(
                "tools.{name}.contract.{list}[{i}]: malformed artifact entry {value} — {EXPECTED}"
            ));
        }
    }
    None
}

/// The first malformed entry in one contract list, with its index.
fn malformed_in(values: &[toml::Value]) -> Option<(usize, &toml::Value)> {
    values
        .iter()
        .enumerate()
        .find(|&(_, value)| !well_formed_entry(value))
}

/// Whether one artifact entry is a well-formed `{ path = "…" }` or
/// `{ symbol = "…" }` table.
fn well_formed_entry(value: &toml::Value) -> bool {
    value
        .as_table()
        .is_some_and(|t| single_text_key(t).is_some())
}

/// The one text-valued key of an artifact entry, if the entry is
/// well-formed (exactly one of `path`/`symbol`, non-empty string).
fn single_text_key(table: &toml::Table) -> Option<String> {
    let path = table.get("path").and_then(toml::Value::as_str);
    let symbol = table.get("symbol").and_then(toml::Value::as_str);
    match (path, symbol) {
        (Some(p), None) if !p.is_empty() && table.len() == 1 => Some(p.to_string()),
        (None, Some(s)) if !s.is_empty() && table.len() == 1 => Some(s.to_string()),
        _ => None,
    }
}
