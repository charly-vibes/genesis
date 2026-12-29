trigger: when making design or correctness assertions during development — run `dont conclude` before asserting

This guide is a stub: the full guide lives in the tool. Run `dont agents-doc` to print it.

<!-- always -->
- `dont prime --json` at session start; `dont conclude` before asserting design or correctness claims.
- Ground every claim (`dont ground` / `dont flag <id> --evidence`) before relying on it.
<!-- /always -->
<!-- ddl-guide-provenance
generator=ddl agents sync
tool=dont
version=dont 0.4.2
source=agents-doc
sha=d4d58da4d90cdec041fa992d46be7ac0a71ef9903a9525e80471eca6ae016f28
-->
