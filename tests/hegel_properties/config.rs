//! P3b: config roundtrip is total for populated configs.

use super::TestUnwrap;

use genesis::config::ConfigFile;
use hegel::TestCase;
use hegel::generators as gs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Consumer-shaped config: `path()` joins `repo_root` (as every current
/// consumer does defensively), fields skip when unset.
#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
struct PopulatedConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retries: Option<u32>,
}

impl PopulatedConfig {
    fn join(repo_root: &Path) -> PathBuf {
        repo_root.join("tool.toml")
    }
}

impl ConfigFile for PopulatedConfig {
    fn path(repo_root: &Path) -> PathBuf {
        Self::join(repo_root)
    }
}

/// Property `config-file-round-trip-is-total` (GREEN, P3b): any populated
/// config survives write→read with value equality, and write→read→write is
/// byte-stable.
#[hegel::test(test_cases = 100)]
fn populated_config_roundtrips_by_value_and_bytes(tc: TestCase) {
    let name: String = tc.draw(gs::from_regex("[a-z][a-z0-9_]{0,15}"));
    let retries: Option<u32> = tc.draw(gs::optional(gs::integers::<u32>().max_value(1000)));
    let cfg = PopulatedConfig {
        name: Some(name),
        retries,
    };
    // Regression scope: populated configs only. The all-default case is the
    // RED behavior reported separately (empty-config write/read rejection).
    assert!(
        cfg.name.is_some() || cfg.retries.is_some(),
        "fixture must be populated"
    );

    let dir = tempfile::tempdir().require("tempdir");
    assert_roundtrip_stable(dir.path(), &cfg);
}

/// Write→read→write on `root`: value equality and byte stability.
fn assert_roundtrip_stable(root: &Path, cfg: &PopulatedConfig) {
    cfg.write(root).require("write populated config");
    let read_back = PopulatedConfig::read(root).require("read written config back");
    assert_eq!(cfg, &read_back, "value lost across write→read");

    let file = PopulatedConfig::join(root);
    let bytes1 = std::fs::read_to_string(&file).require("read config bytes (1st write)");
    read_back.write(root).require("rewrite config");
    let bytes2 = std::fs::read_to_string(&file).require("read config bytes (2nd write)");
    assert_eq!(bytes1, bytes2, "write→read→write not byte-stable");
    assert!(
        !bytes1.trim().is_empty(),
        "populated config wrote an empty file"
    );
}
