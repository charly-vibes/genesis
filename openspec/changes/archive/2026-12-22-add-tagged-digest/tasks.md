# Tasks: add-tagged-digest

Tracked as `genesis-gfw` in beads.

Meter: `just ci` and `ah check`.

## 1. Digest value (genesis, no new dependencies)

- [x] 1.1 RED: `tests/digest_parse.rs`: round-trip `sha256` and `fnv1a64`
      (16 and 8 digits); refuse untagged hex, `md5:`, `sha1:`, wrong length,
      uppercase digits; each error names the expected form. Include the
      equality case: an 8-digit `fnv1a64` never equals the 16-digit one
      sharing its prefix (this passes as soon as 1.2 derives `PartialEq`,
      so it rides on the 1.1/1.2 cycle rather than its own RED).
- [x] 1.2 GREEN: `src/digest.rs`: `DigestAlgo`, `Digest`, `DigestError`,
      `FromStr`, `Display`, `Digest::new`; `lib.rs`: `pub mod digest;`.
- [x] 1.3 RED: `tests/digest_serde.rs`: JSON and TOML serialize as the
      string form; deserializing refuses the same inputs as `FromStr`.
- [x] 1.4 GREEN: string-form `Serialize`/`Deserialize`.

## 2. Footer hash named (managed-block and aix)

- [x] 2.1 RED: footer golden test: the injected footer bytes are unchanged
      (`sha=` + 8 lowercase hex), and `footer_digest(sha)` yields an 8-digit
      `fnv1a64` digest equal to `Digest::new(Fnv1a64, content_sha8(body))`.
- [x] 2.2 GREEN: `managed_block::footer_digest`; rewrite the
      `content_sha8` / `parse_footer_sha` docs to name FNV-1a 64 and state
      that `sha` is a historical field name.
- [x] 2.3 RED: aix footer golden test: `generate_llms_txt_with_provenance`
      footer bytes unchanged (`sha=` + 8 lowercase hex), and
      `footer_digest` of that value equals the `fnv1a64` digest of the
      footer-free content.
- [x] 2.4 GREEN: `src/aix/generate/footer.rs` doc names FNV-1a 64 and
      points at the shared rule in `managed_block`.

## 3. Spec and contracts

- [x] 3.1 `.espectacular/changes/add-tagged-digest/{digest,managed-block,aix}/`
      contract TOMLs, one per scenario, mapped to the test flags above
      (change-scoped until the specs deploy on archive).
- [x] 3.2 `openspec validate add-tagged-digest --strict` and `ah check`
      green.
- [x] 3.3 On archive: deploy `openspec/specs/digest/spec.md` and the
      managed-block and aix requirements.

## 4. Downstream adoption (one ticket per repo, filed at approval)

- [x] 4.1 wai: `freshness.rs`, `plugin/mod.rs` — genesis-8idf.
- [x] 4.2 kaya: `ledger.rs` `digest`, `adapters/turu.rs` — genesis-hazf
      (`projection/*` not needed: no hash fields there).
- [x] 4.3 dulce-de-leche: `manifest.rs` — genesis-bquv (`installer/method.rs`
      not needed: no hash fields).
- [x] 4.4 whisper: `distill.rs` — genesis-ax4u.
- [x] 4.5 specodelic: `skill_pack.rs` — genesis-ivcy.

## 5. Tidy

- [x] 5.1 `just ci` green.
- [x] 5.2 `versions.ddl.toml` **minor** bump entry; CHANGELOG entry.
