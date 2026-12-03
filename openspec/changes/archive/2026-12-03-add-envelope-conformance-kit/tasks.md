# Tasks: add-envelope-conformance-kit

Tracked as `genesis-ffc` in beads (base_commit `3bffa47`).

Meter: `just ci` and `ah check`.

## 1. Module (genesis)

- [x] 1.1 RED: `tests/conformance_shape.rs` — a genesis-shaped envelope passes
      the shape check; an envelope missing `envelope_kind` (and each other
      member in turn) fails, and the failure names the missing member.
- [x] 1.2 GREEN: `src/conformance.rs` — the shape check.
- [x] 1.3 RED: `tests/conformance_channels.rs` — an error envelope with
      `data.remediation` passes the error check and the hint check; an error
      envelope with absent or empty remediation fails the error check; an
      envelope naming no command in any channel fails the hint check; the hint
      check resolves through `genesis::evals::parse_envelope`.
- [x] 1.4 GREEN: the error-channel and hint-channel checks.
- [x] 1.5 RED: `tests/conformance_exit_codes.rs` — success envelope + exit 0
      passes; failure envelope + non-zero exit passes; failure envelope + exit
      0 fails; exit 2 with a failure envelope still passes (success/non-success
      comparison, not exact code).
- [x] 1.6 GREEN: the exit-code check.
- [x] 1.7 RED: `tests/conformance_report.rs` — one invocation reports every
      violated property (shape + error + hint + exit code all violated), and
      does not stop at the first.
- [x] 1.8 GREEN: the aggregating entry point (`assert_conforms` /
      `conformance_report`), returning every failure.
- [x] 1.9 `lib.rs`: `pub mod conformance;`

## 2. Spec (this change)

- [x] 2.1 Spec delta `specs/conformance/spec.md` (done in this change).
- [x] 2.2 On archive: deploy `openspec/specs/conformance/spec.md`.
- [x] 2.3 `.espectacular/conformance/` contract TOMLs mapped to test flags.
- [x] 2.4 `ah check` green.

## 3. Self-test (genesis)

- [x] 3.1 The kit runs against genesis's own conformance fixtures (a
      genesis-built success envelope, a genesis-built error envelope) — the
      kit cannot rot.
- [x] 3.2 A negative self-test: a deliberately malformed envelope is reported
      as non-conforming.

## 4. Downstream (optional, one ticket per repo — filed at approval)

- [x] 4.1 pretender, vampiro, wai, ddL, specodelic, whisper, espectacular,
      dont: add one conformance test **alongside** the local compatibility
      test (which keeps its domain assertions), gaining the error-channel and
      exit-code properties.

## 5. Tidy

- [x] 5.1 `just ci` green.
- [x] 5.2 `versions.ddl.toml` **minor** bump entry (new public module).
- [x] 5.3 CHANGELOG entry.
