# Changelog

All notable changes to `genesis-vibes` are documented here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.20.0] — 2026-12-29

### Added

- **`genesis::core` and `genesis::features` module namespaces**: the
  crystal/fluid layout — shared substrate (`config`, `digest`, `doctor`,
  `envelope`, `evals`, `feedback`, `fixture`, `fs`, `git`,
  `managed_block`, `suggestions`, `suite_linter`, `testutil`,
  `artifact_contract`, `discovery`) under `core`, and independently
  consumable capabilities (`aix`, `cli`, `conformance`, `git_hooks`,
  `guide`, `scaffold`, `status`, `update_check`) under `features`.
  The boundary (features may use core and their own subtree, never each
  other) is enforced in-tree by pretender `[[boundaries]]` gate mode.

### Fixed

- **`genesis::aix::stubs` is actually public now**: the 0.19.0 entry
  documented the path, but `mod stubs` shipped private — its own doctest
  (`use genesis::aix::stubs::{render_stub, …}`) could never compile. The
  module declaration is `pub`; `just test` (plain `cargo test`) passes
  its 26 doctests.

## [0.19.0] — 2026-12-29

### Added

- **`genesis::aix::stubs`** (openspec add-aix-agent-stubs): fleet-wide
  agent stubs for the content-in-binary model — small ownership-stamped
  markdown pointers to a tool's full guide command. Deterministic stub
  rendering (H1, pointer prose, YAML stamp frontmatter: tool, skill name,
  installed version, guide content sha256, installed-by), atomic installs
  with dry-run support, ownership-bound remove and foreign-file refusal
  with `force` semantics, explicit agent-directory discovery (claude,
  codex, copilot, cursor, gemini, opencode, pi; shared `~/.agents/skills`
  fallback; project scope as a parameter), a tool-prefix collision policy
  (`<tool>-<topic>` names), and structured per-path `status` verdicts
  (`missing`/`current`/`stale`/`foreign`) against caller-supplied expected
  shas. Additive only; first consumer is dulce-de-leche's
  `add-agent-doc-stubs` change.

## [0.18.0] — 2026-12-22

Typed receipts, strict tags and fail-closed writes. Consumers MUST bump
their `genesis-vibes` pin to `"0.18"`; one change is breaking.

### Breaking

- **`ReceiptMeta.evidence` is now typed** (openspec
  add-typed-receipt-evidence): the free-form string field is replaced in
  place by `ReceiptEvidence`, a single-key tagged enum (`file`, `commit`,
  `command`) with strict deserialization — unknown variants and ambiguous
  objects are refused, matching the fail-closed tag rule. No suite tool
  ever set the old string field, so only external crates.io callers of
  `ReceiptMeta` must adapt; the JSON shape of receipts is unchanged for
  well-formed evidence.

### Added

- **`genesis::digest`** (openspec add-tagged-digest): strict
  algorithm-tagged digests parsed and serialized as `algo:hex` — `sha256`
  (64 hex digits) and `fnv1a64` (16 or 8 hex digits). Untagged hex, unknown
  algorithms, wrong lengths and uppercase digits are refused with errors
  naming the expected form. `managed_block::footer_digest` exposes the
  footer hash; the `managed-block` and `aix` specs now name the footer
  hash (FNV-1a 64, 8 hex digits) and require algorithm-tagged values on
  any future change to it. Footer bytes are unchanged.

### Fixed

- **`discovery::register`/`unregister` no longer overwrite an unparseable
  manifest** (genesis-jt4s): when `.genesis/tools.toml` cannot be parsed,
  both operations fail without writing instead of regenerating the file —
  a data-loss hazard where a drifted manifest's hand-edited entries were
  silently replaced by a freshly generated one.
- **`DeclaredArtifact` entries refuse unknown and duplicate keys**
  (genesis-ffr5): a manifest contract entry with a second key, or a key
  outside the entry schema, is refused at parse time instead of being
  silently resolved against a guessed value; the manifest lint names the
  tool and the offending entry.
- feedback: repro_hash is now the pinned FNV-1a 64 (was DefaultHasher,
  unstable across rustc releases); rendered fixed-width — dedup keys for
  existing open issues change once (genesis-084).

## [0.17.1] — 2026-12-12

### Fixed

- **Doctor: all-Advisory check results yield Pass with joined messages**
  (genesis-w1-advisory; unblocks ddl DDL-c0a9.22). A check whose results
  are all `Severity::Advisory` — informational measurements such as rate
  baselines — now renders one Pass-level entry whose message carries the
  joined advisory text, instead of one Warn entry per advisory line that
  made every healthy baseline look like a hygiene finding (and failed
  `doctor --strict`). A check with mixed severities aggregates into a
  single entry from its worst non-advisory severity; advisory lines stay
  in the joined message. Hook-env leak fixed alongside: `remote_url` and
  the feedback dry-run fixture git spawns now strip
  `GIT_DIR`/`GIT_WORK_TREE`/`GIT_INDEX_FILE` so they describe the given
  root, never the hook repo.

## [0.17.0] — 2026-12-03

### Added

- **`genesis::conformance`** (genesis-ffc,
  openspec/changes/add-envelope-conformance-kit): the fleet-wide envelope
  output contract as one call. `conformance_report(stdout, exit_code)`
  evaluates all four properties of a captured invocation and
  `assert_conforms(&report, &["shape", "error", "hint", "exit"])` asserts
  the ones the tool owes: envelope shape (`ok`, `envelope_version`,
  `cli_version`, `envelope_kind`, `data`), the error channel
  (`data.remediation` with at least one command), the hint channel
  (resolved through `genesis::evals::parse_envelope`, the reader the
  fleet's evaluations use — legacy top-level `hints` still pass it), and
  the exit-code mapping (success/non-success, never the exact code). One
  invocation reports every violated property, not just the first; checks
  are selected per call, so a success-only command may owe no error/hint
  checks. Test-time only — no tool's runtime behavior changes. Adopted
  optionally by each downstream tool as a single test alongside its local
  compatibility suite.
- **`genesis::discovery` declared/installed split** (genesis-dyn,
  openspec/changes/populate-tool-registry): a registry entry now means
  "declared — this tool exists in the suite"; whether it is **installed**
  in the working copy at hand is a separate, probed state
  (`DetectedTool::declared`/`installed()`, `ToolStatus::Installed` with
  the path that matched / `NotInstalled`). Absence of a tool is a
  finding, never an error or a panic. A new `command` detector kind joins
  `file` and `directory` (executable looked up on `PATH`, resolved path
  reported); a third outcome `ToolStatus::Invalid` reports entries that
  cannot be detected (no detector path, unknown kind) instead of
  collapsing them into "not installed"; `scan_report` surfaces a
  malformed manifest as a non-fatal diagnostic. The fleet reference
  registry (`.genesis/tools.toml`) is populated with all 18 Rust CLIs,
  including the `.espectacular` detector (beads genesis-lu6).

- **`genesis::update_check` version sources** (genesis-cn6,
  openspec/changes/add-version-source-abstraction): a `VersionSource`
  abstraction over the publishers the fleet actually uses — `CratesIo`,
  `GitHubRelease` (latest release `tag_name`, leading `v` trimmed), and
  `Npm` (resolved through the npm CLI, `cmd /C` on Windows) — with one
  `latest_version(source, id)` entry point and one comparison path
  (`is_outdated`: an installed semver pre-release always counts as
  current). The crates.io path is re-expressed as `VersionSource::CratesIo`
  with unchanged behavior (cache TTL, fail-silent, notice text). The
  `update-check` feature stays opt-in; no tool gains a network call by
  default.

- **`genesis::doctor::standard`** (genesis-ykp,
  openspec/changes/add-standard-doctor-checks): the shared, parameterized
  check battery behind the fleet's `doctor` commands — `ConfigCheck` (the
  tool's config file exists and parses as TOML), `InGitRepoCheck` (working
  directory inside a Git repository, via the read-only `git::repo_root_from`
  walk), `ManagedBlocksCheck` (named managed blocks match their injected
  state — drift detection), and `CiWorkflowCheck` (the configured CI
  workflow file exists), assembled by `standard_battery(&StandardBatteryConfig)`
  into ordinary `DoctorCheck`s a tool mixes with its domain checks in one
  runner. A check the tool did not configure reports **not-applicable**
  (`CheckStatus::NotApplicable`, serialized `"not-applicable"`, counted in
  `DoctorSummary.not_applicable`) — never healthy, never a failure — via the
  new `DoctorCheck::not_applicable` hook; report types gained `Deserialize`
  so serialized reports round-trip and consumers can tolerate unknown
  states. The status bridge carries the state: not-applicable rows produce
  no dashboard item. Existing checks keep their behavior; the severity
  vocabulary is unchanged. Adoption by the 9 doctor-shipping tools is
  opt-in, one ticket per repo.

### Fixed

- **feedback fallback URLs carry the remote host** (genesis-zhi): the
  degraded paths (`network_fallback` prefilled URL, `--dry-run` result)
  built links with a hardcoded `https://github.com`, producing wrong-repo
  links (usually 404s) for GitHub Enterprise remotes. `remote_host`
  extraction (scp-style, https, ssh alias, ssh-with-port) now threads the
  host through; plain github.com remotes behave exactly as before.
- **redactor no longer eats prose after bare keywords** (genesis-b9g,
  gh#17): the space-separated secret rule matched any `keyword <word>`
  adjacency, mangling ordinary sentences ("token rotation", "bearer
  semantics"). It is now gated on key/value context (`kw=value`,
  `kw: value`, JSON `"kw": "value"`, `Authorization: Bearer <x>`) —
  matching the JSON twin and env-var rules that already did this correctly.
  Real secrets in those shapes still redact.

## [0.16.0] — 2026-11-30

### Added

- **`genesis::artifact_contract`** (genesis-d01,
  openspec/changes/add-artifact-contracts): one declaration per tool of
  which artifacts it reads, writes, and derives from. `ArtifactContract`
  trait (`consumes`/`produces`/`derived_from`, all defaulted — an empty
  implementation is valid and reported `no-contract`),
  `DeclaredArtifact::Path`/`Symbol` (mixed comparison impossible at the
  type level), `ContractDef` riding the existing `.genesis/tools.toml`
  manifest (`discovery::parse_manifest`/`read_manifest_checked`, labeled
  malformed-entry errors), `Manifest::contract_views`,
  `discovery::register_with_contract` (stamps the writing tool's version),
  and the checks wired as `ContractLint` (`no-contract` advisory,
  `duplicate-producer`, `stale-contract`, `derivation-cycle`) and
  `DanglingConsumer` (`dangling-consumer`). Boundary rule: declaration and
  reporting live here; fleet-wide enforcement is the orchestrator's job.

- **Regeneration idempotence harness** (genesis-1iu,
  openspec/changes/add-regeneration-idempotence-harness):
  `fixture::TreeSnapshot` (path-ordered content hashes, `.git` ignored,
  sharing the provenance-footer hasher via `managed_block::bytes_sha8`),
  `Fixture::assert_regeneration_idempotent[_with_warmup]` — proves a
  generator's second run produces the same bytes as its first, naming the
  first differing path, both hashes, and a bounded excerpt. The
  generate-then-`git diff` pattern proves regen1 == committed, not
  regen2 == regen1; this closes that gap. Proves convergence, not
  correctness. `BlockInjector::inject` now documents its per-injection
  guarantee (identical content twice → byte-identical file; changed
  content → replaced, not appended), enforced by tests.

## [0.15.0] — 2026-11-27

### Added

- **`genesis::fs` — shared atomic-write primitives** (genesis-mqt,
  openspec/changes/add-fs-module): `atomic_write` replaces a file via a
  unique staging sibling in the target's own directory
  (`.<name>.<pid>.<counter>.tmp`), fsyncs the file before rename and
  best-effort fsyncs the parent directory after; the staging file is removed
  on every failure path, so a failed write leaves the target byte-for-byte
  unchanged and concurrent readers never observe empty or partial content.
  `with_sharing_retry` wraps the rename with a bounded sharing-violation
  retry (6 attempts, 100 ms doubling backoff); `read_json` / `atomic_write_json`
  round-trip typed JSON through the same path. Ported from the strongest
  existing implementation (dulce-de-leche `dot_ddl/persist.rs`); no new
  runtime dependencies. Genesis's own feedback scratch capping
  (`cap_scratch_file`) now delegates to it (genesis-mqt adoption audit).

### Changed

- **Envelope hint channel contract** (genesis-jsu): on the error path,
  remediation lives in the error result's `remediation` array
  (`data.remediation`), and the top-level `hints` array is deprecated —
  writers MUST NOT be required to emit it there (read-only tolerance for
  tools that predate this change). `parse_envelope` now resolves hint
  commands as the union of BOTH channels in a stable order —
  `data.remediation[]` first, then top-level `hints[]` — with each entry
  accepted as an object carrying `command` or a bare string. No public
  signature change (reader behavior only).

## [0.14.0] — 2026-11-27

Review-remediation release across the shared modules (multi-pass review
of 2026-11-27, epics genesis-ntg findings + adoption audits). Consumers
MUST bump their `genesis-vibes` pin to `"0.14"`; several changes are
breaking.

### Breaking

- **Envelope version is caller-supplied** (genesis-la4): `Envelope::success`,
  `success_with_tx`, and `error` now take `envelope_version: &'static str`
  as their first parameter — the per-tool protocol version, distinct from
  `cli_version`. The hard-coded `ENVELOPE_VERSION` const is gone.
  `current_author()` is now `pub` (tools sharing a process can observe
  who owns envelope metadata; `set_author` unchanged, first call wins).
- **Lenient envelope reader relocated** (genesis-0hx): `parse_envelope`,
  `EnvelopeOutcome`, `EnvelopeParseError` moved from `genesis::evals` to
  `genesis::envelope/outcome.rs`; re-exported from `genesis::envelope`
  (and re-exported from `genesis::evals` for compatibility). The reader
  now tolerates pre-envelope preamble output and reports per-channel
  `malformed_hints` counts instead of faulting.
- **Persisted provenance hash format changed** (genesis-qbu): managed-block
  `content_sha8` is now pinned inline FNV-1a 64-bit truncated to 8 hex
  digits (was `DefaultHasher`, which is not stable across builds).
  Footers already persisted under the old hasher surface a one-time
  drift report; regenerate with your tool's refresh/self-check flow.
- **`ErrorRecord` construction** (genesis-xxx): `Default` derived and
  `ErrorRecord::new(ts, argv, exit, kind)` added; exhaustive field-list
  literals are deprecated (doc-comment contract). Legacy JSONL still
  deserializes (`#[serde(default)]` on `message`).

### Added

- **genesis::git** (genesis-op3, r5j, jxg.1–.3): `staged_files`,
  `tracked_paths`, `ignored_paths` (batched, one spawn), `worktree_facts`
  (`WorktreeFacts { git_dir, common_dir, is_linked_worktree }`),
  `current_branch`, `remote_url`, and `remote_key` (relocated from
  `feedback::redactor`, which re-exports it as `reduce_git_remote_url`).
  Changed paths now unquote `core.quotePath` output (non-ASCII names
  round-trip identically from `ls-files`/`diff` and porcelain);
  `tracked`/`is_ignored`/`path_status` pass caller paths as literal
  pathspecs (a file named `a[1].txt` matches itself; `check-ignore` is
  fed pathnames over stdin since it supports no pathspec magic);
  `tracked(root, root)` reports the whole repo tracked instead of
  erroring.
- **genesis::git_hooks** (genesis-5sm.1/.2/.3): `query_hooks_path` maps
  only exit 1 to "unset" — other exits become typed
  `GitHooksError::NotARepository`/`ConfigParseFailed { path, message }`;
  `ensure_wired` refuses unbalanced start/end markers
  (`UnbalancedLefthookMarkers`) and commands-keys at the wrong indent
  (`UnanchorableLefthookConfig`), and validates that markers are
  comment-prefixed (bare `<!-- AH:START -->` makes lefthook.yml
  unparseable YAML); `apply_marker` preserves shebang-only scripts;
  non-UTF-8 foreign hooks classify as `ForeignHook`, not `Io`;
  `HookName::Other` rejects ParentDir/RootDir components.
- **fixture isolation** (genesis-352): seeded repos read both host git
  config scopes through an empty file (`GIT_CONFIG_GLOBAL`/`_SYSTEM`),
  pin `init.defaultBranch` (with pre-2.28 fallback) and a deterministic
  local identity, force unsigned commits — host config can no longer
  alter what a fixture contains. Failed builds clean the temp root
  (`Drop` guard) and return `Err` instead of panicking.
- **update_check hardening** (genesis-3i5): backoff cache is written on
  serde failure and empty-registry paths (previously naked `None` =
  per-run network hit); CI detection now covers `CI`, `TF_BUILD`,
  `GITHUB_ACTIONS`, `GITLAB_CI` (any non-empty value); v-prefixed
  calendar versions (e.g. `v2026.10.4`) compare correctly; `check_with`
  gains a `user_agent: Option<&str>` override (default
  `genesis-vibes/<version>`).
- **feedback** (genesis-xxx, 4xl, ase): message capture threads the
  scratch record's `message`/`command`/`exit_code` into the issue body
  context bundle (mirrors wai's wiring); `## Error` fences are hardened
  (4000-char cap, fence sized to the longest backtick run); `guide`
  consumers thread `IssueContent` instead of a `(title, body)` tuple.

### Fixed

- managed-block `block_span` no longer splices a file that quotes the
  block markers before the real block; the end marker is only searched
  after the start marker (genesis-qbu). The managed-block registry
  rejects two blocks sharing a start or end marker (genesis-qbu).
- suite_linter drift gate refresh wiring re-checked; `block_l` span
  marks use the stable hash (genesis-qbu).
- evals: `tests_report.rs` is wired into the module tree (genesis-b6g);
  receipt-drift hardening — receipt payload is deserialized through
  `ReceiptMeta` so renamed/reshaped fields fault, `Failure`/`ok:true`
  and `Timeout` polarities are validated (genesis-0hx).
- `docs/src/reference/modules.md` documents the `check_with` signature
  with `user_agent` (genesis-3i5).
- fixture `git commit` uses a config override *before* the subcommand
  (`git -c commit.gpgsign=false commit`), fixing seeded-repo commits.

## [0.13.4] — 2026-11-21

### Fixed

- **Windows builds compile again** (genesis-hhk): `fixture.rs` imported
  `command::signal_of` unconditionally while the function is
  `#[cfg(unix)]`-only, failing E0432 on Windows targets. The import is now
  gated; the existing `#[cfg(not(unix))]` stub covers non-Unix. First
  surfaced through sad's release workflow — the first Windows consumer.

## [0.13.3] — 2026-11-19

### Fixed

- **`git_hooks::lefthook::ensure_wired` — dual-section configs now wire
  both stages** (genesis-r99 follow-up, found dogfooding sad's `hooks
  install`): idempotence was file-level, so once the first stage's
  managed block landed, every later stage's `ensure_wired` returned
  `AlreadyWired` without wiring — the common both-sections `lefthook.yml`
  ended up with the gate in `pre-commit` only, and a partially-wired
  config could never be completed by re-running. Idempotence is now per
  stage section. `is_column_zero_key` also treats `<!--`-comment lines
  as non-keys so sections span the default `BlockDef::new` HTML-comment
  markers exactly as they already spanned `#`-comment markers. Regression
  test `ensure_wired_wires_both_stages_of_a_dual_section_config`.

## [0.13.2] — 2026-10-16

### Fixed

- **`guide` — flattened `CliVerbosity`/`CliFormat` no longer leak their doc
  comments into downstream `--help`** (genesis-hjy): clap's
  `#[command(flatten)]` merges the child struct's doc-derived help into the
  parent command, and non-verbatim rustdoc (not starting with a code fence)
  collapses to mangled prose — downstream tools embedding these structs
  showed genesis library docs (including a broken rust example) at the top
  of their `--help`. Both structs now carry explicit `about`/`long_about`
  one-liners; the full rustdoc remains for docs.rs. Regression tests in
  `tests/guide_help_hygiene.rs`.

## [0.13.1] — 2026-10-10

### Added

- **`genesis::git` — policy-aware named helpers + single-path status**
  (genesis-z0r, additive only — no breaking changes): every named helper
  that spawns git (`changed_files`, `changed_files_between`,
  `uncommitted_files`, `tracked`, `is_ignored`, `content_hash`,
  `committed_content_hash`, `path_status`) now has a
  `*_with_policy(root, ..., policy)` variant sharing one internal impl;
  the default stays `EnvPolicy::Inherit`, and callers inside git hooks
  (e.g. dont bd-hook dispatch) pass `EnvPolicy::StripHookContext` so git
  discovers the repository from the explicit root alone. New
  `path_status(root, rel) -> Result<Option<PathStatus>, GitError>` runs
  single-path `git status --porcelain -- <path>` and maps the `XY` code:
  `??` → `Untracked`; unmerged (`U`, `DD`, `AA`) → `Dirty` (documented
  mapping); worktree change → `Dirty`; staged-only → `Staged`; clean →
  `None` — the dispatch input tpf.5's dont migration needs. New
  `changed_files_lossy(root)` completes lossy-variant symmetry with
  `uncommitted_files_lossy` (tpf.3 finding). Compatibility: purely
  additive; existing call sites keep their signatures and behavior.

## [0.13.0] — 2026-10-09

### Added

- **`genesis::git` — shared read-only git plumbing** (genesis-tpf.1, epic
  genesis-tpf): one subprocess-based module consolidating the git queries
  seven suite tools had re-implemented with drift. Walk-based repo-root
  detection (worktree `.git`-file aware, works inside `.git`, ignores
  `GIT_DIR` — `git_hooks::repo_root_from` now delegates to it, no behavior
  change); canonical `run()` with opt-in env hygiene
  (`EnvPolicy::Inherit` default, `StripHookContext` removes
  `GIT_DIR`/`GIT_INDEX_FILE`/`GIT_WORK_TREE`); `changed_files` /
  `changed_files_between` / `uncommitted_files` (+ documented
  `uncommitted_files_lossy`) with unborn-HEAD untracked fallback and
  declared enumeration sets (uncommitted ⊇ untracked; changed excludes
  untracked while HEAD resolves); porcelain v1 `parse_porcelain` with
  rename→new-path semantics (fixes the `old -> new` joined-string defect
  class) and C-style path unquoting; `tracked`, single-path
  `is_ignored` tri-state (exit 0/1/≥128), `content_hash` and
  `committed_content_hash`. Typed `GitError::{NotInRepo, Git, Spawn, Io}`;
  no `git2`/`gitoxide` dependency — subprocess only; no write-path API
  (`init`/`add`/`commit` stay in wai). Spec: `git` (19 scenarios,
  contracts under `.espectacular/git/`); downstream migrations tracked in
  epic genesis-tpf (testaruda/espectacular/pretender/dont/wai/whisper/
  dulce).

## [0.12.1] — 2026-10-07

### Fixed

- **update-check: no more downgrade suggestions when the installed version
  is newer than the cached latest** — `check_with` compared with plain
  string inequality, so a binary upgraded past the cached `latest` (e.g.
  cache from 7 days ago holding `2026.9.28`, binary now `2026.10.4`)
  printed `2026.9.28 available — you have 2026.10.4` on every run until
  the TTL expired (genesis-u47, reproduced with wai-cli). Comparison now
  goes through `is_newer`: semver when both versions parse (pre-release
  ordering included), otherwise numeric calendar/dot-component ranking
  (`2026.9.28` < `2026.10.4`, missing trailing components rank as `0`).
  Non-comparable pairs stay silent; fail-silent contract unchanged.

## [0.12.0] — 2026-10-03

### Fixed

- **git_hooks: lefthook managed blocks now nest inside the stage's
  `commands:` mapping** — `ensure_wired` previously inserted the block
  directly after the stage key, producing a stage-level command key that
  lefthook silently ignores at runtime (only `lefthook validate` rejects
  it), so downstream wiring like espectacular's `ah check` never ran
  (genesis-r99, charly-vibes/espectacular#31). Caller content is now the
  entries inside `commands:` (inserted verbatim, 4-space indent at the
  `commands:` child level); `ensure_wired` emits `  commands:` after the
  stage anchor when the stage lacks one, and appended missing stages get
  `commands:` too. **Breaking for callers that passed a stage-level
  mapping** — re-indent content one level deeper.

## [0.11.1] — 2026-10-01

### Fixed

- **feedback: git branch gathered on unborn HEAD** — `get_git_branch` now
  uses `git branch --show-current` instead of `rev-parse --abbrev-ref
  HEAD`, so a freshly `git init`-ed repo (no commits yet) still reports
  its branch name in the feedback context bundle; empty output (detached
  HEAD) degrades to omitted. Non-Rust-workspace graceful degradation of
  `gather_context` is now pinned by regression tests (downstream:
  espectacular GH#28 item 3 — the hard `Cargo.toml` read there lives in
  ah's own main.rs, not genesis).
- **git_hooks: comment lines no longer trigger the lefthook
  `UnanchorableLefthookConfig` refusal** — `find_anchor` now skips comment
  lines entirely, so a config whose stage name appears in comments before a
  clean column-0 `pre-commit:`/`pre-push:` key anchors normally (downstream:
  espectacular GH#28 item 1, tracked by espectacular-n4v). Comment-only
  mentions are treated as an absent stage (section is appended).

## [0.11.0] — 2026-10-01

### Added

- **Artifact provenance & staleness loop** ([add-artifact-provenance]):
  managed-block injection can append an opt-in provenance footer
  (`generator`/`version`/`source`/`sha`) whose hash covers only the block
  content, so version bumps never move the hash. New `ManagedBlockDrift`
  lint (`genesis.managed_block_drift`) detects drifted blocks via the
  footer hash (fast path) or full-text comparison (footer-less blocks);
  new `receipt_records_terminal_outcome` eval check faults missing
  receipts and `success` receipts over `ok:false` envelopes; `feedback
  --kind aix-gap` files AIX-artifact failures through the standard
  pipeline and converts to replayable regression scenarios.

## [0.10.1] — 2026-10-01

### Fixed

- **update-check: `cache_path` honors `XDG_CACHE_HOME` as the cache root**
  ([genesis-39r]): the cache path was `\$XDG_CACHE_HOME/.cache/genesis/...`;
  per the XDG Base Directory spec — and the codebase precedent in
  `feedback/scratch.rs` — it is now `\$XDG_CACHE_HOME/genesis/...` when the
  variable is set, falling back to `\$HOME/.cache` otherwise.

- **update-check/test files: locals named `raw` referenced as `&raw`
  renamed** ([genesis-kn6]): a local named `raw` borrowed as `&raw`
  collides with the `&raw const/mut` expression in tree-sitter-rust
  0.23.3 (pretender's pinned grammar), producing spurious "Parse errors
  detected" warnings. Workaround genesis-side; the real fix is upstream
  (pretender-mlw: bump tree-sitter-rust 0.23 → 0.24, which parses it
  clean).
- **docs: install pins 0.9 → 0.10 in README/getting-started** missed in
  the v0.10.0 release commit (caught by the doc_sync drift guard).

### Refactored

- **git-hooks: `ensure_command_wired` decomposed into single-
  responsibility helpers** ([genesis-8og]): `marker_outcome`,
  `entry_at`/`wrapper_at`, `infer_entry_indent`, `insert_after_line`,
  `wired_at_anchor`, `insert_wrapper`, `append_missing_stage`.
  function_lines 146 → 33, abc 77.32 → 16.16, cyclomatic 9 → 2.
  Behavior-preserving — the 12 wiring tests are byte-identical.

## [0.10.0] — 2026-10-01

### Added

- **git-hooks: `lefthook::ensure_command_wired()`** ([genesis-au8]):
  command-level wiring — inserts a marker-guarded command entry *inside*
  an existing stage `commands:` mapping at the mapping's own entry indent
  (per-level YAML indent is config-dependent), and injects a full
  `commands:` wrapper when the stage is missing, empty, or childless.
  Honest refusals, file unmodified: missing config (never created, D4),
  quoted stage key, `commands:` at an indent other than the children's,
  and exactly-one-marker present (new `UnbalancedLefthookMarkers` error).
  Donor: specodelic `src/hooks.rs` (specodelic-x56) — consumers stop
  re-implementing inside-mapping insertion.

### Fixed

- **git-hooks: `ensure_wired` no longer glues the END marker onto the
  next existing line** ([genesis-au8]): a block injected after the stage
  key always ends on its own line now. With comment-prefixed markers the
  glued line turned the following YAML key into a comment — silently
  deleting it (found wiring specodelic-gates).

## [0.9.0] — 2026-09-30

### Fixed

- **update-check: version selection no longer compares `created_at`
  timestamps** ([genesis-4mq]): the first non-yanked stable entry of the
  crates.io response is selected directly. Timestamp-string comparison
  resolved ties to the OLDEST version (crates.io is newest-first).
- **update-check: crate names are validated before use** ([genesis-4mq]):
  names must be non-empty ASCII alphanumeric plus `-`/`_`; anything else
  (e.g. `../` traversal) returns `None` before any IO. Applies to
  `check`, `check_with`, and `cache_path`.
- **update-check: failed fetches preserve a known-good cached `latest`**
  ([genesis-4mq]): backoff entries (transport errors, 404, rate limits)
  keep the previously known `latest`/`published_at` instead of downgrading
  cached knowledge to "no update".
- **update-check: a future `checked_at` (clock skew) is treated as stale**
  ([genesis-4mq]), forcing a refetch instead of being trusted as maximally
  fresh.

### Changed

- **update-check: total request timeout raised from 2s to 5s**
  ([genesis-4mq]) — connect stays at 2s (`CONNECT_TIMEOUT`/`TOTAL_TIMEOUT`
  are now public constants), so responses over slow links still succeed.

### Added

- **update-check: `GENESIS_UPDATE_CHECK_DEBUG=1` emits one stderr line per
  skip/fail reason** ([genesis-4mq]) — de-risks silent 404s when wiring
  dependents (pass YOUR crate name; wai's is `wai-cli`, not `wai`).

[genesis-au8]: https://github.com/charly-vibes/genesis
[genesis-kn6]: https://github.com/charly-vibes/genesis
[genesis-8og]: https://github.com/charly-vibes/genesis
[genesis-4mq]: https://github.com/charly-vibes/genesis
[genesis-39r]: https://github.com/charly-vibes/genesis

## [0.8.3] — 2026-09-29

### Fixed

- **git_hooks: `resolve_hooks_dir()` now resolves `core.hooksPath` across
  all config scopes** ([genesis-c64]): local → global → system, matching
  git's own precedence. Previously only the repo-local value was honored,
  so with a global `core.hooksPath` (e.g. a lefthook shim) hooks installed
  by downstream tools were silently never invoked by git.

### Added

- **git_hooks: `effective_hooks_dir()` + `HooksDirScope`/`EffectiveHooksDir`**
  ([genesis-c64]): resolves across all scopes and reports which scope the
  effective value came from, so doctor-style checks can warn when a hook
  was installed at a different scope than the one git will use.
  Empty-string `core.hooksPath` (git disables hooks) is surfaced as
  `HooksDirScope::Disabled`; `resolve_hooks_dir()` keeps its old fallback
  (default `.git/hooks`) for that case, so existing callers are unaffected.

[genesis-c64]: https://github.com/charly-vibes/genesis/issues/12

## [0.8.2] — 2026-09-29

### Fixed

- **envelope: `ok` now agrees with `envelope_kind`** ([genesis-r13]):
  `Output::to_envelope` routes failed outputs through `Envelope::success`
  with `kind = Error`; the envelope's `ok` field was hardcoded `true`, so
  error JSON read `{"ok":true,"envelope_kind":"error"}`. `ok` is now
  derived from the kind (`false` iff `Error`). Envelopes built with
  `Ok`/`Version`/other kinds are byte-identical.
- **suggestions: no more `→ Run: run: …` doubling** ([genesis-r13]):
  `Suggestion::fix` strips a leading `run: `/`Run: ` from the authored
  hint — the footer already renders `→ Run: {cmd}`, so the prefix used
  to appear twice on stderr and inside the JSON hint.
- **suggestions: trailing-command hints split at the last ` run: `
  ** ([genesis-9us]): hints authored `every reference resolves — run:
  specodelic lint` now yield a runnable `command` (`specodelic lint`)
  and guidance as the `description` (`every reference resolves`); the
  whole sentence no longer ships as the command. Leading-prefix hints
  win over the trailing split.
- **envelope hints: `command` is now the bare runnable command**
  ([genesis-r13]): `Output::to_envelope` used `Suggestion::footer()` for
  `HintEntry.command`, leaking the human `→ Run: ` prefix into JSON.
  New accessors `Suggestion::command()` (bare command) and
  `Suggestion::guidance()` (description without the footer line) back
  the JSON hint; human stderr rendering is unchanged.
- **feedback tests: scratch store isolation** ([genesis-kpv]):
  `test_tool` now appends a per-process counter — the scratch store is
  keyed by tool name, so two calls sharing a label raced on the same
  scratch dir under parallel test execution (one observed flake).

### Downstream compatibility notes

- `HintEntry.command` values change for every tool that passes hints
  through `Output::with_next_step` — consumers parsing the JSON hint's
  command get a runnable command now (previously the human footer line).
- `Suggestion::Fix` command/description contents change per the two
  split rules above; machine consumers of `suggestion` fields in
  serialized envelopes (serde `Suggestion`) see the same shapes with
  cleaner payloads.

## [0.8.1] — 2026-09-28

### Changed

- **feedback: full stdin read + smarter title derivation** ([genesis-gle],
  [genesis-og6]): the stdin path now reads all of piped input
  (`read_to_string`) instead of a single line, so multi-paragraph reports
  are no longer silently truncated. Multi-line input promotes its first
  line to the issue title (remainder becomes the `## Description` body);
  single-line input is unchanged (generic `[{kind}] feedback report` title,
  input verbatim in the Description).
- **feedback: user-supplied title** ([genesis-gle]): `FeedbackArgs` gains
  `title: Option<String>` with a `with_title()` builder; downstream tools
  can expose a `--title` flag. The override wins over every derived title
  (first stdin line, `auto-reported error: …`, generic fallback).
  - **Compatibility note for downstream tools:** `FeedbackArgs::new()`
    keeps its 3-argument signature and single-line stdin behavior is
    byte-identical, so existing callers are unaffected. Constructing
    `FeedbackArgs` via struct literal requires adding the new
    `title: None` field. Downstream tools exposing `feedback` should add
    a `--title` flag and wire it through.

## [0.8.0] — 2026-09-28

### Added

- **Evals guidelines** (`add-evals-guidelines` change, archived): suite-wide
  agent-evals conventions deployed as `openspec/specs/evals-guidelines/spec.md`
  (13 requirements, 32 scenarios).
  - `ErrorTaxonomy::ActionFormatViolation` (`ERR_ACTION_FORMAT_VIOLATION`):
    new taxonomy code for agent action/argument-format faults, with
    round-trip via `from_code`.
  - **Eval report contract v1**: normative report schema
    (`docs/reference/eval-report.md`) with byte-exact golden fixtures
    (`tests/golden/eval_report_{tier2,replay}.json`) and round-trip /
    no-nulls / vocabulary tests.
  - `EvalsGuidelinesAdoption` advisory linter check.
  - mdBook pages: "Running the Eval Tier Ladder in CI"
    (`how-to/evals-ci.md`), "Why weak readers"
    (`explanation/why-weak-readers.md`), and live-cadence guidance in
    `how-to/evals.md`.
  - **Compatibility note for downstream tools:** fully additive — a new
    taxonomy variant (match arms on `ErrorTaxonomy` need the new code),
    otherwise no existing API changed.
- **`git_hooks` module** ([genesis-7l8], [genesis-pzz], [genesis-3a8],
  [genesis-16c], [genesis-qjg]): shared git-hook primitives consolidating
  overlapping mechanics from three donors (pretender install/uninstall with
  ownership markers, wai `core.hooksPath` + owner/framework detection,
  espectacular lefthook injection rebuilt on `managed_block`).
  - **Compatibility note for downstream tools:** fully additive — a new
    public module, no changes to existing APIs. The module contains only
    git-hook mechanics (guard-tested): consuming tools pass their own
    gate commands, markers, and block contents as parameters.
- **AIX module registry complete** ([genesis-qlj]): `evals` and
  `git_hooks` now registered in `examples/gen-aix.rs`, so the packaged
  `llms.txt` / `llm.txt` advertise all 16 modules.

## [0.7.0] — 2026-09-17

### Added

- **Envelope receipt metadata** ([genesis-f2o]): `Envelope` gains optional
  `receipt: Option<ReceiptMeta>` with a `with_receipt()` builder, recording
  the terminal outcome (`TerminalOutcome`: `Success`/`Failure`/`Timeout`/
  `Cancelled`), retry identity (`attempt: u32`, optional
  `idempotency_key`), and user-visible `evidence` of a command run
  (add-aix-eval-loop §1).
  - **Compatibility note for downstream tools:** fully additive. Envelopes
    constructed without `with_receipt()` serialize byte-identically to
    previous output (the `receipt` key is omitted; golden-file tested), and
    `parse_envelope` accepts enriched envelopes with no change to its
    return type. No action required.
- **AIX token-cost estimate + bounded generation** ([genesis-35d]):
  `estimate_token_cost(&str) -> TokenCost` (chars/4 heuristic, documented
  ±25% band, heuristic name ships with the estimate) and budget-bounded
  variants `generate_llms_txt_bounded` / `generate_llm_txt_bounded` that
  degrade content deterministically (truncate descriptions → drop raw
  sections → drop tables, headings always survive) instead of overflowing.
  - **Compatibility note for downstream tools:** fully additive. Existing
    `generate_llms_txt` / `generate_llm_txt` signatures and output are
    unchanged (golden-file pinned). No action required.
- **Evals distractors + doc-drift blindness check** ([genesis-lzo]):
  `Scenario::distractor_file(path, content, kind)` declares bait files
  (`DistractorKind::StaleDocs` / `ContradictingHint`) that materialize in the
  replay environment without faulting a run by themselves;
  `doc_drift_blindness(bait)` asserts the agent trusted the tool's envelope
  over stale docs (new taxonomy `ERR_DOC_DRIFT_BLINDNESS`);
  `ScenarioReport` gains optional `model` attribution + JSON serialization
  for per-model matrix runs.
  - **Compatibility note for downstream tools:** additive. `ScenarioResult`
    gains a `distractors` field (only relevant if you construct it by hand —
    use `Scenario::run`); `ScenarioReport` serialization is new, and omits
    `model` when absent. No action required.
- **Feedback → Scenario conversion** ([genesis-m3p]):
  `Scenario::from_feedback_context(bundle, fixtures)` turns captured
  feedback context into a replayable regression scenario embedding the
  recorded failure signature (command, exit code, footer hint);
  `feedback::from_last_error(tool_name, fixtures)` wraps the scratch record
  with typed `ConversionError::NoScratchRecord` on absence. Callers supply
  fixture files explicitly — genesis never re-snapshots the working tree.
  Conversion + replay are pure in-process computation (no LLM, no
  subprocess).
  - **Compatibility note for downstream tools:** fully additive. No action
    required.

### Changed

- **Exit-code contract refinement** ([genesis-u40]): `Guide::run` and
  `Guide::run_formatted` now return `2` when output emission fails with an
  I/O error (internal failure). Previously every failure exited `1`.
  - `0` — success; `1` — user-facing error (unchanged, backward
    compatible); `2` — internal failure; panics unwind with Rust's
    default behavior (no panic hook is installed, stack traces are never
    swallowed).
  - **Compatibility note for downstream tools:** exit `1` remains
    reserved for user-facing errors, so existing `exit == 1`
    user-error assertions keep working unchanged. If your eval harness
    or shell script asserts on exit `1` for *internal* I/O failures
    (previously indistinguishable), update those assertions to `2`.

[genesis-u40]: https://github.com/charly-vibes/genesis
[genesis-f2o]: https://github.com/charly-vibes/genesis
[genesis-35d]: https://github.com/charly-vibes/genesis
[genesis-lzo]: https://github.com/charly-vibes/genesis
[genesis-m3p]: https://github.com/charly-vibes/genesis
[genesis-7l8]: https://github.com/charly-vibes/genesis
[genesis-pzz]: https://github.com/charly-vibes/genesis
[genesis-3a8]: https://github.com/charly-vibes/genesis
[genesis-16c]: https://github.com/charly-vibes/genesis
[genesis-qjg]: https://github.com/charly-vibes/genesis
[genesis-qlj]: https://github.com/charly-vibes/genesis
[genesis-gle]: https://github.com/charly-vibes/genesis
[genesis-og6]: https://github.com/charly-vibes/genesis
[genesis-r13]: https://github.com/charly-vibes/genesis
[genesis-9us]: https://github.com/charly-vibes/genesis
[genesis-kpv]: https://github.com/charly-vibes/genesis
[add-artifact-provenance]: openspec/changes/add-artifact-provenance
