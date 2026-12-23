# managed-block Specification

## Purpose
Delimited managed-block injection for generated file sections (e.g.
lefthook.yml wiring): idempotent inject/update of tagged blocks that outside
tools can recognize and re-read, with an optional provenance footer (generator
version, content hash, block name) so drift can be detected by hash instead of
full-text comparison.

## Requirements

### Requirement: Provenance footer on injected managed blocks

Managed-block injection SHALL support an opt-in provenance footer containing
the generator version, a hash of the block content, and the registry block
name. Blocks injected without the footer SHALL be byte-identical to
pre-footer output.

#### Scenario: footer round-trips through inject and re-inject

- **WHEN** a block is injected with the provenance footer enabled and then
  re-injected (updated in place)
- **THEN** the updated block SHALL carry a footer whose content hash matches
  the newly injected content
- **AND** the begin/end markers SHALL remain recognized by `has_block`

#### Scenario: footer-less injection is unchanged

- **WHEN** an injector built without the footer option injects a block
- **THEN** the written block SHALL be byte-identical to output from the
  pre-footer injector

#### Scenario: content hash excludes the footer line itself

- **WHEN** the content hash is computed
- **THEN** the hash SHALL cover the block content between the markers,
  excluding the footer line itself
- **AND** changing the footer's generator version SHALL NOT change the hash
  for identical content

### Requirement: The footer hash algorithm is named and pinned

The provenance footer's `sha` field SHALL be the first 8 lowercase hex digits
of FNV-1a 64 over the block content. The field name `sha` is historical and
does not denote a SHA algorithm. genesis SHALL expose the field as a
`fnv1a64` digest. If the footer hash algorithm ever changes, the new footer
SHALL carry an algorithm-tagged digest (`algo:hex`), and readers SHALL keep
interpreting an untagged `sha` value as 8-digit `fnv1a64`.

#### Scenario: footer bytes are unchanged by this requirement

- **WHEN** a block is injected with the provenance footer enabled
- **THEN** the footer SHALL carry `sha=` followed by 8 lowercase hex digits,
  byte-identical to the output before this change

#### Scenario: an untagged footer value reads as fnv1a64

- **WHEN** a reader converts a footer's untagged `sha` value to a digest
- **THEN** the digest SHALL report the `fnv1a64` algorithm with 8 digits
- **AND** SHALL equal the digest of the block content computed by genesis
