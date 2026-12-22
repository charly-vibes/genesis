# Proposal: add-typed-receipt-evidence

Tracked as `genesis-nl9j` in beads. Design input for `genesis-3ps`
(receipt check in downstream CI).

Findings addressed (Rule-of-5 review of the tagged-JSON investigation,
2026-12-22): `DRAFT-001` (HIGH, verified 0.79, review required), `EDGE-003`.
Revised after the Rule-of-5 review of this proposal (2026-12-22): `CORR-001`
(strictness vs. lenient readers), `EDGE-002` (no exit code on timeout),
`EDGE-003` (path rule), `CORR-002`, `CORR-003`, `CLAR-002`.

Depends on: `add-tagged-digest` (`genesis-gfw`), because file evidence
carries an optional `Digest`.

Capability path: `envelope` (one modified and one added requirement).

Version bump: **minor, breaking** for the `ReceiptMeta.evidence` field type
(see Impact).

## Why

`ReceiptMeta.evidence: Option<String>` (`src/envelope/receipt.rs`) is
documented as an "optional verifiable statement of the user-visible edge
('file X exists at path Y') — not free-form narrative". A string cannot be
verified mechanically, so the field promises something its type cannot
deliver.

The suite already pays for that gap. dulce-de-leche reads free-text close
reasons and uses regexes to sort them into evidence channels after the fact
(`dulce-de-leche/src/gates/close_evidence/classify.rs:62-71`: `CommitSha`,
`VerifiedCommand`, `Disposition`, `TypedRationale`). Evidence that is typed
when it is emitted needs no classifier.

Timing: no consumer sets receipts today (0 hits for
`with_receipt|ReceiptMeta` across the 14 consumers), so the field can be
typed before anyone depends on the string form.

## What Changes

- `ReceiptMeta.evidence` becomes `Option<ReceiptEvidence>`, a closed enum
  serialized as a single-key tag (the same shape as `DeclaredArtifact`):

| Variant | JSON | Derived from |
|---|---|---|
| `File` | `{"file": {"path": "AGENTS.md", "digest": "sha256:…"}}` (`digest` optional) | the field's own doc example |
| `Commit` | `{"commit": {"rev": "0f2fd34"}}` | dulce `CommitSha` |
| `Command` | `{"command": {"line": "wai sync", "exit_code": 0}}` (`exit_code` optional) | dulce `VerifiedCommand` |

- `exit_code` is optional because a run that ends in `Timeout` or
  `Cancelled` may be killed before it exits. The receipt's
  `terminal_outcome` says why it is missing.
- `file.path` is either absolute or relative to the repository root. A
  relative path must not contain `..`, so it can't point outside the root it
  claims to be relative to. Absolute paths stay allowed because tools write
  outside the repository (state and log directories).
- dulce's `Disposition` and `TypedRationale` are left out on purpose. They
  describe why a ticket was closed, not what a command run changed.

### Strictness and the lenient-reader rule

`harden-declared-artifact` documents "lenient readers for envelopes, strict
parsing for tags and manifests". The two sides apply here as follows:

- **genesis's own type is strict.** Deserializing `ReceiptEvidence` refuses
  an unknown variant, a second key, or an unknown field, so a tool cannot
  build or round-trip evidence the vocabulary doesn't define. The variant
  set is closed: adding a variant is a change to the genesis type and ships
  in a genesis minor release.
- **The suite's reader stays lenient.** `parse_envelope` works on
  `serde_json::Value` and never decodes the receipt. An envelope carrying a
  variant the reader's genesis doesn't know still parses, and its `ok`,
  error code and hints are still read. A scenario pins this. No consumer
  deserializes a typed `Envelope<T>` today (0 hits), so no reader breaks
  when a variant is added.

## Capabilities

### Modified Capabilities

- `envelope`: receipt evidence is typed.

## Impact

- **Affected code**: `src/envelope/receipt.rs`, `src/envelope.rs`
  (re-export), `src/envelope/tests/receipt.rs` (string evidence at lines 32
  and 98 becomes typed).
- **Breaking**: the type of the public `ReceiptMeta.evidence` field changes.
  `project.md` asks for a deprecation cycle on breaking changes. This change
  replaces the field in place instead:
  - no suite tool sets the field (search above);
  - a parallel deprecated string field would keep the unverifiable form alive.

  genesis is published on crates.io, so callers outside the suite may exist.
  The CHANGELOG records the change under Breaking, following the 0.14.0
  precedent. Note that `openspec/project.md:25-26` still says "no crates.io
  publish"; that line is stale and should be fixed separately.
- **Wire**: envelopes without a receipt, and receipts without evidence, stay
  byte-identical. `parse_envelope` reads `ok`, `data.code` and the hint
  channels, never the receipt, so it is unaffected.
- **Downstream**: no migration needed. `genesis-3ps` can assert evidence
  variants mechanically once this lands.
