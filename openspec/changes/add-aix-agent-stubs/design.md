# Design

## Context

See proposal.md — Why. Current state:

- `genesis::aix` (aix.rs + aix/) generates `llms.txt`/`llm.txt` and managed
  blocks with provenance footers: deterministic by default, hash-pinned
  (`# provenance:` covers content, never moves on version bumps).
- Consumers (ddl, genesis-built tools) need agent stubs for the
  content-in-binary model proposed in dulce-de-leche's
  `add-agent-doc-stubs`: disk holds pointers, the tool prints content.
- Reference behavior: bombadil's `skill setup/status/remove/show` — stubs
  with ownership metadata, per-path currency verdicts, force semantics for
  foreign same-name files.

## Goals / Non-Goals

**Goals:**
- One fleet-wide stub format, stamp, and operation set, shared by every
  genesis-built tool and by ddl.
- Ownership-bound writes and removals; no silent overwrites, ever.
- Deterministic outputs fitting the existing provenance contract (D1:
  determinism beats default timestamps).

**Non-Goals:**
- Managing skill *content* — the tool's guide command owns content; this
  module stores and compares hashes only.
- Printing or CLI surface — operations return structured results; binaries
  render them.
- Replacing existing per-tool skill installers (e.g. incitaciones' own).
- Discovering unknown future agents: the probe list is explicit and evolves
  by change; unknown agents get the shared fallback directory.

## Decisions

### D1: a new `stubs` submodule inside `aix`

`genesis::aix::stubs` sits beside `generate`/`meta`/`sections` and is
re-exported from `genesis::aix`. Stubs are generated agent-facing artifacts,
so they belong in the aix capability's home. Additive: no existing export
changes shape.

**Alternative rejected:** a top-level module. It would suggest parity with
`managed_block` machinery it does not share; aix is the artifact-generation
home.

### D2: stamps in frontmatter, deterministic by default

The ownership stamp is YAML frontmatter at the top of the stub: tool, skill
name, version, content sha256, installed-by (generator + version). No
timestamps by default — byte-identical renders for identical inputs, the
same rule the provenance footer follows, so currency comparisons never see
cosmetic drift.

**Alternative rejected:** comments or trailing markers. Frontmatter is
machine-parseable by every agent harness that reads skill files and keeps
the visible prose clean.

### D3: genesis owns mechanics, callers own content

Status compares each stub's stamped sha against a caller-supplied expected
sha. The module never runs a tool or fetches content — that keeps it usable
by ddl (which calls `agents-doc`), by a genesis-built tool (which prints its
own guide), and by tests (which pass fixture hashes).

**Alternative rejected:** status re-deriving content itself. It would need
to know how to invoke each tool's guide command — per-tool knowledge that
does not belong in the shared crate.

### D4: discovery probes a fixed, explicit agent list

The probe list is claude, codex, copilot, cursor, gemini, opencode, pi —
existing directories only, shared `~/.agents/skills` fallback, project scope
as a parameter. Existing-only: installing into an agent the user removed
strays outside the caller's intent.

**Alternative rejected:** auto-detecting agents by scanning the home
directory. It over-captures (dotfiles, unrelated projects) and is
untestable; an explicit list is auditable and deterministic.

### D5: structured results, ownership enforced in the operation layer

`install`, `status`, `remove` return result types (per-path outcomes,
`dry_run` support). Ownership checks live inside the operations, not at
call sites, so a caller cannot bypass them accidentally.

**Alternative rejected:** exposing raw path writes for callers to compose.
It would make the first misuse-safe consumer ddl's job instead of the
library's.

## Risks / Trade-offs

- **Probe list drift**: new agents appear; the shared fallback keeps them
  working (they read `~/.agents/skills`), and list changes are ordinary
  changes to this module.
- **Frontmatter compatibility**: harnesses that ignore frontmatter still
  see valid prose; the H1 and pointer sentences carry the meaning.

## Migration Plan

1. Land `src/aix/stubs.rs` with tests; re-export; minor version bump.
2. ddl adopts it in `add-agent-doc-stubs` (its dependency bump is that
   change's first task).

## Open Questions

None.
