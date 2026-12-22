# aix delta

## ADDED Requirements

### Requirement: The generated-artifact footer hash is named and pinned

The `sha` field of the `llms.txt` / `llm.txt` provenance footer SHALL be the
first 8 lowercase hex digits of FNV-1a 64 over the footer-free artifact
content, computed by the same function as the managed-block footer hash. The
field name `sha` is historical and does not denote a SHA algorithm. If that
hash algorithm ever changes, the footer SHALL carry an algorithm-tagged
digest (`algo:hex`), and readers SHALL keep interpreting an untagged `sha`
value as 8-digit `fnv1a64`.

#### Scenario: generated footer bytes are unchanged by this requirement

- **WHEN** `generate_llms_txt_with_provenance` produces an artifact
- **THEN** its footer SHALL carry `sha=` followed by 8 lowercase hex digits,
  byte-identical to the output before this change

#### Scenario: the generated footer value reads as fnv1a64

- **WHEN** a reader converts the footer's untagged `sha` value to a digest
- **THEN** the digest SHALL report the `fnv1a64` algorithm with 8 digits
- **AND** SHALL equal the `fnv1a64` digest of the footer-free content
