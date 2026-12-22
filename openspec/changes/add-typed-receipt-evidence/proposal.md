# Proposal: add-typed-receipt-evidence

Tracked as `genesis-nl9j` in beads. Design input for `genesis-3ps`
(receipt check in downstream CI).

Findings addressed (Rule-of-5 review of the tagged-JSON investigation,
2026-12-22): `DRAFT-001` (HIGH, verified 0.79, review required), `EDGE-003`.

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
| `Command` | `{"command": {"line": "wai sync", "exit_code": 0}}` | dulce `VerifiedCommand` |

- Deserialization is strict, following `harden-declared-artifact`: an unknown
  variant, an extra key, or an unknown field is refused.
- dulce's `Disposition` and `TypedRationale` are left out on purpose. They
  describe why a ticket was closed, not what a command run changed.

## Capabilities

### Modified Capabilities

- `envelope`: receipt evidence is typed.

## Impact

- **Affected code**: `src/envelope/receipt.rs`, `src/envelope.rs`
  (re-export).
- **Breaking**: the type of the public `ReceiptMeta.evidence` field changes.
  `project.md` asks for a deprecation cycle on breaking changes. This change
  replaces the field in place instead, because no suite tool sets it (search
  above) and a parallel deprecated string field would keep the unverifiable
  form alive. The CHANGELOG records it under Breaking, following the 0.14.0
  precedent.
- **Wire**: envelopes without a receipt, and receipts without evidence, stay
  byte-identical. `parse_envelope` reads only `ok` and the hint channels, so
  it is unaffected.
- **Downstream**: no migration needed. `genesis-3ps` can assert evidence
  variants mechanically once this lands.
