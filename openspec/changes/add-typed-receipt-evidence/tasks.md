# Tasks: add-typed-receipt-evidence

Tracked as `genesis-nl9j` in beads. Starts after `add-tagged-digest`
(`genesis-gfw`) lands.

Meter: `just ci` and `ah check`.

## 1. Typed evidence

- [x] 1.1 RED: `src/envelope/tests/receipt.rs`: `file` (with and without
      digest), `commit`, `command` (with exit code, and without for a
      `timeout` receipt) serialize to the single-key shapes in the spec and
      round-trip. Migrate the string evidence at lines 32 and 98 to typed
      variants.
- [x] 1.2 GREEN: `ReceiptEvidence` enum in `src/envelope/receipt.rs`
      (`exit_code: Option<i32>`, `digest: Option<Digest>`);
      `ReceiptMeta.evidence: Option<ReceiptEvidence>`; re-export from
      `envelope`.
- [x] 1.3 RED: refusal tests: unknown variant (`note`), two variant keys,
      unknown field inside `command`, relative path with `..`.
- [x] 1.4 GREEN: strict deserialization (`deny_unknown_fields` on the enum,
      confirmed by a probe on 2026-12-22 to refuse unknown variant fields,
      a second variant key, and an unknown variant); path validation in the
      constructor and in `Deserialize`.
- [x] 1.5 Characterization (passes today; pins the reader rule):
      `src/envelope/tests/outcome.rs`: an error envelope whose receipt
      evidence is `{"future": {}}` still yields its outcome, error code and
      hints from `parse_envelope`.
- [x] 1.6 Regression: an envelope without a receipt, and a receipt without
      evidence, are byte-identical to the output before this change.

## 2. Spec, contracts, docs

- [x] 2.1 `.espectacular/changes/add-typed-receipt-evidence/envelope/` TOMLs for the new and modified
      scenarios, mapped to the test flags.
- [x] 2.2 `docs/src/explanation/design-decisions.md` (the rule added by
      `harden-declared-artifact`): receipt evidence as the worked example of
      a strict genesis type inside an envelope that `parse_envelope` reads
      leniently.
- [x] 2.3 `openspec validate add-typed-receipt-evidence --strict` and
      `ah check` green.

## 3. Tidy

- [x] 3.1 `just ci` green.
- [x] 3.2 CHANGELOG under Breaking (field type change; no suite setter;
      crates.io callers possible); `versions.ddl.toml` minor bump.
- [x] 3.3 Note on `genesis-3ps`: the CI receipt check can match evidence
      variants.
