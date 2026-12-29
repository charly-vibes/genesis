//! Feature capabilities: independently consumable, governed by the
//! crystal/fluid boundary — a feature may use `crate::core::*` and its own
//! subtree, never another feature.

pub mod aix;
pub mod cli;
pub mod conformance;
pub mod git_hooks;
pub mod guide;
pub mod scaffold;
pub mod status;

#[cfg(feature = "update-check")]
pub mod update_check;
