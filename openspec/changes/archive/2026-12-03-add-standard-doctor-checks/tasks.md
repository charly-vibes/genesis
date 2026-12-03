# Tasks: add-standard-doctor-checks

Tracked as `genesis-ykp` in beads (base_commit `3bffa47`).

Meter: `just ci` and `ah check`.

## 1. Result vocabulary (genesis::doctor)

- [x] 1.1 RED: `tests/doctor_not_applicable.rs` — a result state for "not
      applicable" exists; it serializes distinctly from healthy/advisory and
      from a failure; a report containing one renders it distinctly; a
      consumer reading an *unrecognized* state reports neither a failure nor
      health.
- [x] 1.2 GREEN: extend the result type in `src/doctor/check.rs` with the
      not-applicable state; the existing severity vocabulary is unchanged.

## 2. Standard battery (genesis::doctor::standard)

- [x] 2.1 RED: `tests/doctor_standard_config.rs` — config path exists and
      parses → valid; config path missing → failure naming the file; config
      path not configured → not-applicable.
- [x] 2.2 GREEN: the config check.
- [x] 2.3 RED: `tests/doctor_standard_repo.rs` — inside a Git repository →
      healthy; outside → failure naming the condition.
- [x] 2.4 GREEN: the Git-repository check (uses `genesis::git::repo_root`).
- [x] 2.5 RED: `tests/doctor_standard_blocks.rs` — a configured block whose
      content matches → healthy; a drifted block → failure naming the block; no
      configured blocks → not-applicable.
- [x] 2.6 GREEN: the managed-block drift check (uses `genesis::managed_block`).
- [x] 2.7 RED: `tests/doctor_standard_ci.rs` — configured workflow present →
      healthy; missing → failure naming the workflow; not configured →
      not-applicable.
- [x] 2.8 GREEN: the CI-workflow check.
- [x] 2.9 RED: `tests/doctor_standard_battery.rs` — the battery enumerates
      exactly the four standard checks; a report from a partially configured
      battery distinguishes applicable from not-applicable rows.
- [x] 2.10 GREEN: `src/doctor/standard.rs` — the battery constructor.
- [x] 2.11 `src/doctor.rs`: `pub mod standard;`

## 3. Status bridge

- [x] 3.1 RED: `tests/doctor_status_bridge.rs` — a doctor runner registered
      with the shared status builder contributes its findings; a
      not-applicable row produces no failure item; severity is preserved.
- [x] 3.2 GREEN: the bridge carries the new state (extend
      `src/status/bridge.rs`).

## 4. Spec (this change)

- [x] 4.1 Spec delta `specs/doctor/spec.md` (done in this change).
- [x] 4.2 On archive: deploy `openspec/specs/doctor/spec.md`.
- [x] 4.3 `.espectacular/doctor/` contract TOMLs mapped to test flags.
- [x] 4.4 `ah check` green.

## 5. Downstream (optional, one ticket per repo — filed at approval)

- [x] 5.1 wai, dont, ddL, vampiro, pretender, espectacular, specodelic,
      whisper, gently: adopt the standard checks their tool configures,
      keeping their domain checks.
- [x] 5.2 Consumers of serialized doctor reports (ddL's diagnostics report,
      evallerina's tool-shape checks) tolerate the new state.

## 6. Tidy

- [x] 6.1 `just ci` green.
- [x] 6.2 `versions.ddl.toml` **minor** bump entry (new public module and a
      new result state).
- [x] 6.3 CHANGELOG entry.
