//! Artifact contract tests (`add-artifact-contracts`).
//!
//! Covers the trait (1.1), manifest integration (2.1/2.3), version stamp
//! and staleness (2b.1), and the two checks (3.1). Manifest scenarios are
//! hermetic: they parse manifest text and feed `ContractView`s to the pure
//! check functions; only the `register_with_contract` roundtrip touches a
//! scratch directory.
//!
//! Shared fixtures and helpers live here; each submodule covers one
//! behavior group and is listed in its module docs.

use genesis::artifact_contract::{ArtifactContract, ContractView, DeclaredArtifact};
use genesis::discovery::parse_manifest;
use std::path::PathBuf;
use std::sync::LazyLock;

mod check_tests;
mod cycle_tests;
mod manifest_parse;
mod register_tests;
mod staleness_tests;
mod trait_tests;
mod views_tests;
mod wiring_tests;

/// Declares nothing: valid, and reported as `no-contract`.
struct Empty;

impl ArtifactContract for Empty {}

/// Declares all three, verbatim.
struct Full;

impl ArtifactContract for Full {
    fn consumes(&self) -> &[DeclaredArtifact] {
        static D: LazyLock<[DeclaredArtifact; 1]> =
            LazyLock::new(|| [DeclaredArtifact::Symbol("agents-md".into())]);
        &*D
    }
    fn produces(&self) -> &[DeclaredArtifact] {
        static D: LazyLock<[DeclaredArtifact; 2]> = LazyLock::new(|| {
            [
                DeclaredArtifact::Path("AGENTS.md".into()),
                DeclaredArtifact::Symbol("export-md".into()),
            ]
        });
        &*D
    }
    fn derived_from(&self) -> &[DeclaredArtifact] {
        static D: LazyLock<[DeclaredArtifact; 1]> =
            LazyLock::new(|| [DeclaredArtifact::Path("notes/todo.md".into())]);
        &*D
    }
}

/// A two-tool manifest covering versions, produces/consumes, and
/// `derived_from` (wai produces `AGENTS.md` from `plan.json`; dont
/// produces the `export-md` symbol derived from `AGENTS.md`).
fn manifest_text() -> String {
    r#"
[tools.wai]
description = "workflow manager"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "AGENTS.md" }], consumes = [{ path = "plan.json" }] }

[tools.dont]
description = "decision-logged conventions"
version = "1.2.0"
contract = { version = "1.2.0", produces = [{ symbol = "export-md" }], derived_from = [{ path = "AGENTS.md" }] }
"#
    .to_string()
}

/// Parse manifest text into the `(tool, contract)` views the pure check
/// functions take.
fn views_from(text: &str) -> Vec<ContractView> {
    parse_manifest(text).unwrap().contract_views()
}

/// A fresh scratch directory for the filesystem roundtrips.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("genesis-ac-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
