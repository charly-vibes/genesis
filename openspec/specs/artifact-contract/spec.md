# artifact-contract Specification

## Purpose
One declaration per tool, saying which artifacts it reads, which it
writes, and what its outputs are derived from — so the suite can answer
"who produces this", "who consumes it", and "what makes it stale"
without probing the filesystem.

## Requirements

### Requirement: tools MAY declare an artifact contract

Every tool in the suite SHALL be able to implement the contract trait;
every declaration SHALL be static data. An implementation that declares
nothing SHALL be valid and SHALL be reported as `no-contract`.

#### Scenario: an empty contract is valid and visible

- **WHEN** a registered tool declares no artifacts
- **THEN** the suite linter SHALL report `no-contract` for that tool as
  an advisory
- **AND** the tool SHALL remain usable

#### Scenario: declarations are not probed at declaration time

- **WHEN** a contract is read
- **THEN** it SHALL be answered from static data with no filesystem
  access

### Requirement: the discovery manifest MAY carry contracts

A tool entry in `.genesis/tools.toml` MAY declare its artifacts; a
malformed entry SHALL be a labeled error naming the tool and the entry.

#### Scenario: manifests without contracts keep working

- **WHEN** a manifest predates this change and declares no artifacts
- **THEN** it SHALL parse unchanged

#### Scenario: two producers of one artifact is a finding

- **WHEN** two registered tools declare the same artifact as produced
- **THEN** the check SHALL emit `duplicate-producer` naming both tools
  and the artifact

### Requirement: a consumer with no producer is reported

A declared consumed artifact that no registered tool produces SHALL be
reported by `doctor` as `dangling-consumer`, naming the tool and the
artifact.

#### Scenario: a dangling consumer is named

- **WHEN** a tool declares a consumed artifact that no registered tool
  produces
- **THEN** `doctor` SHALL report `dangling-consumer` naming the tool and
  the artifact

### Requirement: a contract records the version that wrote it

A declared contract entry SHALL record the tool version that wrote it,
and a declared version that does not match the installed tool SHALL be
reported as `stale-contract`, naming the tool, the declared version, and
the installed version.

#### Scenario: a declaration older than its tool is reported

- **WHEN** a manifest entry records version `0.4.0` while the installed
  tool is `0.6.1`
- **THEN** the check SHALL report `stale-contract` naming both versions
- **AND** SHALL NOT silently use the stale declaration as current

#### Scenario: a matching version is silent

- **WHEN** the recorded version equals the installed version
- **THEN** no `stale-contract` finding SHALL be emitted

### Requirement: derivation edges are acyclic over declared names

Declared `derived_from` edges SHALL form a directed acyclic graph over
the declared names; a cycle SHALL be reported with its members, while an
acyclic chain is not an error. Equivalence between a declared symbol and
a resolved path is not decided here.

#### Scenario: a derivation cycle is reported

- **WHEN** declared `derived_from` edges form a cycle
- **THEN** the check SHALL report the cycle with its members
- **AND** SHALL NOT treat an acyclic chain as an error
