# idempotence-harness Specification

## Purpose
A test-level guarantee that a generator converged: running it twice
produces the same bytes as running it once, with a failure that names
the artifact and both hashes.

## Requirements

### Requirement: a fixture can assert regeneration idempotence

`Fixture` SHALL expose an assertion that runs a caller-supplied
generator over the fixture tree, snapshots content, runs it again,
snapshots again, and fails when the two snapshots differ.

#### Scenario: a non-converging generator is caught

- **WHEN** a generator changes any file on its second run
- **THEN** the assertion SHALL fail naming the first differing path
- **AND** SHALL report both content hashes

#### Scenario: an idempotent generator passes

- **WHEN** the second run rewrites every file with identical bytes
- **THEN** the assertion SHALL pass
- **AND** SHALL NOT compare modification times

#### Scenario: convergence after a warm-up is expressible

- **WHEN** a generator converges only after its first run
- **THEN** a caller MAY declare a warm-up count
- **AND** the default warm-up SHALL be zero

### Requirement: block injection is idempotent

Injecting the same managed block twice over the same range SHALL leave
the file byte-identical after the first injection.

#### Scenario: a second identical injection does not duplicate the block

- **WHEN** the same block content is injected twice
- **THEN** the file SHALL contain the block exactly once
- **AND** SHALL be byte-identical to the file after one injection
