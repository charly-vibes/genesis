# Design: add-artifact-contracts

## Decisions

**Decision 1 — declarations are static data, never probed.** Every
method returns declared values; nothing touches the filesystem. This
keeps contracts hermetic (testable without a repo), keeps `doctor` fast,
and prevents the contract from becoming a second, divergent source of
truth about reality. Reality is checked by the tool that owns the
artifact, not by the contract.

**Decision 2 — empty by default, and emptiness is reportable.** A
required method would force 18 simultaneous edits and would be adopted
by filling in nonsense. A default empty declaration plus a
`no-contract` advisory gets adoption in one line per tool and keeps the
gap visible instead of papered over.

**Decision 3 — symbolic names, not paths, for prose artifacts.**
`AGENTS.md` managed blocks, generated docs, and exports do not have one
canonical path per repo (the managed-block registry resolves them).
Contracts therefore accept both a literal path and a symbolic name, and
the linter compares like with like; comparing a symbol to a path is a
typed error, not a silent mismatch.

**Decision 4 — `derived_from` edges are the point.** `consumes` and
`produces` answer "who may write this"; `derived_from` answers "what
makes this stale". The third edge is what lets a freshness report name
a chain instead of a single timestamp, and it is the only edge that
must be acyclic — cycles are reported by the same check that reads it.

**Decision 5 — the manifest stays a `ConfigFile`.** No new loader, no
new format. Contracts ride the existing `.genesis/tools.toml` and
inherit its schema versioning, error reporting, and tests.

## Risks

- Contract rot: declarations that no longer match behavior. Mitigation:
  the `no-contract` and `duplicate-producer` checks are cheap to run in
  every repo's `just ci`, so drift is caught where contracts are
  authored; a stronger enforcement (compare declared producers against
  actual writes) is deliberately left to the orchestrator.
- Symbol/path ambiguity. Mitigation: typed comparison (Decision 3) and
  a lint error for a bare symbol that resolves nowhere.

## Alternatives rejected

- **A shared "artifact registry" file separate from discovery.** Two
  files listing the same tools drift; the manifest already exists and
  already has a loader.
- **Deriving contracts from git history or CI config.** That answers
  what happened, not what the tool promises, and would make the check
  unfalsifiable.
