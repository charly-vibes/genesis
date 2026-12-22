# Proposal: harden-declared-artifact

Tracked as `genesis-ffr5` in beads.

Findings addressed (Rule-of-5 review of the tagged-JSON investigation,
2026-12-22): `CORR-002`, `CLAR-001`, `EDGE-001`.

Depends on: nothing. Blocked by: nothing.

Capability path: `artifact-contract` (one added requirement).

Version bump: **patch**. Inputs that were silently accepted become labeled
errors, and no valid manifest changes meaning.

## Why

`DeclaredArtifact` is a single-key tag: `{ path = "…" }` or
`{ symbol = "…" }`. Its visitor (`src/artifact_contract/declared.rs:76-82`)
ignores unknown keys and lets a duplicate key overwrite the first. An
executed probe (2026-12-22) showed both losses:

| Input | Result today |
|---|---|
| TOML `{ path = "AGENTS.md", symbl = "agents-md" }` | `Ok(Path("AGENTS.md"))`: the misspelled key is dropped silently |
| JSON `{"path":"a.md","path":"b.md"}` | `Ok(Path("b.md"))`: the last one wins |

A tag object must identify exactly one type. Any other key makes the entry
ambiguous, and ambiguity should be an error, not a guess.

Exposure today is zero. No consumer builds a `ContractDef`, and no
`.genesis/tools.toml` in the suite declares `consumes`, `produces`, or
`derived_from`. That is why to fix it now, before contracts are adopted.

Suite precedent: `edn-reader` refuses duplicate map keys and tags outside its
allowlist (`edn-reader/src/lib.rs:49,157,177-183`). Nine of the 14 genesis
consumers use `deny_unknown_fields`; genesis uses none. The reader-side
leniency in `parse_envelope` is deliberate (`src/envelope/outcome.rs`, so it
survives envelope-version drift) and stays. This change writes down the
split: **lenient readers for envelopes, strict parsing for tags and
manifests**.

## What Changes

- The `DeclaredArtifact` deserializer refuses an unknown key and a repeated
  key, with an error naming the offending key.
- `docs/src/explanation/design-decisions.md` gains the "lenient readers,
  strict manifests" rule, citing `parse_envelope` and `DeclaredArtifact` as
  the two sides.

## Capabilities

### Modified Capabilities

- `artifact-contract`: artifact entries are strict tags.

## Impact

- **Affected code**: `src/artifact_contract/declared.rs`.
- **Affected docs**: `docs/src/explanation/design-decisions.md`.
- **Downstream**: none. No consumer declares contracts today.
