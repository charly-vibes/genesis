//! Shared substrate: primitives and frameworks any module may use.
//!
//! Everything here is deliberately ungoverned by the crystal/fluid
//! boundary (`[[boundaries]]` in `pretender.toml`): features compose this
//! layer, this layer never composes features.

pub mod artifact_contract;
pub mod config;
pub mod digest;
pub mod discovery;
pub mod doctor;
pub mod envelope;
pub mod evals;
pub mod feedback;
pub mod fixture;
pub mod fs;
pub mod git;
pub mod managed_block;
pub mod suggestions;
pub mod suite_linter;

#[cfg(test)]
pub(crate) mod testutil;
