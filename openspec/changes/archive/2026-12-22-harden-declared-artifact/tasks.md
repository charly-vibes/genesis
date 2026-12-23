# Tasks: harden-declared-artifact

Tracked as `genesis-ffr5` in beads; section 0 is `genesis-jt4s`.

Meter: `just ci` and `ah check`.

## 0. Prerequisite: safe manifest writes (`genesis-jt4s`)

- [x] 0.1 RED: `src/discovery/tests_manifest_writes.rs`: `register` into a manifest that
      exists but does not parse returns `Err` and leaves the file
      byte-identical, with the other tool still declared. Same for a file
      that cannot be read.
- [x] 0.2 RED: `unregister` on an unparseable manifest returns `Err` and
      leaves the file byte-identical.
- [x] 0.3 RED (characterization, passes today): `register` with no manifest
      creates it.
- [x] 0.4 GREEN: `register_with_contract` and `unregister` read through
      `read_manifest_checked` (`Ok(None)` only for a missing file);
      `scan` / `list_tools` unchanged.

## 1. Strict tag (after section 0)

- [x] 1.1 RED: tests in `src/artifact_contract/` for an unknown key (TOML)
      and a repeated key (JSON), each refused with the key named; plus a
      valid `path` and `symbol` entry parsing unchanged.
- [x] 1.2 RED: `parse_manifest` on a manifest whose `wai` contract has
      `{ path = "AGENTS.md", symbl = "agents-md" }` fails with an error
      starting `tools.wai.contract.produces[0]:` (the labeller in
      `src/discovery/read.rs` already treats the entry as malformed).
- [x] 1.3 GREEN: `ArtifactVisitor::visit_map` refuses unrecognized keys and
      a second occurrence of `path`/`symbol`, keeping the existing
      both/neither/empty errors.

## 2. Docs

- [x] 2.1 `docs/src/explanation/design-decisions.md`: the "lenient readers,
      strict writers and tags" rule, with `parse_envelope` (lenient, survives
      envelope-version drift), `DeclaredArtifact` (strict: a tag is
      unambiguous or an error) and `register` (strict: never writes over
      what it could not read) as examples, and `edn-reader` as suite
      precedent.

## 3. Spec and contracts

- [x] 3.1 `.espectacular/changes/harden-declared-artifact/`
      (artifact-contract and discovery scenarios live change-scoped until
      archive),
      TOMLs for the new scenarios, mapped to the test flags.
- [x] 3.2 `openspec validate harden-declared-artifact --strict` and
      `ah check` green.

## 4. Tidy

- [x] 4.1 `just ci` green.
- [x] 4.2 CHANGELOG entries under Fixed (data-loss fix first, then strict
      tags); `versions.ddl.toml` entry in the shared 0.18.0 release.
