



## pretender

Run `pretender check` to evaluate code quality before committing.

- `pretender check` — fast pass/fail scan
- `pretender complexity` — cyclomatic complexity per function
- `pretender duplication` — structural clone detection
- `pretender mutation` — mutation testing wrapper
- `pretender report` — markdown/HTML report
- `pretender doctor` — diagnose configuration

## testaruda

Run `testaruda select` to find affected tests from a code change.

- `testaruda select <diff>` — select affected tests
- `testaruda calibrate` — evaluate prediction ranking
- `testaruda ingest` — ingest test run results
- `testaruda explain <test>` — explain selection rationale
<!-- DDL:START -->
## dulce-de-leche (ddl v0.16.0)

Orchestrator for the charly-vibes tool ecosystem. Run `ddl init` to
install and configure all tools. Run `ddl status` for a health overview.

Commands:
- init     Bootstrap the toolset
- install  Install a single tool
- status   Show health overview
- doctor   Run diagnostics
- version  Show versions
- upgrade  Update tools
- migrate  Migrate configs
- scope    Show active .ddl/

## Beads storage semantics

- The live bd database is per-machine — it is never committed.
- `.beads/issues.jsonl` is the committed export, an output of `bd export`.
- Git is the sync mechanism: commit and pull/push the export like any
  tracked file. There is no dolt remote and no `bd dolt push`/`bd dolt pull`.

## Session-close protocol (every harness, every session)

A work session is NOT complete when the edits are done — it is complete
when the tracker and git reflect it. Close out with this ritual:

1. File issues for remaining work: `bd create <title>` (bd owns issue
   lifecycle; do not leave follow-ups in chat or TODO comments).
2. Run the quality gates: `just ci` (tests/linters/build; red -> green
   before you commit).
3. Close finished work with evidence: `bd close <id> -r "<what shipped,
   how verified>"`.
4. Export the tracker (git is the sync mechanism; the global gitignore
   excludes `.beads/`, hence the forced add):
   `bd export -o .beads/issues.jsonl && git add -f .beads/issues.jsonl && git commit`
5. `git pull --rebase` then `git push`. Work is NOT complete until the
   push succeeds; never say "ready to push when you are" — push.
6. `wai close` so the next session can resume cleanly.

## ah

- Run `ah check` to verify spec-test correspondence before committing.

## bd

- Tracker storage: the live bd database is per-machine and never committed; `.beads/issues.jsonl` is the committed export — commit and pull/push it like any tracked file; never merge stores by hand.
- Session close exports the tracker:
  `bd export -o .beads/issues.jsonl && git add -f .beads/issues.jsonl && git commit`

## dont

- `dont prime --json` at session start; `dont conclude` before asserting design or correctness claims.
- Ground every claim (`dont ground` / `dont flag <id> --evidence`) before relying on it.

## podras

- Never silently change focus or unpark an item; ask the human and use the verbs.
- Roadmap `later`/`shaping`/`deferred` items are not requirements; no-gos are hard constraints.
- Never edit `.podras/roadmap.toml`; admission, deferral and kill are human decisions.

## specodelic

- Write specs so `spk lint` passes before declaring spec work done.
- After upgrading spk, run `spk init --force` to refresh the managed block.

## turu

- Resolve, never guess: route writes through `turu append`/`turu distill`, destinations via `turu resolve <scope>`.
- JSON is stdout-only: never merge stderr into `--json` stdout; `--supersedes` takes a live in-scope id only.

## wai

- `wai sync` + `wai status` at session start; `wai search` before new content.
- TDD and Tidy First throughout — failing test, then pass, then tidy.
- ~40% context: `wai close` then `/clear`. Before edits: `wai pipeline current --json`.

## Guides

Read a guide when its trigger applies:

- when writing or validating behavioral scenarios and change bindings — .ddl/agents/ah.md
- Read before any tracker work: creating, updating, or exporting issues. — .ddl/agents/bd.md
- when making design or correctness assertions during development — run `dont conclude` before asserting — .ddl/agents/dont.md
- when orienting in a podras-managed repository — run `podras brief --json` first — .ddl/agents/podras.md
- when writing or refactoring a Markdown spec — .ddl/agents/specodelic.md
- when recalling or appending to the knowledge workspace — .ddl/agents/turu.md
- when starting or resuming work in a wai-managed repository — run `wai status` first to orient yourself — .ddl/agents/wai.md

<!-- DDL:END -->
