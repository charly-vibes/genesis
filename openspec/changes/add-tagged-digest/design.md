# Design: add-tagged-digest

## Context

See proposal.md, section Why. Constraints:

- wai compares footer hashes as plain strings:
  `footer_sha … .is_some_and(|sha| sha != content_sha8(&read.body))`
  (`wai/src/commands/doctor/checks_blocks.rs:187-189`). If genesis changed the
  footer bytes, every wai-managed block would read as drifted until wai
  migrated.
- `genesis-fkt` will roll provenance footers out to dont, pretender, and
  testaruda. Changing the footer format gets more expensive after that
  rollout.
- Two footers hash with the same `content_sha8`: the managed-block footer
  (`src/managed_block/provenance.rs:46`) and the aix `llms.txt` / `llm.txt`
  footer (`src/aix/generate/footer.rs:14-18`). A rule for one binds the
  other.
- No new runtime dependency (the same constraint as `add-fs-module`).
- Suite precedent for tagged values is fail-closed: `edn-reader` refuses tags
  outside an allowlist (`edn-reader/src/lib.rs:177-183`).

## Goals / Non-Goals

**Goals:**

- One shared value that says which algorithm produced a hash.
- Strict parsing: a reader never guesses an algorithm.
- A written rule for how the footer hash may change in future without
  causing false drift again.

**Non-Goals:**

- Computing sha256/sha1 in genesis.
- Changing persisted footer bytes or existing function signatures.
- Retyping `git::content_hash` / `committed_content_hash` returns.

## Decisions

**String prefix, not a tagged object.** `{"#sha256": "…"}` (DUST style) or
`{"sha256": "…"}` would nest every hash in an object and be awkward in TOML.
`algo:hex` is already the form wai and kaya emit, fits in a single token, and
is self-describing to a human reader.

**Allowlist, refuse untagged.** Accepting bare hex "as sha256" would
reproduce the ambiguity the module exists to remove. Untagged legacy values
are converted only through an explicit, named constructor such as
`footer_digest`, which states the algorithm.

**Truncation is part of the value, per algorithm.** `fnv1a64` accepts 16
(full) or 8 (footer) hex digits. `sha256` accepts only full length. Two
digests are equal only when algorithm and hex are equal, so a truncated value
never equals a full one.

**Allowlist only what something produces.** `sha256` (wai, kaya, dulce,
whisper, specodelic) and `fnv1a64` (genesis footers, `repro_hash` after
`genesis-084`) have producers. `sha1` would only cover git object ids, which
are out of scope, so it waits until a producer needs it. Adding an algorithm
later is additive.

**Keep footer bytes; name the algorithm in the spec.** Alternatives:

| Option | Cost | Benefit |
|---|---|---|
| A. Retag now (`sha=fnv1a64:xxxxxxxx`) | wai migration; one-time re-stamp of every managed block and generated `llms.txt` / `llm.txt` in the fleet | Footers self-describe immediately |
| **B. Keep bytes, spec names the algorithm in both footers, tagging required on any future change (chosen)** | None today | Future algorithm changes cannot cause false drift |

B is reversible and costs nothing now. If A is wanted, it should land before
`genesis-fkt` widens footer adoption; a note on that epic records the
decision point.

## Risks / Trade-offs

- [Consumers keep bare-hex fields] → `Digest` gives them a strict boundary
  parser; persisted-format migration stays a per-repo decision.
- [Uppercase hex from some tool] → refused, not normalized. The error names
  the expected form, so the fix is visible at the producer.
