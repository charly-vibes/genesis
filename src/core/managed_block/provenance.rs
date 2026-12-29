//! Provenance footer primitives for managed blocks: content hashing,
//! footer rendering, and footer parsing.

use crate::core::digest::{Digest, DigestAlgo, DigestError};

/// Compute the 8-hex-char content hash used in provenance footers.
///
/// The value is FNV-1a 64-bit — not a SHA algorithm — truncated to the first
/// 8 lowercase hex digits. Despite the footer's field name, `sha` is
/// historical and does not denote a SHA algorithm; readers must treat the
/// untagged footer value as 8-digit `fnv1a64` (see [`footer_digest`]). The
/// algorithm is pinned:
///
/// FNV-1a 64-bit over the content's UTF-8 bytes (offset basis
/// `0xcbf29ce484222325`, prime `0x00000100000001b3`), truncated to the first
/// 8 hex digits. The algorithm is deliberately pinned — the previously used
/// `std::hash::DefaultHasher` leaves its output unspecified across rustc
/// releases, so two binaries could disagree on whether a persisted footer
/// had drifted. A golden test keeps the values locked; footers persisted
/// under the old hasher report drift once and are re-stamped by the next
/// inject. Truncated to 8 hex chars — collision-resistant enough for drift
/// detection. If this algorithm ever changes, the footer must carry an
/// algorithm-tagged digest (`algo:hex`, see [`crate::core::digest`]) and readers
/// keep interpreting an untagged `sha` value as 8-digit `fnv1a64`.
pub fn content_sha8(content: &str) -> String {
    bytes_sha8(content.as_bytes())
}

/// Byte-level twin of [`content_sha8`] for non-string content (e.g. the
/// fixture tree snapshotter). Same pinned FNV-1a 64-bit algorithm (not a SHA
/// algorithm; the footer's `sha` field name is historical) — this is the
/// same single hash implementation, not a second one, and it is bound by the
/// same tagging rule on any future algorithm change.
/// THE pinned FNV-1a 64-bit hash (offset basis `0xcbf29ce484222325`, prime
/// `0x00000100000001b3`) over the given bytes: the single algorithm behind
/// every persisted hash in genesis — provenance footers ([`content_sha8`],
/// [`bytes_sha8`]) and feedback `repro_hash` dedup keys. Pinned, unlike the
/// previously used `std::hash::DefaultHasher`, whose output is unspecified
/// across rustc releases; a golden test keeps the values locked.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Compute the 8-hex-char content hash used in provenance footers: the
/// first 8 hex digits of [`fnv1a64`].
pub fn bytes_sha8(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a64(bytes))[..8].to_string()
}

/// Build the opt-in provenance footer line for a managed block.
///
/// The footer is an HTML comment (inert in rendered markdown and ignored by
/// plain-text readers) placed inside the block's markers, after the content.
/// The `sha` field covers only `content` — never the footer line itself — so
/// changing the generator version does not move the hash.
pub fn provenance_footer(
    generator: &str,
    version: &str,
    block_name: &str,
    content: &str,
) -> String {
    format!(
        "<!-- provenance: generator={} version={} source={} sha={} -->",
        generator,
        version,
        block_name,
        content_sha8(content)
    )
}

/// Split the provenance footer off block-internal content.
///
/// Returns `(footer-free body, Some(sha))` when the last line of `inner` is
/// a provenance footer, and `(inner, None)` otherwise. Matches the inject
/// format `{content}\n{footer}` — the separating newline is dropped too, so
/// the body hashes byte-identically to the generator's content. This is the
/// single owner of footer parsing: drift checkers and doctor-style tools
/// read through it instead of keeping private copies.
pub fn split_provenance_footer(inner: &str) -> (&str, Option<&str>) {
    let trimmed = inner.trim_end_matches('\n');
    let last_line = match trimmed.rfind('\n') {
        Some(idx) => &trimmed[idx + 1..],
        None if !trimmed.is_empty() => trimmed,
        None => return (inner, None),
    };
    match parse_footer_sha(last_line) {
        Some(sha) => {
            let cut = trimmed.len() - last_line.len();
            (&trimmed[..cut.saturating_sub(1)], Some(sha))
        }
        None => (inner, None),
    }
}

/// Extract `sha=<value>` from a provenance footer line, if it is one.
///
/// Public counterpart of the footer format built by [`provenance_footer`];
/// returns the `sha` value with any trailing whitespace-separated fields
/// (e.g. a fourth field) excluded. The returned value is the untagged
/// 8-digit `fnv1a64` form — not a SHA hash (the field name is historical).
pub fn parse_footer_sha(line: &str) -> Option<&str> {
    let rest = line
        .strip_prefix("<!-- provenance: ")?
        .strip_suffix(" -->")?;
    let idx = rest.find("sha=")?;
    let sha = &rest[idx + 4..];
    Some(sha.split_whitespace().next().unwrap_or(sha))
}

/// Read an untagged footer `sha` value as a typed [`Digest`].
///
/// The explicit, named conversion that states the algorithm instead of
/// guessing it: the footer's untagged 8-hex value is pinned to FNV-1a 64
/// truncated to 8 digits, so this parses it as `fnv1a64`. Only the 8-digit
/// truncated form is accepted — a 16-digit full `fnv1a64` value returns
/// [`DigestError::BadLength`]. If the footer hash algorithm ever changes,
/// footers will carry `algo:hex` and readers keep interpreting an untagged
/// `sha` value through this function.
pub fn footer_digest(sha: &str) -> Result<Digest, DigestError> {
    if sha.len() != 8 {
        return Err(DigestError::BadLength {
            algo: DigestAlgo::Fnv1a64,
            got: sha.len(),
            expected: "8".to_string(),
        });
    }
    Digest::new(DigestAlgo::Fnv1a64, sha)
}
