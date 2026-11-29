# Tasks: add-regeneration-idempotence-harness

Tracked as `genesis-1iu` in beads.
Meter: `just ci` and `ah check`.

## 1. Snapshot helper

- [ ] 1.1 RED: snapshot over a fixture tree — deterministic ordering,
      `.git` ignored, a rewritten byte changes exactly one entry, a
      touched-but-unchanged file changes nothing.
- [ ] 1.2 GREEN: `TreeSnapshot` in `fixture`; deterministic diff output
      (first differing path by path order, both hashes, bounded excerpt).
- [ ] 1.3 Refactor: share the hashing with the provenance-footer hasher
      rather than adding a second implementation.

## 2. The assertion

- [ ] 2.1 RED: a deliberately non-converging generator (appends a line
      each run) fails with the artifact named and both hashes; an
      idempotent generator passes; a warm-up-1 generator passes only
      with `warm_up(1)`.
- [ ] 2.2 GREEN: `Fixture::assert_regeneration_idempotent(generator,
      warm_up)`.
- [ ] 2.3 Docs: `docs/src/how-to/fixture.md` gains an "asserting
      idempotence" section, including the honest boundary (convergence,
      not correctness).

## 3. Block injector guarantee

- [ ] 3.1 RED: injecting identical block content twice yields a
      byte-identical file after the first injection; injecting changed
      content twice yields the second content once, not appended.
- [ ] 3.2 GREEN: fix any path where a second injection appends rather
      than replaces; document the guarantee on `BlockInjector`.
- [ ] 3.3 Wire the property into the crate's own tests for
      `managed_block` and `scaffold`, so the guarantee is enforced
      where it is promised.
