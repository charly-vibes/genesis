# Fleet adoption of genesis

A fleet-wide review of the charly Rust CLIs against `genesis-vibes` decided
whether genesis needs more surface area. The verdict was yes. This page is
the review's second version: the first carried four defects a reader could
not see (a misfiled lane, one false claim, two wrong counts, and no
addressable finding ids). This version carries stable ids, corrected counts
with their derivations, and a verification record.

**Snapshot:** the scan ran over 18 Rust CLIs on 2026-11-25; this page was
re-checked against the working copies on 2026-12-03. It is a snapshot, not a
live dashboard — the OpenSpec changes it indexes are the live record.

Out of scope: `fotos` (a GUI app, not a CLI — finding `EXCL-001`) and
genesis itself (it is the dependency being adopted, not an adopter —
`EXCL-002`).

## The adoption rule

Stated once, here:

> A capability belongs in genesis only if **two or more** suite tools need
> it. A tool that needs nothing shared stays out.

This rule is what keeps genesis from becoming a junk drawer. Every proposal
below cites it when it claims a module (`finding CLAR-002`).

## Adoption matrix

Tool → genesis pin → modules used → verification state. Pins and module
lists were re-derived from each repo's `Cargo.toml` and a
`genesis::` reference grep on 2026-12-03; where the pin moved since the
2026-11-25 scan, both are shown. Verification states: `verified` (re-derived
from source), `dep-only` (a dependency is declared but the row makes no
adoption claim — finding `EXCL-003`), `unverified` (self-reported).

| Tool | genesis pin | Pin at scan (2026-11-25) | Modules used | State |
|---|---|---|---|---|
| wai | 0.15 (`update-check`) | 0.15 | config, feedback, doctor, suggestions, envelope, fs, managed_block, guide, git, fixture, update_check, status | verified |
| dont | 0.14.0 | 0.14.0 | guide, config, doctor, suite_linter, feedback, status, envelope, scaffold, fixture, managed_block, aix, suggestions | verified |
| dulce-de-leche | 0.15 | 0.15 | doctor, fs, git, config, suite_linter, feedback, aix, envelope, status, fixture, suggestions, guide | verified |
| pretender | 0.15 (`update-check`) | 0.15 | config, guide, feedback, git_hooks, git, envelope, cli, suggestions, scaffold, fs, fixture, doctor | verified |
| espectacular | 0.15 | 0.15 | doctor, git_hooks, git, config, envelope, suite_linter, suggestions, managed_block, cli, scaffold, guide, fs | verified |
| specodelic | 0.13 (`update-check`) | 0.13 | guide, git_hooks, managed_block, feedback, discovery, doctor, suite_linter, update_check, fixture, envelope, cli | verified |
| whisper | 0.15 | 0.15 | feedback, git, doctor, guide, managed_block | verified |
| vampiro | 0.13 | 0.13 | config, envelope, aix, doctor, managed_block, suggestions, guide, fixture, cli, scaffold, feedback, discovery | verified |
| podras | 0.13.2 | 0.13.2 | envelope, feedback, config, status, guide, doctor, suite_linter, managed_block, git, cli | verified |
| evallerina | 0.14 (crates.io) | frozen git tag `v0.12.3` | evals, aix, managed_block, fixture, discovery | verified |
| bajan | 0.14 | 0.8 | feedback, envelope | verified |
| sad | 0.13.4 | 0.13.4 | envelope, feedback, doctor, config, guide, git_hooks, suite_linter, managed_block, cli | verified |
| gently | 0.13.2 (no default features) | 0.13.2 | guide, discovery, suite_linter, suggestions, doctor | verified |
| kaya | 0.15 (`update-check`) | none | git, feedback, status, fs, doctor, update_check, envelope, suite_linter, suggestions, cli | verified |
| wild | none | none | feedback (adopted via ticket), own `v1` envelope | verified |
| sunshine | none | none | none (own `stamp::atomic_write`) | verified |
| funkalization | none | none | none (own envelope + `Error` type) | verified |
| testaruda | 0.13 (declared) | 0.13 (declared) | — | **dep-only** |

Notes on rows that moved since the scan:

- **kaya** had no genesis dependency at the scan; the adoption ticket
  (`kaya-haz`) landed. **bajan** moved 0.8 → 0.14 (ticket `bajan-rai`); the
  bump is breaking, not a pin edit — finding `EDGE-007`. **evallerina**
  moved off the frozen `v0.12.3` git tag to crates.io 0.14 (ticket
  `genesis-0zh`, commit `8f14e2c`).
- **testaruda** is `dep-only`: its source tree was unreadable during the
  scan, so its row records the declared pin and nothing more. The tree is
  readable as of 2026-12-03; the re-measure is tracked by
  `add-fleet-adoption-plan` task 2.3 (`genesis-dvf`) and must complete
  before this row enters any percentage (`EXCL-003`).

## Corrected counts, with derivations

Each count states how it was obtained. A number without its derivation is a
number a reader has to re-derive.

- **Atomic-write sites: 12 in 7 tools** (first write-up said 13 in 8).
  Derivation: a grep for hand-rolled sibling-temp-plus-rename write paths
  found 12 implementation sites — dulce-de-leche ×2
  (`src/dot_ddl/persist.rs`, `src/manifest.rs`), kaya ×2
  (`src/projection/state.rs`, `src/publication/io.rs`), podras ×4
  (`src/write.rs`, `src/curation.rs`, `src/verbs/init.rs`,
  `src/roadmap/file.rs`), sunshine ×1 (`src/stamp.rs`), pretender ×1
  (`pretender/src/history/events.rs`), sad ×1 (`sad/src/baseline.rs`), wai ×1
  (`src/state.rs:122-131`). The eighth tool was a miscount:
  **sunshine's `cli.rs` *calls* `stamp::atomic_write` rather than
  implementing it** (`finding CORR-003`). Four incompatible temp-naming
  schemes and two durability levels exist across the sites (`EDGE-003`);
  wai's site is a bug, not just a duplicate (`EDGE-002`). The strongest
  implementation is ddL's, not the shared crate's — the inversion
  `add-fs-module` fixes (`CORR-005`).
- **`genesis::doctor` adopters: 9** (first write-up said 8). Derivation:
  distinct repos referencing `genesis::doctor` — wai, dont,
  dulce-de-leche, vampiro, pretender, espectacular, specodelic, whisper,
  gently (`finding CORR-004`).
- **`genesis::feedback` adopters: 8 at the scan.** Derivation: distinct
  repos referencing `genesis::feedback` on 2026-11-25 — wai, dont,
  dulce-de-leche, pretender, espectacular, specodelic, whisper, vampiro.
  The rollout tickets in `add-fleet-adoption-plan` §4 have since added
  kaya, evallerina, wild, sad, and podras, so the current count is higher;
  the snapshot date governs.
- **`genesis::status` adopters: 5.** Derivation: distinct repos referencing
  `genesis::status` — wai, dont, dulce-de-leche, podras, kaya.
- **Tools with no genesis dependency: 4** — kaya, sunshine, funkalization,
  wild, at the scan. Derivation: 18 CLIs minus the 14 with a
  `genesis-vibes` entry in `Cargo.toml` (13 whose source was readable,
  plus testaruda's declared pin). kaya has since adopted (ticket
  `kaya-haz`).

## Findings

Every finding carries a stable id — the same id each OpenSpec proposal
cites under "Findings addressed" (`DRAFT-002` exists so that is possible).
Ids are assigned once, here, and never renumbered; a retired finding would
be marked retired, not deleted. Each names its lane:
**genesis** (lands in this repo), **tool repo** (lands in the tool's own
repository), or **fleet contract** (a cross-repo agreement, no single
owner). Verification states: `verified`, `review-required`, `unverified`.

| Id | Claim | Location | Lane | Reproduce | Addressed by | State |
|---|---|---|---|---|---|---|
| `DRAFT-001` | The fleet lane had no proposal and no tracked ticket; the tool-side findings existed only as prose | review output, not code | fleet contract | `ls openspec/changes \| grep -i fleet` (empty before the change) | `add-fleet-adoption-plan` | verified |
| `DRAFT-002` | Findings carried no stable identifiers, so no ticket, wai entry, or CHANGELOG line could reference one | review output | fleet contract | the first write-up contains no `F-`/`CORR-` ids | this page; every proposal's "Findings addressed" | verified |
| `DRAFT-003` | The highest-value finding (the envelope hint-channel defect, which lives inside genesis) was filed under "fleet drift", so the fix would have landed in the wrong repos | review output | genesis | compare the first write-up's lane tags against `openspec/changes/archive/2026-11-27-fix-envelope-hint-channel` | `fix-envelope-hint-channel` (archived, landed 2026-11-27) | verified |
| `DRAFT-004` | The matrix's one unreadable row (testaruda) carried no marker, so the matrix read as fully measured | review output | fleet contract | the first write-up's matrix lists testaruda without a state | `add-fleet-adoption-plan` task 2.3; the `dep-only` row above | review-required |
| `CLAR-001` | The page indexes the proposals rather than restating them; scope detail lives in each proposal | this page | fleet contract | compare this page against any proposal below | design decision in `document-fleet-adoption-review` | verified |
| `CLAR-002` | The adoption rule (two-or-more tools) is stated once, where the matrix is read | this page, "The adoption rule" | fleet contract | grep this page for "two or more" | `document-fleet-adoption-review` design | verified |
| `CLAR-003` | `fotos` is a GUI app, out of scope; the scan covers the 18 Rust CLIs | review scope | fleet contract | `ls fotos/src` — no CLI binary | every proposal's Scope line | verified |
| `CORR-001` | False claim corrected: bajan does **not** hand-roll shell completions — those strings are OpenAI chat-completions payloads | `bajan/src/cli.rs` | fleet contract | `grep -n completions bajan/src/cli.rs` | correction recorded here; no code change | verified |
| `CORR-002` | The tolerant envelope reader's dual-channel acceptance is defensive, not a legacy tolerance | `genesis/src/envelope.rs:311-319` | genesis | read the correction note in `archive/2026-11-27-fix-envelope-hint-channel/proposal.md` | `fix-envelope-hint-channel` | verified |
| `CORR-003` | Atomic-write count corrected: 12 sites in 7 tools, not 13 in 8 (sunshine calls `stamp::atomic_write`, it does not implement a second copy) | `sunshine/src/cli.rs:21`, `sunshine/src/stamp.rs:92` | genesis | `grep -rn "atomic_write" sunshine/src` — one definition, one call site | `add-fs-module` | verified |
| `CORR-004` | `genesis::doctor` adopters corrected: 9, not 8 | doctor call sites fleet-wide | genesis | `grep -rl "genesis::doctor" ../{wai,dont,dulce-de-leche,vampiro,pretender,espectacular,specodelic,whisper,gently}` | `add-standard-doctor-checks` | verified |
| `CORR-005` | The strongest atomic-write implementation is ddL's, not the shared crate's — the shared crate should own the best copy | `dulce-de-leche/src/dot_ddl/persist.rs:129` (`with_sharing_retry`, fsync, no-follow open) | genesis | read `persist.rs` against `genesis/src/fs.rs` | `add-fs-module` | verified |
| `CORR-006` | Version checking is split across two unrelated shapes: `genesis::update_check` (crates.io, feature-gated) and ddL's npm/GitHub-release path | `genesis/src/update_check.rs:105`; `dulce-de-leche/src/installer/upgrade.rs:326` | genesis | `grep -n "check_latest_version" dulce-de-leche/src/installer/upgrade.rs` | `add-version-source-abstraction` | verified |
| `CORR-007` | The hint-channel defect: genesis writes error remediation in `data.remediation`, but the eval reader reads only the top-level `hints` array — no conformant error envelope can satisfy the hint-following checks | `genesis/src/envelope.rs:311-319`; `genesis/src/evals/outcome.rs:38-66` | genesis | run the eval suite against a real `Envelope::error` (the pre-fix e2e test fabricated a shape genesis never emits, `src/evals/tests_e2e.rs:11-18`) | `fix-envelope-hint-channel` (archived) | verified |
| `EDGE-001` | evallerina writes its own envelope reader variant; until the reader contract is fixed, the next tool writing a reader writes a third variant | `evallerina/src/envelope.rs:60-84` | tool repo | `grep -n "hints" evallerina/src/envelope.rs` | `fix-envelope-hint-channel` (downstream: evallerina) | verified |
| `EDGE-002` | wai's atomic write uses a fixed temp name (`state.yml.tmp`) and no `fsync`: two concurrent wai processes can publish each other's bytes and the second rename fails with `ENOENT` | `wai/src/state.rs:122-131` | tool repo (bug fix) | `grep -n "state.yml.tmp" wai/src/state.rs` | `add-fs-module` (wai's ticket is a bug fix, not de-duplication) | verified |
| `EDGE-003` | Four incompatible temp-naming schemes and two durability levels across the 12 atomic-write sites | the 12 sites listed under "Corrected counts" | genesis | compare the temp-naming code at each site | `add-fs-module` (`genesis::fs::atomic_write` unifies them) | verified |
| `EDGE-004` | wild's tool contract forbids network access; update-check must stay opt-in, and wild must not enable it | `wild/src/main.rs` | fleet contract | `grep -n "network" wild/src/main.rs` | `add-version-source-abstraction` (recorded as a fleet constraint, not a spec scenario) | review-required |
| `EDGE-005` | The same doctor check name means different things across tools: `config` = `.vampiro/config.toml` in vampiro, "store opened" in dont | `vampiro/crates/vampiro-cli/src/doctor.rs:20-45`; `dont/src/doctor_checks.rs:25-60` | genesis | run `doctor` in both tools and compare the `config` line | `add-standard-doctor-checks` | verified |
| `EDGE-006` | Discovery collapses "no detector" and "unknown detector kind" into "not detected", and the registry conflates *declared* with *installed* (this repo's manifest declares 2 of 18 tools) | `genesis/src/discovery.rs:126-138` | genesis | `grep -n "not detected" genesis/src/discovery.rs` | `populate-tool-registry` (introduces the `invalid` state and the `command` detector) | verified |
| `EDGE-007` | bajan's pin bump is a code migration, not a version edit: `Envelope::success` gained arguments between 0.8 and 0.13.x, so `bajan/src/cli.rs` call sites must be rewritten | `bajan/src/cli.rs` | tool repo | `grep -n "Envelope::success" bajan/src/cli.rs` against the 0.14 signature | `add-fleet-adoption-plan` §2.1 (`bajan-rai`) | unverified |
| `EXCL-001` | `fotos` excluded: a GUI app, not a CLI | review scope | fleet contract | `grep -n "\[\[bin\]\]" fotos/Cargo.toml` | recorded here | verified |
| `EXCL-002` | genesis itself excluded from the adoption matrix: it is the dependency, not an adopter | review scope | fleet contract | the matrix above has no genesis row | recorded here | verified |
| `EXCL-003` | testaruda's row is `dep-only` and must not enter any percentage until re-measured | matrix above | fleet contract | see the `dep-only` row | `add-fleet-adoption-plan` task 2.3 | review-required |
| `EXCL-004` | Rejected candidates are recorded, not silently dropped — see the next section | this page | fleet contract | the "Rejected candidates" section | `document-fleet-adoption-review` tasks §1.6 | verified |

## Owner lanes

Three lanes, so a reader knows which repo a fix lands in. Blast radius is
stated per item; the per-repo ticket set is indexed by the
`add-fleet-adoption-plan` OpenSpec change —
the page links the change rather than re-listing the tickets (`DRAFT-001`).

### Lane: genesis (lands in this repo)

| Work | Change / record | Blast radius |
|---|---|---|
| Hint-channel fix: `parse_envelope` reads hints from both channels; eval fixtures stop fabricating envelope JSON; the specs state the channel contract | `fix-envelope-hint-channel` (archived, landed 2026-11-27) | patch — reader behavior changes, no signature change; can flip classifications in the fleet's recorded evaluation corpus |
| `genesis::fs` atomic-write primitives (fsync + no-follow staging sibling + bounded Windows retry) | `add-fs-module` — commit `8140ef8` | minor — new public module; migrations in 6 downstream repos plus wai's bug fix |
| `genesis::doctor::standard` — parameterized check battery with a not-applicable state | `add-standard-doctor-checks` | minor — the serialized doctor output gains a third result state; 9 downstream tickets, optional |
| `VersionSource` abstraction (`CratesIo`, `GitHubRelease`, `Npm`) behind the opt-in `update-check` feature | `add-version-source-abstraction` | patch — crates.io behavior unchanged; ddL migrates its npm/GitHub path |
| `genesis::conformance` — a library asserting the fleet output contract (shape, error channel, hint channel, exit-code mapping) | `add-envelope-conformance-kit` | minor — new public module and capability; depends on the hint-channel fix |
| Registry: declared vs installed, `command` detector, third `invalid` outcome, fleet-wide `.genesis/tools.toml` | `populate-tool-registry` | minor — schema change; closing `genesis-lu6` (the `.espectacular` detector) waits on it |
| Fleet contracts + regeneration idempotence harness | commits `6dcbaa8`, `b797d5e` (epic `genesis-12p`: `genesis-d01`, `genesis-1iu`) | declaration + harness only; enforcement belongs to the orchestrator |

### Lane: tool repo (lands in the tool's own repository)

Indexed by `add-fleet-adoption-plan` — 16 tickets filed 2026-11-27 in the
owning repos' trackers. Highlights, with blast radius:

- **kaya** (`kaya-haz`): adopt `genesis::envelope` + `genesis::cli`; its own
  `envelope.rs` becomes a thin wrapper — output shape unchanged if the
  wrapper keeps the fields. **Landed** (matrix above).
- **sunshine** (`sun-eqw`): adopt `genesis::envelope`; mapping its kinds
  (`render`, `audit`) onto genesis kinds changes envelope kind values — a
  consumer matching on those strings must be updated.
- **funkalization** (`funkalization-62b`): adopt envelope + cli; its own
  `Error` type stays — error text moves from `code: message` to the
  envelope's error shape.
- **wild** (`wild-lof`): wrap the `v1` envelope as `data` inside a genesis
  envelope — additive, the v1 payload contract is unchanged.
- **bajan** (`bajan-rai`): pin bump 0.8 → 0.14.x — **breaking**; the
  `Envelope::success` call sites in `bajan/src/cli.rs` must be rewritten
  (`EDGE-007`). **Landed**.
- **evallerina**: frozen git tag `v0.12.3` → crates.io 0.14 — breaking for
  any 0.12-only API; was blocked by the hint-channel fix (it reads
  `parse_envelope`). **Landed** (`genesis-0zh`).
- **wai** (`genesis-orq`, closed), **dulce-de-leche** (`DDL-gzak`),
  **pretender** (`genesis-q4k`): migrate git-hooks code onto
  `genesis::git_hooks`, preserving hook-scope semantics. wai **landed**
  (commit `b8ab821`); ddL still hand-rolls managed-block wiring as of
  2026-11-27.
- **Feedback rollout** (`genesis-dvf` and per-repo tickets): 9 tools adopt
  `genesis::feedback`; additive (a new subcommand).
- **Partial adopters**: whisper (`whisper-g6p`), podras (`podras-yfx`),
  sad (`sad-q3n`), gently (`gently-38w`) fill their missing modules —
  additive per module.

### Lane: fleet contract (cross-repo agreements, no single owner)

- The envelope shape (`ok`, `envelope_version`, `cli_version`,
  `envelope_kind`, `data`) and the channel contract: **error remediation
  lives in `data.remediation`**; the top-level `hints` array is the
  success-path channel and is deprecated on the error path.
- The exit-code mapping: an `ok: true` envelope exits 0, `ok: false`
  exits non-zero.
- Conformance: a tool claims envelope conformance through
  `genesis::conformance`, not through a hand-rolled suite asserting a
  different subset (today pretender's and vampiro's suites cover different
  subsets, and neither asserts the error channel or exit codes).
- The registry's declared-vs-installed distinction: an entry means "this
  tool exists in the suite"; "installed here" is reported separately.
- The adoption rule itself (two-or-more tools), stated on this page.
- The no-network carve-out: tools whose contract forbids network access
  (wild) must not enable `update-check` (`EDGE-004`).

## Rejected candidates

Deliberately kept out of genesis, with the reason (`EXCL-004`):

- **wild's `v1` envelope.** wild's contract pins its own output format and
  forbids network access; replacing the format is a breaking change to
  wild's consumers. The adopted answer is additive: the v1 payload travels
  as `data` inside a genesis envelope.
- **podras' health signals.** Only podras needs them — one tool fails the
  two-or-more rule.
- **funkalization's tracer model.** Design-semantics evidence tracking is
  funkalization's domain model, not shared infrastructure — one tool again.

## Verification record

Which claims were confirmed by something other than the author's own
reading:

- **Independent reader pass:** 5 findings were judged. **2 confirmed above
  the 0.8 confidence gate** → `verified`: the envelope hint-channel defect
  (confidence 0.87 — `CORR-007`, `DRAFT-003`) and the
  strongest-implementation claim (confidences 0.88 and 0.92 — `CORR-005`).
  **3 came back below the gate** and are kept as `review-required`
  (`DRAFT-004`, `EDGE-004`, `EXCL-003` — all three concern the unmeasured
  or contract-only claims, which is why they sit below the gate).
- **Measured false-positive rate: 0%** — no finding confirmed `verified`
  by the independent pass was later contradicted.
- **Self-reported validation** covers the adoption counts and the matrix
  rows marked `verified`: they are grep- and `Cargo.toml`-derived, and were
  re-checked on 2026-12-03, but no independent reader confirmed them.
- **Unmeasured:** the testaruda row (`dep-only`). Its source tree was
  unreadable during the scan; the re-measure is tracked by
  `add-fleet-adoption-plan` task 2.3 and must complete before the row
  enters any percentage.
- **Unverified:** `EDGE-007` (the bajan call-site migration) is
  self-reported from the ticket, not independently checked.
