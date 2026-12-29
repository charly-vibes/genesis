//! Algorithm-tagged digest values: the `algo:hex` string form, strict
//! parsing, and serde as that string (add-tagged-digest).
//!
//! A hash that crosses a process boundary should say which algorithm made
//! it, so a reader can tell whether two values are comparable. This module
//! is a representation only — genesis computes no digest here and adds no
//! new dependency. Parsing is fail-closed: an input whose algorithm cannot
//! be determined, or whose digits do not fit the named algorithm, is
//! refused, never guessed or normalized.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The digest algorithms genesis recognizes, and their accepted lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DigestAlgo {
    /// SHA-256, exactly 64 lowercase hex digits.
    Sha256,
    /// FNV-1a 64-bit: 16 hex digits, or 8 for the truncated footer form.
    Fnv1a64,
}

impl DigestAlgo {
    /// The lowercase algorithm name used in the `algo:hex` string form.
    pub fn name(self) -> &'static str {
        match self {
            DigestAlgo::Sha256 => "sha256",
            DigestAlgo::Fnv1a64 => "fnv1a64",
        }
    }

    /// Accepted hex-digit lengths for this algorithm, longest first.
    fn accepted_lengths(self) -> &'static [usize] {
        match self {
            DigestAlgo::Sha256 => &[64],
            DigestAlgo::Fnv1a64 => &[16, 8],
        }
    }
}

impl fmt::Display for DigestAlgo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A digest value: which algorithm produced it and its lowercase hex digits.
///
/// Equality includes both algorithm and digits, so a truncated `fnv1a64`
/// digest never equals the full digest sharing its prefix. Serialized as the
/// single string `algo:hex` in JSON and TOML.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Digest {
    algo: DigestAlgo,
    hex: String,
}

/// Why a digest string was refused. Messages name the expected `algo:hex`
/// form so the fix is visible at the producer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DigestError {
    /// The input carried no `algo:` prefix. Untagged hex is never accepted —
    /// use an explicit, named constructor (e.g. `footer_digest`) instead.
    #[error("untagged digest: expected the algo:hex form (e.g. sha256:<64 hex>), got {0:?}")]
    Untagged(String),
    /// The algorithm name before `:` is outside the allowlist.
    #[error(
        "unknown digest algorithm {algo:?}: allowed algorithms are sha256 and fnv1a64 (algo:hex)"
    )]
    UnknownAlgo { algo: String },
    /// The hex digits do not fit the named algorithm's accepted lengths.
    #[error("bad length for {algo} digest: got {got} hex digits, expected {expected} (algo:hex)")]
    BadLength {
        algo: DigestAlgo,
        got: usize,
        expected: String,
    },
    /// Uppercase or non-hex digits are refused, never lowercased.
    #[error("digest digits must be lowercase hex: got {0:?}")]
    NotLowercaseHex(String),
}

impl Digest {
    /// Build a digest from an algorithm and lowercase hex digits, validating
    /// the length and digit set for `algo`.
    pub fn new(algo: DigestAlgo, hex: &str) -> Result<Self, DigestError> {
        validate(algo, hex)?;
        Ok(Digest {
            algo,
            hex: hex.to_string(),
        })
    }

    /// The algorithm that produced this digest.
    pub fn algo(&self) -> DigestAlgo {
        self.algo
    }

    /// The lowercase hex digits (without the `algo:` prefix).
    pub fn hex(&self) -> &str {
        &self.hex
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.algo, self.hex)
    }
}

impl FromStr for Digest {
    type Err = DigestError;

    /// Strict parse of the `algo:hex` string form. Refuses untagged hex,
    /// algorithms outside the allowlist, wrong lengths, and any digit that
    /// is not lowercase hex.
    fn from_str(s: &str) -> Result<Self, DigestError> {
        let (algo, hex) = s
            .split_once(':')
            .ok_or_else(|| DigestError::Untagged(s.to_string()))?;
        let algo = match algo {
            "sha256" => DigestAlgo::Sha256,
            "fnv1a64" => DigestAlgo::Fnv1a64,
            other => {
                return Err(DigestError::UnknownAlgo {
                    algo: other.to_string(),
                });
            }
        };
        validate(algo, hex)?;
        Ok(Digest {
            algo,
            hex: hex.to_string(),
        })
    }
}

impl Serialize for Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// Check `hex` against `algo`: lowercase hex only, length in the accepted set.
fn validate(algo: DigestAlgo, hex: &str) -> Result<(), DigestError> {
    let is_lower_hex = hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !is_lower_hex {
        return Err(DigestError::NotLowercaseHex(hex.to_string()));
    }
    let lengths = algo.accepted_lengths();
    if !lengths.contains(&hex.len()) {
        let expected = lengths
            .iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join(" or ");
        return Err(DigestError::BadLength {
            algo,
            got: hex.len(),
            expected,
        });
    }
    Ok(())
}
