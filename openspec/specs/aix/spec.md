# aix Specification

## Purpose
Token-cost estimation and budget-bounded generation for generated artifacts
such as `llms.txt` / `llm.txt`: a labeled heuristic estimate, deterministic
bounded generators that degrade content granularity instead of overflowing a
declared budget, and an opt-in provenance footer so consumers can tell what
generated a file and whether it still matches its source.

## Requirements

### Requirement: Token-cost estimate on generated artifacts

genesis SHALL provide a token-cost estimate for generated llms.txt / llm.txt
artifacts, clearly labeled as a heuristic estimate, without changing the
existing generator function signatures.

#### Scenario: estimate is labeled, not mistaken for a count

- **WHEN** any generated artifact is measured with `estimate_token_cost`
- **THEN** the returned `TokenCost` SHALL include the chars/4 heuristic name
  alongside the estimate

#### Scenario: existing generator signatures are unchanged

- **WHEN** `generate_llms_txt` or `generate_llm_txt` is called
- **THEN** the return type SHALL remain `String`
- **AND** existing callers SHALL compile without modification

#### Scenario: adding modules increases the estimate

- **WHEN** a `ModuleEntry` is added to the project metadata
- **THEN** the reported estimate SHALL be strictly greater than before

### Requirement: Budget-bounded generation with graceful degradation

genesis SHALL provide bounded variants of both generators (modules-based
llms.txt and section-based llm.txt) that produce artifacts under a declared
token budget by degrading content granularity deterministically instead of
overflowing or refusing.

#### Scenario: artifact within budget is generated verbatim

- **WHEN** the full artifact's estimate is at or under the declared budget
- **THEN** the bounded variant SHALL return byte-identical output to the
  unbudgeted generator

#### Scenario: over-budget artifact degrades descriptions first

- **WHEN** the full artifact exceeds the budget
- **THEN** module descriptions SHALL be truncated to their first sentence
  before any section is dropped

#### Scenario: degradation drops optional sections before tables

- **WHEN** degradation must remove content beyond description truncation
- **THEN** raw/optional sections SHALL be dropped before module tables
- **AND** module headings SHALL survive all degradation levels

#### Scenario: degradation is deterministic

- **WHEN** the same inputs and budget are used twice
- **THEN** both outputs SHALL be byte-identical

### Requirement: Provenance footer on generated artifacts

Generated `llms.txt` / `llm.txt` artifacts SHALL support an opt-in provenance
footer line recording the generator version and a content hash. The footer
SHALL be appended after all content sections. Deterministic generators SHALL
remain deterministic: the timestamped footer variant is a separate function.

#### Scenario: default generators stay deterministic

- **WHEN** `generate_llms_txt` or `generate_llms_txt_bounded` is called twice
  with identical inputs
- **THEN** both outputs SHALL be byte-identical and free of timestamps

#### Scenario: footer states generator version and content hash

- **WHEN** an artifact is generated with the provenance footer enabled
- **THEN** the final lines SHALL identify the generating tool version and a
  hash of the artifact content
- **AND** the token-cost estimate of the artifact SHALL include the footer

#### Scenario: bounded generation degrades content but keeps the footer

- **WHEN** a bounded artifact overflows its budget and degrades descriptions
- **THEN** the footer SHALL reflect the hash of the *degraded* content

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
