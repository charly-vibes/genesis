# Gating CI on Eval Scenarios (Consumer Recipe)

**TL;DR:** When a PR touches AIX-artifact generation — `aix` templates,
managed-block content, doctor wording — run your eval scenarios as a
**required** CI check and fail the build on any `report.passed == false`.
The gate must fail on a missing receipt-check regression and must never be
skippable via an allowlist.

*(Implements the CI-gate requirement of the evals guidelines;
`openspec/specs/evals-guidelines/spec.md`. The tier ladder this gate sits
inside is described in [Running the Eval Tier Ladder in CI](evals-ci.md) —
this recipe is the push-time required check (tier 0/1 hybrid), not the
nightly or live tiers.)*

## Prerequisites

- **Your repo has CI.** This recipe wires a required check into an existing
  pipeline. If your repository has no CI at all, set that up first — the
  gate is a check *inside* CI, not a replacement for it. (Counter-example
  that motivated this note: `whisper-bez` has no CI, so there is nothing to
  hook the gate into.)
- The `genesis` crate available to your test targets (path or workspace
  dependency), so you can build `genesis::evals::Scenario` values.

## Defining scenarios

Author scenarios exactly as in [Creating Agent Evals](evals.md); three
entry points, all in-process (no LLM, no subprocess):

1. **From recorded feedback** — turn an agent-reported failure into a
   regression scenario with
   `genesis::evals::Scenario::from_feedback_context(&bundle, fixtures)`
   (`src/feedback/scenario.rs`). The scenario embeds the recorded command,
   exit code, and the expectation that the error envelope carries the
   suggestion footer's hint.
2. **From the last scratch error** — the convenience wrapper
   `genesis::feedback::from_last_error(tool, fixtures)` reads the most
   recent error record for `tool` and converts it; it returns
   `genesis::feedback::ConversionError::NoScratchRecord` when nothing is
   recorded.
3. **Hand-built** — `Scenario::new(name, prompt)` with
   `.fixture_file(..)`, `.distractor_file(.., DistractorKind)`, and
   `.check(name, closure)` builders, replayed against a fake-agent
   transcript of `AgentStep`s via `Scenario::run(replay)`, which returns
   a `ScenarioReport` (`report.passed` is true only when every check
   passed). Canned checks live in `genesis::evals`: `ok_envelope`,
   `error_envelope_with_hint`, `agent_followed_hint`,
   `agent_executed_all`, `doc_drift_blindness`, and
   `receipt_records_terminal_outcome` (below).

## The receipt check is part of the gate

Every scenario whose replay includes a **mutating step** must include the
`receipt_records_terminal_outcome(step)` check
(`src/evals/checks/canned.rs`; the eval landed as `genesis-1mm`, with the
assertion battery in `src/evals/tests_receipt.rs`). It deserializes the
step envelope's `receipt` through the `ReceiptMeta` schema and faults when:

- the envelope is not JSON, or carries no `receipt.terminal_outcome`
  ("mutating step ran without a receipt"),
- the receipt does not match the `ReceiptMeta` schema (renamed or reshaped
  fields fault by name), or
- `receipt.terminal_outcome` contradicts the envelope's `ok` field.

**Anti-goal, stated as a requirement:** if a regression drops the receipt
check — or reshapes the receipt so it no longer deserializes — the gate
must **FAIL**. There is no allowlist, waiver list, or per-scenario skip
mechanism for this check, and none may be added: the gate is either green
or red, and a missing receipt assertion is red.

## The test harness: fail the build on failure

Add a `#[test]` (or a `just` recipe wrapping it) that runs each scenario
and asserts on `report.passed`:

```rust
use genesis::evals::{AgentStep, Scenario};

#[test]
fn aix_generation_scenarios_pass() {
    for scenario in scenarios() {
        let report = scenario.run(replay_for(&scenario.name))
            .expect("fixture materializes");
        assert!(
            report.passed,
            "scenario {} failed: {:?}",
            report.name, report.failures
        );
    }
}
```

`report.failures` carries one `(check name, CheckOutcome)` pair per failed
check; agent faults come with a machine-readable taxonomy code
(`ErrorTaxonomy::code()`, `ERR_*`) in the serialized report — triage tool
faults as bugs, agent faults by check code × output channel, exactly as in
the tier ladder. A harness that only *prints* results is not a gate: the
assertion is what turns red.

## Model matrix

Attribution is post-hoc and deliberately outside `run()`: replay once per
model and call `report.with_model(model_id)` on each `ScenarioReport`
(`src/evals/scenario.rs`, ~line 151). Record the raw model id **verbatim**
— including `:free` and any deployment suffix — matrix comparisons across
time depend on the unnormalized id. Note that live model runs are tier 2
and never gate a push; on a push gate, run the matrix over *recorded*
transcripts only (deterministic, seconds to minutes):

```rust
const MODELS: &[&str] = &["zai/glm-4.5-air:free", "zai/glm-4.6"];

#[test]
fn scenarios_pass_across_model_matrix() {
    for scenario in scenarios() {
        for model in MODELS {
            let report = scenario.run(replay_for(&scenario.name))
                .expect("fixture materializes")
                .with_model(*model);
            assert!(report.passed, "{} × {}: {:?}", report.name, model, report.failures);
        }
    }
}
```

The serialized report includes `model` only when set, so tier-0 rows
(no attribution) and matrix rows stay shape-compatible.

## Hooking into CI

Run the gate **after** lint and the plain test job (a gate that runs first
blocks on noise), and trigger it only when the PR touches AIX-artifact
generation. Example GitHub Actions workflow:

```yaml
# .github/workflows/eval-gate.yml — consumer repo example.
# REQUIRED check: no allowlist, no skip mechanism. A missing receipt
# check in any mutating-step scenario must turn this red.
name: eval-gate
on:
  pull_request:
    paths:
      # AIX-artifact generation surfaces:
      - "src/aix/**"          # aix templates
      - "src/managed_block/**" # managed-block content
      - "src/doctor/**"        # doctor wording
      # plus the harness itself:
      - "tests/eval_gate.rs"
jobs:
  gate:
    runs-on: ubuntu-latest
    needs: [lint, test]   # run after lint/test, not instead of them
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - name: Run eval scenarios (must assert report.passed)
        run: cargo test --test eval_gate -- --nocapture
      - name: Receipt regression canary
        # Belt and braces: the harness above asserts; this greps the
        # harness source so deleting the receipt assertion fails even a
        # scenario set that currently passes without it.
        run: grep -q "receipt_records_terminal_outcome" tests/eval_gate.rs
```

Mark the `gate` job as a **required status check** in the repo's branch
protection rules — that is what makes it unskippable. Adjust the `paths`
filters to wherever your templates, managed-block content, and doctor
wording actually live; the invariant is: *any PR that changes what the
tool writes into user repos or tells the user must replay the scenarios.*

## HITL boundary

Wiring this gate into a consumer repo's CI **requires that repo's
maintainer**: branch protection, required status checks, and workflow
files live in their repository and under their authority. Genesis (or an
agent operating on its behalf) may draft the workflow and the harness, but
a human maintainer of the consumer repo merges and enforces it. Do not
attempt to modify another repository's CI configuration programmatically.

## Related

- [Running the Eval Tier Ladder in CI](evals-ci.md) — where this gate sits in the tier ladder
- [Creating Agent Evals](evals.md) — authoring scenarios and checks
- [The envelope contract](envelope.md) — the envelopes the receipt check validates
