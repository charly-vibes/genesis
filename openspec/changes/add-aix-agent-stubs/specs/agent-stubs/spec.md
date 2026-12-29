# Spec Delta: agent-stubs

## ADDED Requirements

### Requirement: Stub Format

An agent stub SHALL be a markdown file containing an H1, pointer prose naming
the command that prints the full guide, and an ownership stamp frontmatter
carrying: tool name, skill name, installed version, the content sha256 of the
full guide, and the installed-by identity (generator name and version).
Rendering a stub SHALL be deterministic: the same inputs produce
byte-identical output, with no timestamps by default.

#### Scenario: Deterministic stub

- **WHEN** a stub is rendered twice from the same tool, skill name, version,
  content sha and installed-by identity
- **THEN** both renders are byte-identical

#### Scenario: Pointer names the guide command

- **WHEN** an agent reads the stub
- **THEN** the prose names the exact command that prints the full guide

### Requirement: Ownership Stamps

Every stub write SHALL record ownership in the stamp. Removal SHALL delete
only files whose stamp identifies the caller as the installer. Installation
SHALL refuse to replace a same-named file the caller does not own unless
forced.

#### Scenario: Owned file is removable

- **WHEN** removal runs against a file stamped with the caller's identity
- **THEN** the file is deleted

#### Scenario: Foreign file is not removed

- **WHEN** removal runs against a same-named file without an ownership stamp
  or stamped by another installer
- **THEN** the file is left in place and the result reports it as foreign

#### Scenario: Foreign same-name refusal

- **WHEN** installation targets a skill name whose existing file is not
  owned by the caller and no force flag is set
- **THEN** the installation refuses and reports the existing file
- **AND** with force set, the foreign file is replaced and restamped

### Requirement: Agent Directory Discovery

Discovery SHALL probe the known agent configuration directories on the
machine — claude, codex, copilot, cursor, gemini, opencode, pi — and SHALL
return only the directories that exist. When none exist, discovery SHALL
return the shared `~/.agents/skills` directory as the fallback. Project scope
(`.agents/skills/` under a given root) SHALL be a caller parameter, not a
separate mode.

#### Scenario: Existing agent directories returned

- **WHEN** the machine holds configuration directories for a subset of the
  known agents
- **THEN** discovery returns exactly that subset

#### Scenario: Shared fallback

- **WHEN** no known agent configuration directory exists
- **THEN** discovery returns `~/.agents/skills`

#### Scenario: Project scope parameter

- **WHEN** discovery is called with a project root and project scope
- **THEN** it returns the project's `.agents/skills` directory, creating
  nothing until an install actually writes

### Requirement: Collision Policy

Skill names SHALL be tool-prefixed: `<tool>-<topic>`. Installation SHALL
reject a skill name that is not tool-prefixed.

#### Scenario: Unprefixed name rejected

- **WHEN** installation is called with a skill name that does not start with
  the tool's name
- **THEN** installation fails with an explicit naming error before touching
  the filesystem

### Requirement: Install, Status, Remove Operations

The module SHALL provide three operations over stubs: install (atomic write
with dry-run support), status (per-path verdicts), and remove (owned files
only). Status SHALL compare each installed stub's stamped content sha against
a caller-supplied expected content sha and SHALL report one verdict per path:
`missing`, `current`, `stale`, or `foreign`. All operations SHALL return
structured results and print nothing.

#### Scenario: Atomic install

- **WHEN** installation writes a stub
- **THEN** the file appears whole or not at all (atomic write)

#### Scenario: Dry-run changes nothing

- **WHEN** installation or removal runs with dry-run set
- **THEN** no file is created, modified, or deleted
- **AND** the result reports every change that would have happened

#### Scenario: Status verdicts

- **WHEN** status runs against an installed set and an expected content sha
- **THEN** each path reports `current` when the stamped sha matches,
  `stale` when the stub exists but the stamped sha differs from expected,
  `missing` when no stub is installed, and `foreign` when a same-named
  file exists without an owned stamp

#### Scenario: Structured results

- **WHEN** any operation completes
- **THEN** the result is a structured value with per-path outcomes suitable
  for both human rendering and JSON serialization by the caller
