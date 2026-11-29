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

**Decision 6 — the declaration is a derived artifact, so it can be
stale, and staleness is reported.** The trait lives in the tool binary;
the manifest is a file written at `init` time. The orchestrator links
genesis but not the tools, so it can only read the file — which means
the file, not the code, is what every check consults. A contract entry
therefore records the writing tool's version, and a mismatch against the
installed version is `stale-contract`. This is deliberately the same
discipline the freshness checks apply to generated artifacts: a value
derived from a source must not silently outlive the source.

**Decision 7 — cycle detection runs over declared NAMES, not resolved
paths.** A `derived_from` cycle is a property of the declarations alone,
so it is decidable inside genesis without the resolver that lives in the
orchestrator. Equivalence between a declared symbol and a real path is
*not* decided here and is not claimed; the orchestrator resolves when it
enforces.

## Risks

- Contract rot: declarations that no longer match behavior. Mitigation:
  the `no-contract` and `duplicate-producer` checks are cheap to run in
  every repo's `just ci`, so drift is caught where contracts are
  authored; a stronger enforcement (compare declared producers against
  actual writes) is deliberately left to the orchestrator.
- Symbol/path ambiguity. Mitigation: typed comparison (Decision 3); a
  bare symbol is carried as a symbol and never coerced to a path, and
  resolution failures surface where resolution happens (the orchestrator).
- Contract rot. Mitigation: `stale-contract` (Decision 6) reports a
  declaration older than the code it describes, so rot is visible in the
  same place an unadopted contract is.

## Alternatives rejected

- **A shared "artifact registry" file separate from discovery.** Two
  files listing the same tools drift; the manifest already exists and
  already has a loader.
- **Deriving contracts from git history or CI config.** That answers
  what happened, not what the tool promises, and would make the check
  unfalsifiable.
