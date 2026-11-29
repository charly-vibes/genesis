# Change: Regeneration idempotence — a harness that proves a generator converged

## Why

Every generative path in the suite assumes the same property and none
checks it: **running a generator twice produces the same bytes as
running it once.** Managed blocks (`<!-- MANAGED-TOOLS:START -->`, the
wai provenance footer, lefthook blocks), scaffolded files, and generated
docs all rewrite files in place.

The CI pattern the fleet actually uses is *generate, then `git diff
--exit-code`* — which checks `regen¹ = committed`, **not** `regen² =
regen¹`. A generator that converges only on its second pass passes that
gate, and the drift appears later as a duplicated block, a doubled list
entry, or a footer whose hash no longer matches its content.

`genesis` owns the primitives this happens through: `managed_block`
(injection and the provenance footer), `scaffold`, and `fs`
(atomic replace). It also already carries the vocabulary —
`envelope::Receipt.idempotency_key` marks mutating commands as
idempotent, operator-declared. This change makes the property
*checkable* instead of declared.

## What Changes

- **A fixture-level assertion: `assert_regeneration_idempotent`.**
  Given a fixture tree and a generator closure, it runs the generator,
  snapshots the tree, runs it again, snapshots again, and asserts the
  two snapshots are byte-identical — on divergence it reports the first
  differing path with both content hashes.
- **`BlockInjector` documents and tests the property.** Injecting the
  same block content twice over the same range SHALL leave the file
  byte-identical after the first injection; the test lives with the
  module, not in a consumer.
- **A reusable snapshot helper.** `Fixture` gains a tree snapshot
  (path → hash) so a caller can assert idempotence for *its own*
  generator without writing the diff logic.
- **Failure messages name the artifact.** The assertion reports the
  artifact path, both hashes, and a bounded excerpt of the differing
  region — never a bare "files differ".

## Out of scope

- Running the assertion across repos. That is the orchestrator's job;
  genesis supplies the harness and the guarantee.
- Generators that are intentionally incremental (append-only logs,
  counters, changelogs). The harness is opt-in per generator; a tool
  that must change a file on every run simply does not assert this.
- Correctness of generated content. Idempotence says a generator
  converged, not that what it converged to is right.
