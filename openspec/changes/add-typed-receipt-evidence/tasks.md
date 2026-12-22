# Tasks: add-typed-receipt-evidence

Tracked as `genesis-nl9j` in beads. Starts after `add-tagged-digest`
(`genesis-gfw`) lands.

Meter: `just ci` and `ah check`.

## 1. Typed evidence

- [ ] 1.1 RED: `src/envelope/tests.rs`: `file` (with and without digest),
      `commit`, and `command` serialize to the single-key shapes in the
      spec, and round-trip.
- [ ] 1.2 GREEN: `ReceiptEvidence` enum in `src/envelope/receipt.rs`;
      `ReceiptMeta.evidence: Option<ReceiptEvidence>`; re-export from
      `envelope`.
- [ ] 1.3 RED: refusal tests: unknown variant (`note`), two variant keys,
      unknown field inside `command`.
- [ ] 1.4 GREEN: strict deserialization (`deny_unknown_fields` on the
      variants; extra top-level keys refused).
- [ ] 1.5 Regression: an envelope without a receipt, and a receipt without
      evidence, are byte-identical to the output before this change.

## 2. Spec and contracts

- [ ] 2.1 `.espectacular/envelope/` TOMLs for the new and modified
      scenarios, mapped to the test flags.
- [ ] 2.2 `openspec validate add-typed-receipt-evidence --strict` and
      `ah check` green.

## 3. Tidy

- [ ] 3.1 `just ci` green.
- [ ] 3.2 CHANGELOG under Breaking (field type change; no suite setter);
      `versions.ddl.toml` minor bump.
- [ ] 3.3 Note on `genesis-3ps`: the CI receipt check can match evidence
      variants.
