# Proposal: harden-declared-artifact

Tracked as `genesis-ffr5` in beads. Prerequisite bug: `genesis-jt4s`.

Findings addressed (Rule-of-5 review of the tagged-JSON investigation,
2026-12-22): `CORR-002`, `CLAR-001`, `EDGE-001`. Revised after the Rule-of-5
review of this proposal (2026-12-22): `EDGE-001` (HIGH, verified 0.85:
registering into a manifest that no longer parses erases it), `CLAR-001`
(the labeller already enforces the rule).

Depends on: `genesis-jt4s` (registration must not overwrite a manifest it
cannot parse). Blocked by: that bug.

Capability paths: `artifact-contract` (one added requirement), `discovery`
(one added requirement, implemented by `genesis-jt4s`).

Version bump: **patch**, once `genesis-jt4s` has landed. Entries that were
silently accepted become labeled errors. Without the prerequisite, the same
change would be data loss (see Why), so the two ship in the same release or
the bug ships first.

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

genesis already states this rule once, but the deserializer doesn't follow
it. The manifest error labeller accepts an entry only when it has exactly one
key (`table.len() == 1` in `single_text_key`, `src/discovery/read.rs:120-127`),
while `DeclaredArtifact`'s own visitor ignores extra keys. Today the labeller
is never consulted for `{ path, symbl }` because the typed parse succeeds.
This change makes the two agree, and the labeller then names the tool and the
entry for the new error class.

**Why the prerequisite.** `register_with_contract` reads the manifest with
`read_manifest(…).unwrap_or_default()` (`src/discovery/registry.rs:48`). When
the manifest doesn't parse, it writes back a manifest holding only the
registering tool. A probe on 2026-12-22 confirmed that every other tool's
entry is erased. Making tags strict means a manifest with a misspelled key no
longer parses, so the next `init` from dont, espectacular or specodelic would
wipe it. `genesis-jt4s` makes the write paths refuse instead.

Exposure today is zero. No consumer builds a `ContractDef`, and no
`.genesis/tools.toml` in the suite (nor `~/.genesis/tools.toml`) declares
`consumes`, `produces`, or `derived_from`. That is why to fix it now, before
contracts are adopted.

Suite precedent: `edn-reader` refuses duplicate map keys and tags outside its
allowlist (`edn-reader/src/lib.rs:49,157,177-183`). Nine of the 14 genesis
consumers use `deny_unknown_fields`. The reader-side leniency in
`parse_envelope` is deliberate (`src/envelope/outcome.rs`, so it survives
envelope-version drift) and stays. This change writes down the split:
**lenient readers for envelopes and scans, strict parsing for tags and for
anything that writes a manifest back**.

## What Changes

- The `DeclaredArtifact` deserializer refuses an unknown key and a repeated
  key, with an error naming the offending key.
- Manifest parse errors for those entries keep the existing labeled form
  `tools.<tool>.contract.<list>[<i>]: …`.
- Discovery write paths (`register`, `register_with_contract`, `unregister`)
  refuse to modify a manifest that exists but cannot be read or parsed. Read
  paths (`scan`, `list_tools`) stay lenient. This is implemented by
  `genesis-jt4s`.
- `docs/src/explanation/design-decisions.md` gains the "lenient readers,
  strict writers and tags" rule, citing `parse_envelope`, `DeclaredArtifact`
  and `register` as examples.

## Capabilities

### Modified Capabilities

- `artifact-contract`: artifact entries are strict tags.
- `discovery`: registration never overwrites a manifest it cannot parse.

## Impact

- **Affected code**: `src/artifact_contract/declared.rs`;
  `src/discovery/registry.rs` (via `genesis-jt4s`).
- **Affected docs**: `docs/src/explanation/design-decisions.md`.
- **Downstream**: no code change. Behavior change for callers of
  `discovery::register` (dont `src/project.rs:562`, espectacular
  `src/init.rs:207`, specodelic `src/blocks.rs`): registering into an
  unparseable manifest now returns `Err` instead of overwriting it. dont
  ignores the result (`let _ =`), so the manifest is preserved and the
  registration is skipped.
