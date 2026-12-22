# envelope delta

## MODIFIED Requirements

### Requirement: Receipt metadata on envelopes

genesis SHALL allow tools to attach optional receipt metadata to an envelope
recording the terminal outcome, retry identity, and user-visible evidence of a
command run. Evidence, when present, SHALL be typed receipt evidence, not
free-form text.

#### Scenario: envelope without receipt serializes unchanged

- **WHEN** an envelope is constructed without `with_receipt()`
- **THEN** the serialized JSON SHALL NOT contain a `receipt` key
- **AND** `parse_envelope` SHALL accept it exactly as before this change

#### Scenario: receipt round-trips

- **WHEN** an envelope carries `ReceiptMeta` with terminal outcome, attempt,
  and typed evidence
- **THEN** serde round-trip SHALL preserve all fields, including the
  evidence variant and its fields
- **AND** `parse_envelope` SHALL accept the enriched envelope without change
  to its return type

#### Scenario: receipt without evidence serializes unchanged

- **WHEN** a receipt carries no evidence
- **THEN** the serialized receipt SHALL NOT contain an `evidence` key

## ADDED Requirements

### Requirement: Typed receipt evidence

Receipt evidence SHALL be exactly one of: a file at a repo-relative path
with an optional algorithm-tagged digest of its content (`file`), a git
revision (`commit`), or a command line with its exit code (`command`). It
SHALL serialize as an object with exactly one key naming the variant.
Deserialization SHALL refuse an unknown variant, an object with more than one
key, and an unknown field inside a variant.

#### Scenario: file evidence carries an optional digest

- **WHEN** a receipt records file evidence for `AGENTS.md` with a `sha256`
  digest
- **THEN** the serialized evidence SHALL be
  `{"file": {"path": "AGENTS.md", "digest": "sha256:<64 hex>"}}`
- **AND** file evidence without a digest SHALL omit the `digest` key

#### Scenario: command evidence records the exit code

- **WHEN** a receipt records that `wai sync` exited 0
- **THEN** the serialized evidence SHALL be
  `{"command": {"line": "wai sync", "exit_code": 0}}`

#### Scenario: an unknown evidence variant is refused

- **WHEN** a receipt's evidence reads `{"note": "looks fine"}`
- **THEN** deserialization SHALL fail with an error naming the allowed
  variants

#### Scenario: an ambiguous evidence object is refused

- **WHEN** a receipt's evidence carries both a `file` and a `commit` key
- **THEN** deserialization SHALL fail
