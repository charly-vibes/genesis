//! Permanent Hegel property tests (bd genesis-otx).
//!
//! Implements the GREEN-holding properties from the approved catalog
//! (`antithesis/scratchbook/property-catalog.md`, research ticket genesis-azy)
//! as permanent regression properties, split per domain:
//!
//! - `envelope`: `error-envelope-exposes-its-fix` (P1a constructor→reader
//!   path, P1c faithful zero-command report) — `src/core/envelope.rs` /
//!   `src/envelope/outcome.rs`.
//! - `managed_block`: `managed-block-markers-stay-unique-and-idempotent`,
//!   GREEN subset (P2a: clean-file idempotency) — `src/core/managed_block.rs`.
//! - `config`: `config-file-round-trip-is-total`, GREEN subset (P3b:
//!   populated configs roundtrip by value and stay byte-stable) —
//!   `src/config/`.
//! - `manifest`: `manifest-registry-converges-byte-deterministic`, GREEN
//!   subset (P4a: register/unregister convergence) — `src/discovery.rs`.
//!
//! The RED-predicted behaviors (deserialize bypass of Invariant 3.2.5,
//! all-default-config write/read rejection, `repo_root` cwd leak,
//! managed-block quoted-marker/splice modes, manifest byte determinism) are
//! intentionally NOT encoded here; they need bug tickets, not failing tests.

mod config;
mod envelope;
mod manifest;
mod managed_block;

/// Contextful unwrap for these property tests.
///
/// Mirrors `crate::testutil`; that module is crate-private, so integration
/// tests redeclare it.
pub(super) trait TestUnwrap: Sized {
    type Output;

    /// Unwrap with context; panics with `why` plus the error/None detail.
    #[track_caller]
    fn require(self, why: &str) -> Self::Output;
}

impl<T, E: std::fmt::Debug> TestUnwrap for Result<T, E> {
    type Output = T;

    #[track_caller]
    fn require(self, why: &str) -> T {
        match self {
            Ok(value) => value,
            Err(err) => panic!("{why}: {err:?}"),
        }
    }
}

impl<T> TestUnwrap for Option<T> {
    type Output = T;

    #[track_caller]
    fn require(self, why: &str) -> T {
        match self {
            Some(value) => value,
            None => panic!("{why}: unexpectedly None"),
        }
    }
}
