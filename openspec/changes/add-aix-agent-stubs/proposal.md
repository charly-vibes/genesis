# Proposal

## Why

The fleet's agent-docs model (`add-progressive-agent-docs` in dulce-de-leche)
commits full guide content per repository and verifies it by re-generation
diff. The bombadil CLI (Antithesis, pinned in tambor) demonstrates a stronger
contract for the same problem: content lives inside the tool binary and is
never stale; disk holds small ownership-stamped stubs; a `status` check
reports currency per installed path; `setup`/`remove` are ownership-bound so
they never touch files the tool did not install. Adopting that pattern across
the fleet needs one shared implementation of the mechanics — stub format,
ownership stamp, agent-directory discovery, collision policy — or every
genesis-built tool (wai, dont, ah, podras) and ddl will grow divergent
variants of the same logic.

genesis-vibes already owns generated agent-facing artifacts (`genesis::aix`:
`llms.txt`, `llm.txt`, managed blocks, provenance footers). Stub primitives
belong beside them.

## What Changes

- **Vocabulary.** A **stub** is the artifact this module produces; a **guide
  stub** is its project-scope instance (`.ddl/agents/<tool>.md`), a **skill
  stub** its machine-scope instance (agent skill directories).

- **New: `genesis::aix::stubs` module** (additive; no existing API changes):
  - **Stub format.** An agent stub is a small markdown file: an H1, one or
    two pointer sentences naming the command that prints the full guide
    (e.g. `wai agents-doc`), and an ownership stamp frontmatter: tool name,
    skill name, installed version, content sha256 of the full guide,
    `installed-by` (generator + version). Format is deterministic — no
    timestamps by default, matching design D1 of the provenance footer.
  - **Ownership stamps.** Writes record who installed the file. `remove`
    deletes only stamped files; `install` refuses to replace a same-named
    file it does not own unless forced. This mirrors bombadil's `skill
    setup --force` semantics.
  - **Agent-directory discovery.** Probes the known agent config
    directories on the machine (claude, codex, copilot, cursor, gemini,
    opencode, pi) and returns the existing ones; falls back to the shared
    `~/.agents/skills` directory when none exist. Project scope
    (`.agents/skills/`) is a parameter, not a separate mode.
  - **Collision policy.** Skill names MUST be tool-prefixed
    (`<tool>-<topic>`, e.g. `wai-guide`); discovery of a same-named,
    non-owned file is a refusal, never a silent overwrite.
  - **Operations.** `install` (atomic write, `dry_run` support), `status`
    (per-path `missing` / `current` / `stale` / `foreign` verdicts with
    `json`-ready result types), `remove` (owned only). All results are
    structured types; no printing.
- **New: `aix` capability requirement.** Agent stubs join the generated
  artifact surface: deterministic, provenance-stamped, hash-pinned like the
  existing footer contract.

## Capabilities

### New Capabilities
- `agent-stubs`: the fleet-wide agent stub format, ownership stamps,
  agent-directory discovery, and install/status/remove operations shared by
  all genesis-built tools.

### Modified Capabilities

## Impact

- **Code:** new `src/aix/stubs.rs` (+ tests) re-exported from
  `genesis::aix`; no changes to existing modules (`generate`, `meta`,
  `sections`) or to the managed-block format.
- **Consumers:** dulce-de-leche change `add-agent-doc-stubs` consumes this
  module for `ddl agents status/remove` and global skill stubs. Genesis-built
  tools can adopt it for their own skill installers later (out of scope
  here).
- **Release:** genesis-vibes minor version bump; additive only.
- **Sequencing:** this change must land and publish before
  `add-agent-doc-stubs` can implement its commands.
