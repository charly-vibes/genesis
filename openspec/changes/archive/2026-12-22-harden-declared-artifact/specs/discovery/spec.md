# discovery delta

## ADDED Requirements

### Requirement: Registration never overwrites a manifest it cannot parse

Operations that write the manifest back (`register`,
`register_with_contract`, `unregister`) SHALL return an error, and SHALL
leave the file byte-identical, when the manifest exists but cannot be read
or parsed. A missing manifest SHALL still be created by registration.
Read-only discovery keeps reporting a malformed manifest as a finding, not
an error.

#### Scenario: registering into an unparseable manifest fails without writing

- **WHEN** `.genesis/tools.toml` holds tool `other` and a malformed contract
  entry, and a tool calls `register`
- **THEN** `register` SHALL return an error naming the parse failure
- **AND** the manifest file SHALL be byte-identical afterwards
- **AND** tool `other` SHALL still be declared

#### Scenario: unregistering from an unparseable manifest fails without writing

- **WHEN** the manifest exists but cannot be parsed and a tool calls
  `unregister`
- **THEN** `unregister` SHALL return an error
- **AND** the manifest file SHALL be byte-identical afterwards

#### Scenario: registering with no manifest creates one

- **WHEN** no `.genesis/tools.toml` exists and a tool calls `register`
- **THEN** the manifest SHALL be created with that tool's entry
