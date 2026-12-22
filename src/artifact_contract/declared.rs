//! [`DeclaredArtifact`] — a literal path or a symbolic name, with its
//! TOML shape (`{ path = "…" }` or `{ symbol = "…" }`).

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// One declared artifact: a literal repo-relative path or a symbolic
/// name for prose artifacts without one canonical path per repo
/// (managed blocks, generated docs, exports).
///
/// The two forms are distinct variants, so a symbol and a path carrying
/// the same text never compare equal — equivalence between a declared
/// symbol and a resolved path is decided by the orchestrator, not here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredArtifact {
    /// A repo-relative path (e.g. `AGENTS.md`, `.wai/config.toml`).
    Path(String),
    /// A symbolic name (e.g. `agents-md`, `export-md`).
    Symbol(String),
}

impl DeclaredArtifact {
    /// Identity key used for comparisons and graph nodes: paths and
    /// symbols never share a key, whatever their text.
    pub fn key(&self) -> String {
        match self {
            DeclaredArtifact::Path(p) => format!("path:{p}"),
            DeclaredArtifact::Symbol(s) => format!("symbol:{s}"),
        }
    }
}

impl fmt::Display for DeclaredArtifact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeclaredArtifact::Path(p) => write!(f, "{p}"),
            DeclaredArtifact::Symbol(s) => write!(f, "symbol:{s}"),
        }
    }
}

// TOML shape: `{ path = "…" }` or `{ symbol = "…" }` — a table with
// exactly one key, so the manifest stays labelable and self-describing.
impl Serialize for DeclaredArtifact {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let (field, value) = match self {
            DeclaredArtifact::Path(p) => ("path", p.as_str()),
            DeclaredArtifact::Symbol(s_) => ("symbol", s_.as_str()),
        };
        let mut s = serializer.serialize_struct("DeclaredArtifact", 1)?;
        s.serialize_field(field, value)?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for DeclaredArtifact {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ArtifactVisitor)
    }
}

struct ArtifactVisitor;

impl<'de> Visitor<'de> for ArtifactVisitor {
    type Value = DeclaredArtifact;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an artifact entry: `{ path = \"…\" }` or `{ symbol = \"…\" }`")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut parts: (Option<String>, Option<String>) = (None, None);
        while let Some(key) = map.next_key::<String>()? {
            take_key(&mut parts, &mut map, &key)?;
        }
        let (path, symbol) = parts;
        declared_from_parts(path, symbol).map_err(serde::de::Error::custom)
    }
}

/// Consume one map key into `parts`, rejecting unknown or repeated keys.
fn take_key<'de, A: MapAccess<'de>>(
    parts: &mut (Option<String>, Option<String>),
    map: &mut A,
    key: &str,
) -> Result<(), A::Error> {
    match key {
        "path" => take_part(&mut parts.0, map, "path"),
        "symbol" => take_part(&mut parts.1, map, "symbol"),
        _ => Err(serde::de::Error::custom(format!(
            "unknown key `{key}` in artifact entry — expected \
             `{{ path = \"…\" }}` or `{{ symbol = \"…\" }}`"
        ))),
    }
}

/// Read one string value into `slot`, rejecting a repeated key.
fn take_part<'de, A: MapAccess<'de>>(
    slot: &mut Option<String>,
    map: &mut A,
    name: &str,
) -> Result<(), A::Error> {
    if slot.is_some() {
        return Err(serde::de::Error::custom(format!(
            "repeated key `{name}` in artifact entry"
        )));
    }
    *slot = Some(map.next_value()?);
    Ok(())
}

/// Assemble a [`DeclaredArtifact`] from optional path/symbol parts.
///
/// Malformed shapes (both keys, neither, or empty text) are an error.
fn declared_from_parts(
    path: Option<String>,
    symbol: Option<String>,
) -> Result<DeclaredArtifact, String> {
    match (path, symbol) {
        (Some(p), None) if !p.is_empty() => Ok(DeclaredArtifact::Path(p)),
        (None, Some(s)) if !s.is_empty() => Ok(DeclaredArtifact::Symbol(s)),
        (Some(_), Some(_)) => {
            Err("artifact entry must set exactly one of 'path' or 'symbol'".into())
        }
        (None, None) => Err("artifact entry must set exactly one of 'path' or 'symbol'".into()),
        _ => Err("artifact entry path/symbol must be a non-empty string".into()),
    }
}
