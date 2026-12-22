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

Receipt evidence SHALL be exactly one of `file` (a path, with an optional
algorithm-tagged content digest), `commit` (a git revision), or `command` (a
command line, with its exit code when the process exited). It SHALL
serialize as an object with exactly one key naming the variant.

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

#### Scenario: a timed-out command has no exit code

- **WHEN** a receipt with terminal outcome `timeout` records command
  evidence for a process killed before it exited
- **THEN** the serialized evidence SHALL omit the `exit_code` key
- **AND** the receipt SHALL round-trip

### Requirement: File evidence paths stay inside their root

A `file` evidence path SHALL be either absolute or relative to the
repository root. A relative path SHALL NOT contain a `..` component.

#### Scenario: a relative path escaping the repository is refused

- **WHEN** file evidence is built or deserialized with the path
  `../other/AGENTS.md`
- **THEN** it SHALL be refused with an error naming the `..` component

### Requirement: Strict evidence type, lenient envelope reader

Deserializing the genesis evidence type SHALL refuse an unknown variant, an
object with more than one key, and an unknown field inside a variant. The
envelope reader `parse_envelope` SHALL NOT decode the evidence and SHALL
accept envelopes whatever evidence they carry.

#### Scenario: an unknown evidence variant is refused by the genesis type

- **WHEN** a receipt's evidence reads `{"note": "looks fine"}`
- **THEN** deserializing `ReceiptMeta` SHALL fail with an error naming the
  allowed variants

#### Scenario: an ambiguous evidence object is refused

- **WHEN** a receipt's evidence carries both a `file` and a `commit` key
- **THEN** deserializing `ReceiptMeta` SHALL fail

#### Scenario: the envelope reader tolerates an unknown evidence variant

- **WHEN** `parse_envelope` reads an error envelope whose receipt evidence
  is a variant this genesis does not define
- **THEN** it SHALL return the envelope's outcome, error code and hint
  commands
- **AND** SHALL NOT report the envelope as malformed
