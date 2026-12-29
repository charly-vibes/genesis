# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- testaruda-2t3n — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 43d)
- testaruda-a7ug — epic: EGRP Phase-3 pilot product repo — e2e tier + scheduled mutation CI (status: open; priority: 1; age: 18d)
- testaruda-a7ug.1 — adopt `just e2e` slice 1: fresh-clone + random-order suite probes (EGRP G12 pilot) (status: blocked; priority: 1; age: 18d)
- testaruda-a7ug.3 — adopt `just e2e` slice 2: CLI surface contract + large-repo scale probe (EGRP G11/G12 pilot) (status: blocked; priority: 1; age: 18d; blocked by: testaruda-a7ug.1)
- testaruda-fh8s — P1: Upgrade value proposition to falsifiable VP in README, AGENTS.md, openspec (status: in_progress; priority: 1; age: 32d)
- testaruda-g45m — Implement Hegel property tests (status: open; priority: 1; age: 43d; blocked by: testaruda-lsz1)
- testaruda-jink — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 34d)
- testaruda-jink.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 34d)
- testaruda-jink.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.1)
- testaruda-jink.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.5)
- testaruda-jink.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.6)
- testaruda-lsz1 — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 43d)
- testaruda-13kc — Reconcile TIA-ADAPT-018 spec drift: clojure node ids/suite kind (status: open; priority: 2; age: 29d)
- testaruda-47ws — Docs workflow fails on tag pushes: github-pages environment protection rejects tag-triggered deploys (status: open; priority: 2; age: 76d)
- testaruda-55zy — Adapter crate versions don't ride workspace releases — drift checks blind to adapter fixes (status: open; priority: 2; age: 29d)
(16 more omitted)

## Blocked / waiting

- testaruda-a7ug.3 — adopt `just e2e` slice 2: CLI surface contract + large-repo scale probe (EGRP G11/G12 pilot) (status: blocked; priority: 1; age: 18d; blocked by: testaruda-a7ug.1)
- testaruda-g45m — Implement Hegel property tests (status: open; priority: 1; age: 43d; blocked by: testaruda-lsz1)
- testaruda-jink.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.1)
- testaruda-jink.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.5)
- testaruda-jink.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 34d; blocked by: testaruda-jink.6)
(1 more omitted)

## Next / ready

- testaruda-2t3n — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 43d)
- testaruda-a7ug — epic: EGRP Phase-3 pilot product repo — e2e tier + scheduled mutation CI (status: open; priority: 1; age: 18d)
- testaruda-jink — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 34d)
- testaruda-jink.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 34d)
- testaruda-lsz1 — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 43d)
(18 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- f076635b352f83e7d670ebf7b146b2c47303093a beads: record the five agents-doc releases (wai/whisper/dont/espectacular/specodelic) (2026-12-29T21:28:02Z)
- ecf29696357e8945d9fd8da4179cc4ac06f97a0f beads: file fleet deployment gap for the agents-doc contract (genesis-hhsy) (2026-12-29T20:51:51Z)
- d71414eec2f6b479a8bf6e679a50d73f01d4082a feat(agents): re-home all tool blocks into ddl guides via the agents-doc contract (genesis-ucv8) (2026-12-29T20:19:18Z)
- 843454582bc0e87b26eca0b5f8ea0347d7fb6825 chore(wai): session close handoff (2026-12-29T19:07:24Z)
- 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 chore(release): v0.20.0 (2026-12-29T18:55:10Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 26 commits in the 14-day window link no tracker id or open work-item path: 01f4dd8b3f65016d546d201d175f04f261e81200 (fix(tools): make ddl doctor fully green (0 fail / 0 warn across 51 checks)); 108fbf5c637ee9ce44a6f22f2f86040d6eb7d042 (chore(record): nightly research snapshot); 18172be141ab352342c182b71f71395090197c41 (openspec: tick implemented tasks; with_receipt doctest uses typed evidence); 2335d9806acc27817dd1e3712664bea67e5008fa (chore(record): nightly research snapshot); 2751af72ed53e935951c9fb4c5d369e24bdfcf89 (chore: session close handoff 2026-12-23); 2d52d7e874a008f5df1a7dc59bf6e83a2ff4a6fe (chore(wai): session close handoff); 457567ada0efc5d76a3995ba2f4966178f7984d6 (refactor(layout): adopt src/core + src/features so the crystal/fluid boundary is real (genesis-48q0)); 48f3810638b20dc96dccb76988e21a76ff7baac1 (artifact-contract: DeclaredArtifact is a strict single-key tag); 5c613315e72728658cebb67c92b2108d22926b0d (fix(pretender): scope scan past Python so boundaries stop failing closed (genesis-scq2)); 5c9a3938aef0cf0666fd0bbbf21b4c1371a8fab2 (openspec: revise tagged-digest, strict-artifact, typed-evidence proposals); 691882279bb403628c4ddad917838b69cc097f57 (envelope: typed receipt evidence (file/commit/command)); 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 (chore(release): v0.20.0); 774882dbef440bb605ee00865e70db6181f1a8f8 (aix: genesis::aix::stubs agent stub lifecycle (genesis-vibes 0.19.0)); 843454582bc0e87b26eca0b5f8ea0347d7fb6825 (chore(wai): session close handoff); 860c2397249239507675f2a2086dfb0ebbeb6c1f (feedback: repro_hash pinned to FNV-1a 64); d04cf0a787975d7c4e82b1a6fb9592757e48661e (contracts: change-scoped contract TOMLs for the three openspec changes); d3224ce241ec811e534248f292261db7f8abc6c1 (discovery: register/unregister refuse to overwrite an unparseable manifest); d71414eec2f6b479a8bf6e679a50d73f01d4082a (feat(agents): re-home all tool blocks into ddl guides via the agents-doc contract (genesis-ucv8)); da46fc15d0e3f9bb2f6fa4a95fa7d91146c8a489 (openspec: propose tagged digest, strict artifact tags, typed receipt evidence); dbcfc76213e56aa72c5fb063acd3ddaab66da0f6 (digest: algorithm-tagged Digest value; footer hash named in managed-block and aix); e9eaa75be16b1664eb23c59d98a26b6ae21354dd (contracts+docs: change-scoped contract TOMLs; lenient/strict rule; 0.18.0 release notes); ecf29696357e8945d9fd8da4179cc4ac06f97a0f (beads: file fleet deployment gap for the agents-doc contract (genesis-hhsy)); f076635b352f83e7d670ebf7b146b2c47303093a (beads: record the five agents-doc releases (wai/whisper/dont/espectacular/specodelic)); fae9667ce4bb9f1fbb33fc2fefd36df18125d9e7 (openspec: archive digest, strict-artifact and typed-evidence changes); fb9fb7bd488f3973ca5a965db5a9f1d153c7b89d (beads: export add-aix-agent-stubs ticket closure); fdcf1ac613469c05b8e2ac8972e275ed584e9b70 (docs: wire digest spec page and module entries into the book; version pins to 0.18.0); spec_change_without_bead: openspec changes link no tracker id: `add-aix-agent-stubs` changed 0 days ago
- signal: orphan commits — 26 commits in the 14-day window link no tracker id or open work-item path: 01f4dd8b3f65016d546d201d175f04f261e81200 (fix(tools): make ddl doctor fully green (0 fail / 0 warn across 51 checks)); 108fbf5c637ee9ce44a6f22f2f86040d6eb7d042 (chore(record): nightly research snapshot); 18172be141ab352342c182b71f71395090197c41 (openspec: tick implemented tasks; with_receipt doctest uses typed evidence); 2335d9806acc27817dd1e3712664bea67e5008fa (chore(record): nightly research snapshot); 2751af72ed53e935951c9fb4c5d369e24bdfcf89 (chore: session close handoff 2026-12-23); 2d52d7e874a008f5df1a7dc59bf6e83a2ff4a6fe (chore(wai): session close handoff); 457567ada0efc5d76a3995ba2f4966178f7984d6 (refactor(layout): adopt src/core + src/features so the crystal/fluid boundary is real (genesis-48q0)); 48f3810638b20dc96dccb76988e21a76ff7baac1 (artifact-contract: DeclaredArtifact is a strict single-key tag); 5c613315e72728658cebb67c92b2108d22926b0d (fix(pretender): scope scan past Python so boundaries stop failing closed (genesis-scq2)); 5c9a3938aef0cf0666fd0bbbf21b4c1371a8fab2 (openspec: revise tagged-digest, strict-artifact, typed-evidence proposals); 691882279bb403628c4ddad917838b69cc097f57 (envelope: typed receipt evidence (file/commit/command)); 6d88657b3b5910b1b5d7bc0ed2b1fcc78e171256 (chore(release): v0.20.0); 774882dbef440bb605ee00865e70db6181f1a8f8 (aix: genesis::aix::stubs agent stub lifecycle (genesis-vibes 0.19.0)); 843454582bc0e87b26eca0b5f8ea0347d7fb6825 (chore(wai): session close handoff); 860c2397249239507675f2a2086dfb0ebbeb6c1f (feedback: repro_hash pinned to FNV-1a 64); d04cf0a787975d7c4e82b1a6fb9592757e48661e (contracts: change-scoped contract TOMLs for the three openspec changes); d3224ce241ec811e534248f292261db7f8abc6c1 (discovery: register/unregister refuse to overwrite an unparseable manifest); d71414eec2f6b479a8bf6e679a50d73f01d4082a (feat(agents): re-home all tool blocks into ddl guides via the agents-doc contract (genesis-ucv8)); da46fc15d0e3f9bb2f6fa4a95fa7d91146c8a489 (openspec: propose tagged digest, strict artifact tags, typed receipt evidence); dbcfc76213e56aa72c5fb063acd3ddaab66da0f6 (digest: algorithm-tagged Digest value; footer hash named in managed-block and aix); e9eaa75be16b1664eb23c59d98a26b6ae21354dd (contracts+docs: change-scoped contract TOMLs; lenient/strict rule; 0.18.0 release notes); ecf29696357e8945d9fd8da4179cc4ac06f97a0f (beads: file fleet deployment gap for the agents-doc contract (genesis-hhsy)); f076635b352f83e7d670ebf7b146b2c47303093a (beads: record the five agents-doc releases (wai/whisper/dont/espectacular/specodelic)); fae9667ce4bb9f1fbb33fc2fefd36df18125d9e7 (openspec: archive digest, strict-artifact and typed-evidence changes); fb9fb7bd488f3973ca5a965db5a9f1d153c7b89d (beads: export add-aix-agent-stubs ticket closure); fdcf1ac613469c05b8e2ac8972e275ed584e9b70 (docs: wire digest spec page and module entries into the book; version pins to 0.18.0)
- signal: spec change without bead — openspec changes link no tracker id: `add-aix-agent-stubs` changed 0 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-29T23:24:15Z | fresh | none |
| git | present | 2026-12-29T21:28:02Z | fresh | none |
| openspec | present | 2026-12-29T13:54:08Z | fresh | none |
| whisper | present | 2026-11-27T19:22:03Z | stale | none |
| curation | present | 2026-11-18T21:12:09Z | stale | none |

Curation: updated_at 2026-11-18T21:12:09Z; confirmed_at none.

Freshness: generated_at 2026-12-29T23:25:51Z; per-source observed_at and staleness are listed above.
