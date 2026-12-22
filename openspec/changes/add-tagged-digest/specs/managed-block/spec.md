# managed-block delta

## ADDED Requirements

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
