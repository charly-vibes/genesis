# Tasks

Each task group is one PR (<400 changed lines). Every task is one red →
green → refactor cycle: write the failing test named in the task, make it
pass, tidy in a separate commit.

## 1. Stub format and ownership

- [ ] 1.1 Red/green: the stub renderer produces the specified format — H1, pointer prose, stamp frontmatter (tool, skill name, version, content sha, installed-by) — byte-identical across runs (*Deterministic stub*, *Pointer names the guide command*); verify with `cargo test -p genesis-vibes aix::stubs::format`
- [ ] 1.2 Red/green: install writes atomically with dry-run support and refuses a same-named foreign file unless forced (*Atomic install*, *Dry-run changes nothing*, *Foreign same-name refusal*); verify with `cargo test -p genesis-vibes aix::stubs::install`
- [ ] 1.3 Red/green: remove deletes only owned files and reports foreign ones (*Owned file is removable*, *Foreign file is not removed*); verify with `cargo test -p genesis-vibes aix::stubs::remove`

## 2. Discovery, collision policy, status

- [ ] 2.1 Red/green: discovery returns only existing known agent directories, falls back to the shared directory, and honors project scope without creating it (*Existing agent directories returned*, *Shared fallback*, *Project scope parameter*); verify with `cargo test -p genesis-vibes aix::stubs::discovery`
- [ ] 2.2 Red/green: unprefixed skill names are rejected before any filesystem access (*Unprefixed name rejected*); verify with `cargo test -p genesis-vibes aix::stubs::collision`
- [ ] 2.3 Red/green: status reports `missing`/`current`/`stale`/`foreign` per path against a caller-supplied expected sha, as structured results (*Status verdicts*, *Structured results*); verify with `cargo test -p genesis-vibes aix::stubs::status`

## 3. Release

- [ ] 3.1 Re-export the module from `genesis::aix`; keep the existing aix test suites and `just aix-gen` self-hosting byte-identical; verify with `cargo test -p genesis-vibes aix` and `just aix-gen && git diff --exit-code llms.txt llm.txt`
- [ ] 3.2 Bump the genesis-vibes minor version; changelog entry naming `add-agent-doc-stubs` as the first consumer
