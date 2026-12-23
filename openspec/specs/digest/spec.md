# digest Specification

## Purpose
Hash values that cross a process boundary must say which algorithm produced
them, so a reader can tell whether two values are comparable. This capability
defines `Digest`, an algorithm-tagged digest (`algo:hex`) with an allowlist of
algorithms (`sha256`, `fnv1a64`), refusal of untagged or malformed input, and a
truncated `fnv1a64` form for short footers. It replaces untagged hashes (such
as the `sha=` provenance footer, which was FNV-1a 64 mislabeled) so an
algorithm switch can no longer read as drift.

## Requirements

### Requirement: Algorithm-tagged digest value

genesis SHALL provide a `Digest` value whose string form is `algo:hex`, where
`algo` names the algorithm that produced the lowercase hexadecimal `hex`. The
algorithm SHALL be one of an allowlist: `sha256` (64 hex digits) and
`fnv1a64` (16 hex digits, or 8 for the truncated form).

#### Scenario: a tagged digest round-trips

- **WHEN** `sha256:` followed by 64 lowercase hex digits is parsed and
  printed
- **THEN** the printed form SHALL equal the input
- **AND** the parsed value SHALL report the `sha256` algorithm

#### Scenario: a digest serializes as its string form

- **WHEN** a `Digest` is serialized to JSON or TOML
- **THEN** it SHALL be written as the single string `algo:hex`
- **AND** deserializing that string SHALL yield an equal `Digest`

### Requirement: Strict digest parsing

Parsing SHALL refuse any input whose algorithm cannot be determined or whose
digits do not fit the named algorithm. It SHALL NOT guess an algorithm or
normalize the digits.

#### Scenario: untagged hex is refused

- **WHEN** a bare hexadecimal string with no `algo:` prefix is parsed
- **THEN** parsing SHALL fail with an error naming the expected `algo:hex`
  form

#### Scenario: an unknown algorithm is refused

- **WHEN** `md5:` or `sha1:` followed by hex digits is parsed
- **THEN** parsing SHALL fail with an error naming the allowed algorithms

#### Scenario: a wrong length is refused

- **WHEN** `sha256:` followed by 40 hex digits is parsed
- **THEN** parsing SHALL fail with an error naming the expected length

#### Scenario: uppercase digits are refused

- **WHEN** `sha256:` followed by 64 uppercase hex digits is parsed
- **THEN** parsing SHALL fail
- **AND** SHALL NOT return a lowercased value

### Requirement: Digest equality includes the algorithm and length

Two digests SHALL be equal only when their algorithms and digits are both
equal.

#### Scenario: a truncated digest never equals the full one

- **WHEN** an 8-digit `fnv1a64` digest is compared with the 16-digit
  `fnv1a64` digest whose first 8 digits match
- **THEN** they SHALL NOT be equal
