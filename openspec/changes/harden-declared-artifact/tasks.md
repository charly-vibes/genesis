# Tasks: harden-declared-artifact

Tracked as `genesis-ffr5` in beads.

Meter: `just ci` and `ah check`.

## 1. Strict tag

- [ ] 1.1 RED: tests in `src/artifact_contract/` for an unknown key (TOML)
      and a repeated key (JSON), each refused with the key named; plus a
      valid `path` and `symbol` entry parsing unchanged.
- [ ] 1.2 GREEN: `ArtifactVisitor::visit_map` refuses unrecognized keys and
      a second occurrence of `path`/`symbol`, keeping the existing
      both/neither/empty errors.

## 2. Docs

- [ ] 2.1 `docs/src/explanation/design-decisions.md`: the "lenient readers,
      strict manifests" rule, with `parse_envelope` (lenient, survives
      envelope-version drift) and `DeclaredArtifact` (strict, a tag is
      unambiguous or an error) as its two examples, and `edn-reader` as
      suite precedent.

## 3. Spec and contracts

- [ ] 3.1 `.espectacular/artifact-contract/` TOMLs for the three new
      scenarios, mapped to the test flags.
- [ ] 3.2 `openspec validate harden-declared-artifact --strict` and
      `ah check` green.

## 4. Tidy

- [ ] 4.1 `just ci` green.
- [ ] 4.2 CHANGELOG entry under Fixed; `versions.ddl.toml` patch bump.
