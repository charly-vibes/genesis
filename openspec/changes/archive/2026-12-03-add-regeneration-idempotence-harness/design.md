# Design: add-regeneration-idempotence-harness

## Decisions

**Decision 1 — the assertion lives in `fixture`, not in a new module.**
`fixture` already builds the scratch tree, runs git init, and offers
markers and files; a second scratch-tree implementation would drift.
The new surface is one method plus a snapshot type.

**Decision 2 — compare a content snapshot, not the git index.** A
generator may legitimately touch mtimes; comparing hashes of content
avoids false positives from timestamps while still catching a rewritten
byte. Ignoring `.git` is explicit, so a generator that commits does not
trip the harness.

**Decision 3 — the guarantee for blocks is per-injection, not
per-process.** "Injecting twice equals injecting once" is the property
users depend on, and it is checkable without process restart. It is
weaker than process-level idempotence and is what the module can
honestly promise.

**Decision 4 — no new dependency.** Hashing reuses what the crate
already uses for provenance footers; snapshots are `BTreeMap<PathBuf,
[ u8; 32 ]>`-shaped so failure output is deterministic.

**Decision 5 — the harness is opt-in and its absence is not a
finding.** A tool with no generative path is not deficient. The
orchestrator's gate decides which generators are expected to be
idempotent; genesis only provides the check.

## Risks

- A generator with a legitimate one-time migration step (adding a
  missing block on the first run) is idempotent only from run two
  onward. Mitigation: the assertion takes a warm-up count (default 0),
  so "converges after one warm-up" is expressible rather than a
  loophole.
- Snapshotting a large generated tree is slow. Mitigation: the helper
  takes an optional path filter; the managed-block use case is a single
  file.

## Alternatives rejected

- **Assert inside `BlockInjector` only.** Leaves scaffold and future
  generators uncovered and produces one bespoke check per module.
- **A `ddl`-side gate only.** It would catch the bug but not tell a
  tool author at authoring time, which is where the fix is cheap.
