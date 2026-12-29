//! Agent stubs: small ownership-stamped markdown pointers to full guides.
//!
//! ## The content-in-binary model
//!
//! A tool's full guide lives inside the tool binary and is printed by a
//! command (e.g. `wai agents-doc`) — it can never go stale on disk. What
//! disk holds instead is a **stub**: a few lines of prose naming that
//! command, plus an ownership stamp frontmatter recording who installed
//! the file and which guide content it points at (by sha256).
//!
//! ## Ownership
//!
//! Every write records the installer identity
//! ([`InstallIdentity`]). [`install`] refuses to replace a same-named file
//! the caller does not own unless `force` is set; [`remove`] deletes only
//! files whose stamp names the caller. Foreign files are reported, never
//! touched.
//!
//! ## Currency
//!
//! [`status`] compares each installed stub's stamped content sha against a
//! caller-supplied expected sha and reports `missing` / `current` / `stale`
//! / `foreign` per path. This module never fetches or runs a tool — callers
//! own content and supply the hashes (design D3).
//!
//! ## Determinism
//!
//! Rendering is deterministic: identical inputs produce byte-identical
//! output, with no timestamps by default — the same rule the provenance
//! footer follows (design D2), so currency comparisons never see cosmetic
//! drift.
//!
//! All operations return structured results and print nothing; binaries
//! render them (design D5). File writes go through [`crate::core::fs::atomic_write`]
//! (stage → flush → rename), so a stub appears whole or not at all.

mod discovery;
mod format;
mod install;
mod remove;
mod status;

pub use discovery::{AGENT_DIRS, Scope, discover};
pub use format::{
    ForeignReason, InstallIdentity, Stamp, StubError, StubParams, parse_stamp, render_stub,
};
pub use install::{InstallOutcome, install};
pub use remove::{RemoveOutcome, remove};
pub use status::{StatusCheck, StatusOutcome, StatusVerdict, status, status_checks};
