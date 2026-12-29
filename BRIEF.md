# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- genesis-ntg — Epic: Agent Value Alignment — cross-cutting findings across all 7 tools (status: open; priority: 0; age: 150d)
- genesis-ntg.1 — va-l1: falsifiable value propositions across the 7 tool repos (status: open; priority: 0; age: 26d)
- genesis-ntg.2 — va-l2: behavioral charter (prohibitions, escalation, scope) for the suite (status: open; priority: 0; age: 26d)
- genesis-ntg.3 — va-l3: Goal Sandwich + prohibitions + escalation in runtime AGENTS.md (status: open; priority: 0; age: 26d)
- genesis-ntg.4 — va-l4: behavioral eval suite per tool (outcome achievement, not output shape) (status: open; priority: 0; age: 26d)
- genesis-ntg.5 — va-l4: alignment observability — drift detection + decay dashboard (status: open; priority: 0; age: 26d)
- genesis-ntg.6 — va-integration: shared vocabulary + traceability matrix + verbatim propagation (status: open; priority: 0; age: 26d)
- genesis-3ps — CI eval-gate: wire receipt check + scenario replay into downstream CI (status: open; priority: 2; age: 89d)
- genesis-8rr — ConfigFile read/write never join repo_root — cwd leak (P3a) (status: open; priority: 2; age: 26d)
- genesis-a3k — add-artifact-provenance: CI eval-gate recipe — scenario replay as merge check for AIX-artifact changes (status: open; priority: 2; age: 89d)
- genesis-aboz — ddl agents sync re-render drops SESSION-PROTOCOL span from AGENTS.md (status: open; priority: 2; age: 0d)
- genesis-b5r — P2 ledger-shrink: dulce-de-leche — burn down 279 grandfathered pretender findings (status: open; priority: 2; age: 32d)
- genesis-b5r.1 — dulce-de-leche ledger-shrink: function_lines_max (91 finding(s)) (status: open; priority: 2; age: 26d)
- genesis-b5r.10 — dulce-de-leche ledger-shrink: nesting_max (7 finding(s)) (status: open; priority: 2; age: 26d)
- genesis-b5r.11 — dulce-de-leche ledger-shrink: min_assertions+lazy_cluster+bool_cluster tail (3 finding(s)) (status: open; priority: 2; age: 26d)
(33 more omitted)

## Blocked / waiting

none

## Next / ready

- genesis-ntg — Epic: Agent Value Alignment — cross-cutting findings across all 7 tools (status: open; priority: 0; age: 150d)
- genesis-ntg.1 — va-l1: falsifiable value propositions across the 7 tool repos (status: open; priority: 0; age: 26d)
- genesis-ntg.2 — va-l2: behavioral charter (prohibitions, escalation, scope) for the suite (status: open; priority: 0; age: 26d)
- genesis-ntg.3 — va-l3: Goal Sandwich + prohibitions + escalation in runtime AGENTS.md (status: open; priority: 0; age: 26d)
- genesis-ntg.4 — va-l4: behavioral eval suite per tool (outcome achievement, not output shape) (status: open; priority: 0; age: 26d)
(41 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- d71414eec2f6b479a8bf6e679a50d73f01d4082a feat(agents): re-home all tool blocks into ddl guides via the agents-doc contract (genesis-ucv8) (2026-12-29T20:19:18Z)
- 843454582bc0e87b26eca0b5f8ea0347d7fb6825 chore(wai): session close handoff (2026-12-29T19:07:24Z)
- 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 chore(release): v0.20.0 (2026-12-29T18:55:10Z)
- 457567ada0efc5d76a3995ba2f4966178f7984d6 refactor(layout): adopt src/core + src/features so the crystal/fluid boundary is real (genesis-48q0) (2026-12-29T18:18:52Z)
- 2d52d7e874a008f5df1a7dc59bf6e83a2ff4a6fe chore(wai): session close handoff (2026-12-29T17:46:31Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 20 commits in the 14-day window link no tracker id or open work-item path: 01f4dd8b3f65016d546d201d175f04f261e81200 (fix(tools): make ddl doctor fully green (0 fail / 0 warn across 51 checks)); 108fbf5c637ee9ce44a6f22f2f86040d6eb7d042 (chore(record): nightly research snapshot); 18172be141ab352342c182b71f71395090197c41 (openspec: tick implemented tasks; with_receipt doctest uses typed evidence); 2335d9806acc27817dd1e3712664bea67e5008fa (chore(record): nightly research snapshot); 2751af72ed53e935951c9fb4c5d369e24bdfcf89 (chore: session close handoff 2026-12-23); 2d52d7e874a008f5df1a7dc59bf6e83a2ff4a6fe (chore(wai): session close handoff); 48f3810638b20dc96dccb76988e21a76ff7baac1 (artifact-contract: DeclaredArtifact is a strict single-key tag); 5c9a3938aef0cf0666fd0bbbf21b4c1371a8fab2 (openspec: revise tagged-digest, strict-artifact, typed-evidence proposals); 691882279bb403628c4ddad917838b69cc097f57 (envelope: typed receipt evidence (file/commit/command)); 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 (chore(release): v0.20.0); 843454582bc0e87b26eca0b5f8ea0347d7fb6825 (chore(wai): session close handoff); 860c2397249239507675f2a2086dfb0ebbeb6c1f (feedback: repro_hash pinned to FNV-1a 64); d04cf0a787975d7c4e82b1a6fb9592757e48661e (contracts: change-scoped contract TOMLs for the three openspec changes); d3224ce241ec811e534248f292261db7f8abc6c1 (discovery: register/unregister refuse to overwrite an unparseable manifest); da46fc15d0e3f9bb2f6fa4a95fa7d91146c8a489 (openspec: propose tagged digest, strict artifact tags, typed receipt evidence); dbcfc76213e56aa72c5fb063acd3ddaab66da0f6 (digest: algorithm-tagged Digest value; footer hash named in managed-block and aix); e9eaa75be16b1664eb23c59d98a26b6ae21354dd (contracts+docs: change-scoped contract TOMLs; lenient/strict rule; 0.18.0 release notes); fae9667ce4bb9f1fbb33fc2fefd36df18125d9e7 (openspec: archive digest, strict-artifact and typed-evidence changes); fb9fb7bd488f3973ca5a965db5a9f1d153c7b89d (beads: export add-aix-agent-stubs ticket closure); fdcf1ac613469c05b8e2ac8972e275ed584e9b70 (docs: wire digest spec page and module entries into the book; version pins to 0.18.0); spec_change_without_bead: openspec changes link no tracker id: `add-aix-agent-stubs` changed 0 days ago
- signal: orphan commits — 20 commits in the 14-day window link no tracker id or open work-item path: 01f4dd8b3f65016d546d201d175f04f261e81200 (fix(tools): make ddl doctor fully green (0 fail / 0 warn across 51 checks)); 108fbf5c637ee9ce44a6f22f2f86040d6eb7d042 (chore(record): nightly research snapshot); 18172be141ab352342c182b71f71395090197c41 (openspec: tick implemented tasks; with_receipt doctest uses typed evidence); 2335d9806acc27817dd1e3712664bea67e5008fa (chore(record): nightly research snapshot); 2751af72ed53e935951c9fb4c5d369e24bdfcf89 (chore: session close handoff 2026-12-23); 2d52d7e874a008f5df1a7dc59bf6e83a2ff4a6fe (chore(wai): session close handoff); 48f3810638b20dc96dccb76988e21a76ff7baac1 (artifact-contract: DeclaredArtifact is a strict single-key tag); 5c9a3938aef0cf0666fd0bbbf21b4c1371a8fab2 (openspec: revise tagged-digest, strict-artifact, typed-evidence proposals); 691882279bb403628c4ddad917838b69cc097f57 (envelope: typed receipt evidence (file/commit/command)); 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 (chore(release): v0.20.0); 843454582bc0e87b26eca0b5f8ea0347d7fb6825 (chore(wai): session close handoff); 860c2397249239507675f2a2086dfb0ebbeb6c1f (feedback: repro_hash pinned to FNV-1a 64); d04cf0a787975d7c4e82b1a6fb9592757e48661e (contracts: change-scoped contract TOMLs for the three openspec changes); d3224ce241ec811e534248f292261db7f8abc6c1 (discovery: register/unregister refuse to overwrite an unparseable manifest); da46fc15d0e3f9bb2f6fa4a95fa7d91146c8a489 (openspec: propose tagged digest, strict artifact tags, typed receipt evidence); dbcfc76213e56aa72c5fb063acd3ddaab66da0f6 (digest: algorithm-tagged Digest value; footer hash named in managed-block and aix); e9eaa75be16b1664eb23c59d98a26b6ae21354dd (contracts+docs: change-scoped contract TOMLs; lenient/strict rule; 0.18.0 release notes); fae9667ce4bb9f1fbb33fc2fefd36df18125d9e7 (openspec: archive digest, strict-artifact and typed-evidence changes); fb9fb7bd488f3973ca5a965db5a9f1d153c7b89d (beads: export add-aix-agent-stubs ticket closure); fdcf1ac613469c05b8e2ac8972e275ed584e9b70 (docs: wire digest spec page and module entries into the book; version pins to 0.18.0)
- signal: spec change without bead — openspec changes link no tracker id: `add-aix-agent-stubs` changed 0 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-29T20:51:21Z | fresh | none |
| git | present | 2026-12-29T20:19:18Z | fresh | none |
| openspec | present | 2026-12-29T13:54:08Z | fresh | none |
| whisper | present | 2026-11-27T19:22:03Z | stale | none |
| curation | present | 2026-11-18T21:12:09Z | stale | none |

Curation: updated_at 2026-11-18T21:12:09Z; confirmed_at none.

Freshness: generated_at 2026-12-29T20:51:50Z; per-source observed_at and staleness are listed above.
