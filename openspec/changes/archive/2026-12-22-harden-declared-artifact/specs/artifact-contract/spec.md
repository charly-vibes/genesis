# artifact-contract delta

## ADDED Requirements

### Requirement: artifact entries are strict tags

A declared artifact entry SHALL contain exactly one key, either `path` or
`symbol`, and nothing else. An entry with an unknown key, a repeated key, or
both recognized keys SHALL be a labeled error naming the offending key. It
SHALL NOT be accepted by ignoring or overwriting a key.

#### Scenario: an unknown key is refused

- **WHEN** a manifest entry reads `{ path = "AGENTS.md", symbl = "agents-md" }`
- **THEN** reading the contract SHALL fail with an error naming `symbl`
- **AND** SHALL NOT yield a path artifact

#### Scenario: a repeated key is refused

- **WHEN** a JSON artifact entry reads `{"path":"a.md","path":"b.md"}`
- **THEN** deserialization SHALL fail with an error naming the repeated
  `path` key

#### Scenario: a refused entry in a manifest names the tool and the entry

- **WHEN** `.genesis/tools.toml` gives tool `wai` the contract entry
  `produces = [{ path = "AGENTS.md", symbl = "agents-md" }]`
- **THEN** `parse_manifest` SHALL fail with an error starting
  `tools.wai.contract.produces[0]:`

#### Scenario: a well-formed entry is unchanged

- **WHEN** an entry reads `{ path = "AGENTS.md" }` or
  `{ symbol = "agents-md" }`
- **THEN** it SHALL parse to the same artifact as before this change
