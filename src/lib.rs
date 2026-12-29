//! genesis-vibes — shared crate for cross-cutting CLI/AIX/self-healing infrastructure.
//!
//! Modules, each extracted only when >=2 tools need it:
//!
//! - `aix`           — AIX artifact generation (port from wai)
//! - `artifact_contract` — per-tool artifact contracts: consumes/produces/derived_from (new)
//! - `cli`           — CLI helpers (completions, version-json pre-parse)
//! - `config`        — shared config management
//! - `conformance`   — fleet-wide envelope output-contract kit (new)
//! - `discovery`     — tool discovery via `.genesis/tools.toml` manifest (new)
//! - `doctor`        — diagnostic framework with auto-fix support (new)
//! - `envelope`      — structured CLI output envelope (port from dont)
//! - `feedback`      — agent issue reporting (new)
//! - `fixture`       — test scratch environments and runners (new)
//! - `fs`            — atomic file replacement and JSON helpers (new)
//! - `git`           — read-only git plumbing, subprocess-only (new)
//! - `git_hooks`     — shared git hook primitives (ports from pretender/wai/espectacular)
//! - `guide`         — CLI scaffold for building guiding tools (new)
//! - `managed_block` — managed block injector (port from wai/dont/espectacular)
//! - `scaffold`      — init scaffolding for standardized setup (new)
//! - `status`        — cross-tool status/prime dashboard (new)
//! - `suggestions`   — self-healing error suggestions (port from wai)
//! - `suite_linter`  — suite-wide config lint checks (new)
//! - `update_check`  — crates.io update notifications (feature `update-check`, new)

// Crystal/fluid layout: shared substrate under [`crate::core`], governed
// feature capabilities under [`crate::features`] (pretender `[[boundaries]]`:
// features may use core and their own subtree, never each other).
pub mod core;
pub mod features;

// Root re-exports preserve the pre-split public paths — suite consumers
// keep writing `genesis::envelope`, `genesis::doctor::Diagnosis`, etc.
pub use crate::core::{
    artifact_contract, config, digest, discovery, doctor, envelope, evals, feedback, fixture, fs,
    git, managed_block, suggestions, suite_linter,
};
#[cfg(feature = "update-check")]
pub use crate::features::update_check;
pub use crate::features::{aix, cli, conformance, git_hooks, guide, scaffold, status};
