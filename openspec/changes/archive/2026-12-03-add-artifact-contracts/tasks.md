# Tasks: add-artifact-contracts

Tracked as `genesis-d01` in beads; the docs task (`3.3`) is `genesis-9ez`,
split out so the implementation ticket stays inside one session.
Meter: `just ci` (fmt, clippy, test, docs, build-release, aix-check) and
`ah check`.

## 1. The trait

- [x] 1.1 RED: `tests/artifact_contract.rs` — a type implementing the
      trait with defaulted methods reports empty declarations; a type
      overriding all three reports them verbatim; the trait object is
      usable from `doctor` and `suite_linter` without generics.
- [x] 1.2 GREEN: `src/artifact_contract.rs` with `ArtifactContract` and
      a `DeclaredArtifact` enum (`Path`, `Symbol`) that refuses a
      mixed comparison at the type level.
- [x] 1.3 Refactor: re-export through `lib.rs` the way `config` and
      `status` are.

## 2. Manifest integration

- [x] 2.1 RED: `.genesis/tools.toml` fixtures — a tool entry with a
      contract parses; an entry with a malformed artifact is a labeled
      error naming the tool and the entry; an entry without a contract
      is `no-contract`.
- [x] 2.2 GREEN: extend `discovery::Manifest` (still a `ConfigFile`);
      absent sections stay backward compatible with existing manifests.
- [x] 2.3 Refactor: one accessor returning `(tool, contract)` pairs so
      consumers never re-walk the manifest.
- [x] 2.4 RED/GREEN: cycle detection over DECLARED NAMES only (no
      resolution) — a name-level cycle is reported; a symbol that would
      resolve to a path elsewhere is not coerced.

## 2b. Version stamp and staleness

- [x] 2b.1 RED: a manifest entry recording an older tool version yields
      `stale-contract` naming declared and installed versions; a matching
      version yields nothing; an entry with no recorded version yields
      `stale-contract` with "unrecorded" (absence is not a pass).
- [x] 2b.2 GREEN: `register` writes the writing tool's version into the
      entry; the check compares against the installed version discovered
      through the existing manifest/discovery path.
- [x] 2b.3 Docs: state plainly that the declaration is a derived artifact
      and why that makes its staleness reportable.

## 3. The two checks

- [x] 3.1 RED: two tools producing the same artifact yields
      `duplicate-producer`; a consumer with no producer yields
      `dangling-consumer`; a consistent manifest yields neither.
- [x] 3.2 GREEN: wire into `doctor` and `suite_linter` with existing
      severities; envelope output for both.
- [x] 3.3 Docs: `docs/src/how-to/artifact-contract.md` with the
      boundary rule (declaration here, enforcement in the orchestrator)
      and a worked example for a tool that writes a config and a
      managed block.
