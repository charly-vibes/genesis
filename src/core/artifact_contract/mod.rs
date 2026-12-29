//! Artifact contracts — one declaration per tool of which artifacts it
//! reads, which it writes, and what its outputs are derived from.
//!
//! - [`ArtifactContract`] trait — the in-code declaration surface; every
//!   method returns static data and defaults to empty.
//! - [`DeclaredArtifact`] — a literal path or a symbolic name; the two
//!   are never coerced into each other, so comparing like with like is
//!   enforced at the type level.
//! - [`ContractDef`] — the manifest-side representation (rides
//!   `.genesis/tools.toml` via `discovery`).
//! - Pure check functions ([`check_all`], [`check_contract`],
//!   [`dangling_consumer_findings`]) that answer "who produces this",
//!   "who consumes it", and "what makes it stale" from declarations
//!   alone, with no filesystem probing.
//!
//! Boundary rule: declaration and linting live here; enforcement belongs
//! to the orchestrator that has the fleet in front of it.

mod checks;
mod cycle;
mod declared;
mod def;
mod wiring;

pub use checks::{check_all, check_contract, dangling_consumer_findings};
pub use declared::DeclaredArtifact;
pub use def::{ArtifactContract, ContractDef, ContractView};
pub use wiring::{ContractLint, DanglingConsumer};

/// Message prefix for each finding kind; the message names the tools and
/// artifacts involved.
const NO_CONTRACT: &str = "no-contract";
const DUPLICATE_PRODUCER: &str = "duplicate-producer";
const DANGLING_CONSUMER: &str = "dangling-consumer";
const STALE_CONTRACT: &str = "stale-contract";
const DERIVATION_CYCLE: &str = "derivation-cycle";
