# artifact-contract delta

## Purpose

One declaration per tool, saying which artifacts it reads, which it
writes, and what its outputs are derived from — so the suite can answer
"who produces this", "who consumes it", and "what makes it stale"
without probing the filesystem.

## ADDED Requirements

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

### Requirement: derivation edges are acyclic

Declared `derived_from` edges SHALL form a directed acyclic graph; a
cycle SHALL be reported with its members, while an acyclic chain is not
an error.

#### Scenario: a derivation cycle is reported

- **WHEN** declared `derived_from` edges form a cycle
- **THEN** the check SHALL report the cycle with its members
- **AND** SHALL NOT treat an acyclic chain as an error
