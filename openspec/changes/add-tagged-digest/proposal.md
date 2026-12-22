# Proposal: add-tagged-digest

Tracked as `genesis-gfw` in beads.

Findings addressed (Rule-of-5 review of the tagged-JSON investigation,
2026-12-22): `DRAFT-002` (HIGH, verified 0.87), the hash half of `EXCL-001`.
Revised after the Rule-of-5 review of this proposal (2026-12-22): `DRAFT-001`
(the aix footer was missing), `EDGE-004` (`sha1` dropped), `CORR-004`.
Companion bug: `genesis-084` (`repro_hash` uses `DefaultHasher`).

Scope: hash values that cross a process boundary in genesis and in its 14
consumers.

Depends on: nothing. Unblocks: `add-typed-receipt-evidence` (`genesis-nl9j`).

Capability paths: `digest` (new); `managed-block` and `aix` (one added
requirement each).

Version bump: **minor**, a new public module. No existing signature changes.

## Why

Hashes are the most common typed value in the suite, and none of them say
which algorithm made them. That leaves a reader unable to tell whether two
values can be compared:

- genesis `content_sha8` (`src/managed_block/provenance.rs:4-15`) is FNV-1a 64
  truncated to 8 hex, but the footer labels it `sha=` (`provenance.rs:46`).
  Its own doc records a past algorithm switch after which "footers persisted
  under the old hasher report drift once". The old and new values were
  indistinguishable, so the mismatch read as drift.
- `repro_hash` (`src/feedback/context/mod.rs:140`) is documented as sha256
  and computed with `DefaultHasher` (bug `genesis-084`).
- The `llms.txt` / `llm.txt` provenance footer uses the same function under
  the same label: `# provenance: … sha={}` built from `content_sha8`
  (`src/aix/generate/footer.rs:7,14-18`). The two footers share one hash
  function, so they have to share the rule.
- `git::committed_content_hash` (`src/git/query.rs:103`) returns a bare
  object id.
- Consumers use four different forms for the same kind of value:

| Form | Where |
|---|---|
| `"sha256:<hex>"` string prefix | `wai/src/freshness.rs:105`, `kaya/src/adapters/turu.rs:149` |
| bare hex in a field named `sha256` | `whisper/src/distill.rs:20`, `dulce-de-leche/src/manifest.rs:150`, `specodelic/src/skill_pack.rs:134` |
| `digest` | `kaya/src/ledger.rs:413` |
| `hash` | `wai/src/freshness.rs:19` |

The lesson from tagged JSON (DUST, EDN `#inst`/`#uuid`) is that a value should
carry its type when the type matters to the reader. For a hash, the type is
the algorithm. The `algo:hex` string prefix that wai and kaya already emit
carries it in one token. It works in TOML and JSON and needs no wrapping
object.

Boundary rule: two or more tools need it. wai and kaya already emit the
prefixed form, and three more carry untyped sha256 strings.

## What Changes

- New `genesis::digest` module with a `Digest` value:
  - string form `algo:hex`, for example `sha256:9f86…`;
  - algorithm allowlist: `sha256` (64 hex) and `fnv1a64` (16 hex, or 8 for
    the truncated footer form). `sha1` is left out: nothing in the suite
    produces sha1 values (0 hits for `sha1:|Sha1` across the consumers), and
    git object ids, its only source, are out of scope;
  - strict parsing: untagged hex, an algorithm outside the allowlist, a
    wrong length, or uppercase hex is refused, never coerced;
  - serializes as the string form in JSON and TOML.
- `Digest` is a representation only. genesis computes no sha256, so the module
  adds **no new dependency**.
- `managed-block` and `aix` each gain a requirement that names their footer
  hash algorithm and sets the rule for any future algorithm change. Both
  footers hash with `content_sha8`, so neither can change alone. A typed
  accessor turns the footer's untagged `sha` value into a `fnv1a64` `Digest`.
- **Persisted footer bytes are unchanged** (see design.md). Both footers
  keep `sha=<8 hex>`.

### Public API (sketch)

```rust
use genesis::digest::{Digest, DigestAlgo, DigestError};

let d: Digest = "sha256:9f86d0…".parse()?;    // strict
assert_eq!(d.algo(), DigestAlgo::Sha256);
let f = Digest::new(DigestAlgo::Fnv1a64, content_sha8(body))?;
let from_footer = genesis::managed_block::footer_digest(sha)?; // fnv1a64
```

## Capabilities

### New Capabilities

- `digest`: the algorithm-tagged digest value and its parsing rules.

### Modified Capabilities

- `managed-block`: the footer hash algorithm is named, plus the
  forward-compatibility rule for changing it.
- `aix`: the same requirement for the `llms.txt` / `llm.txt` provenance
  footer.

## Impact

- **Affected code**: `src/digest.rs` (new), `src/lib.rs` (module decl),
  `src/managed_block/provenance.rs` (doc + `footer_digest`),
  `src/aix/generate/footer.rs` (doc).
- **Not changed**: `content_sha8`/`bytes_sha8` signatures, footer bytes,
  `git::content_hash` return types (changing those would break callers;
  dont uses the `_with_policy` variants at `dont/src/main.rs:2740`).
- **Downstream adoption** (one ticket per repo, filed at approval): wai
  (`freshness.rs`, `plugin/mod.rs`), kaya (`ledger.rs`, `adapters/turu.rs`,
  `projection/*`), dulce-de-leche (`manifest.rs`, `installer/method.rs`),
  whisper (`distill.rs`), specodelic (`skill_pack.rs`). Each repo decides
  whether its persisted bare-hex fields migrate or are only parsed into
  `Digest` at the boundary.
