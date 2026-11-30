# Declaring an Artifact Contract

**TL;DR:** Implement the `ArtifactContract` trait (or add a `contract` entry to
`.genesis/tools.toml`) to declare which artifacts your tool reads, which it
writes, and what its outputs are derived from — and let the suite report who
produces what and what makes it stale.

## Context & Prerequisites

This guide covers the declaration side of artifact contracts. Before starting,
ensure you have:

- Added `genesis` to your `Cargo.toml`
- An `init` command that calls [`register_with_contract`][discovery]
- A working CLI (see [Building a CLI with Guide](guide.md))

**The boundary rule:** declaration lives in your tool; enforcement is the
orchestrator's job. A contract is static data — every method returns declared
values and nothing touches the filesystem, so contracts are hermetic and
testable without a repo. Only the orchestrator sees the whole fleet (all
registered tools in the manifest), so only it can compare declared producers
against actual writes. Genesis reports what the declarations say; it does not
resolve or enforce fleet-wide.

## Implementing the trait

The `ArtifactContract` trait has three methods, all defaulted to empty:

```rust
use genesis::artifact_contract::{ArtifactContract, DeclaredArtifact};

struct Wai;

impl ArtifactContract for Wai {
    fn produces(&self) -> &[DeclaredArtifact] {
        &[DeclaredArtifact::Path("docs/api.md".into())]
    }
}
```

- `consumes` — artifacts the tool reads.
- `produces` — artifacts the tool writes.
- `derived_from` — for each produced artifact, what it is derived from. This
  is the edge that answers "what makes this stale".

Every method defaults to empty, so a tool adopts the trait in one line without
declaring anything. That emptiness is then explicit and reportable: the suite
linter emits a `no-contract` advisory for a registered tool that declares
nothing. The tool stays usable.

## Paths and symbols

`DeclaredArtifact` is either a literal repo-relative path or a symbolic name
for prose artifacts that do not have one canonical path per repo (managed
blocks, generated docs, exports):

```rust
let path = DeclaredArtifact::Path("docs/api.md".into());
let symbol = DeclaredArtifact::Symbol("agents-md-block".into());
```

The two forms are distinct variants, so mixed comparison is impossible at the
type level: a symbol and a path carrying the same text never compare equal.
Duplicate detection and cycle detection therefore compare like with like — a
`duplicate-producer` finding only fires between two same-kind declarations.
Whether a declared symbol resolves to a real path is decided by the
orchestrator, not by genesis.

## The manifest entry

Contracts ride the existing `.genesis/tools.toml` manifest — no new loader or
format. Each artifact entry is a table with exactly one key:

```toml
[tools.wai]
description = "API docs generator"
detector = { type = "directory", path = ".wai" }
version = "0.6.1"

[tools.wai.contract]
version = "0.6.1"
produces = [
    { path = "docs/api.md" },
    { symbol = "agents-md-block" },
]
consumes = [{ path = "src/lib.rs" }]
derived_from = [{ path = "src/lib.rs" }]
```

A manifest predating contracts parses unchanged — absent `contract` sections
stay backward compatible. A malformed entry (both keys, neither, or empty
text) is a labeled error naming the tool and the entry, e.g.
`tools.wai.contract.produces[0]: malformed artifact entry … — expected
`{ path = "…" }` or `{ symbol = "…" }``, not a bare deserializer message.

## Stamping the version at registration

Call `register_with_contract` during `init`; it stamps the writing tool's
version onto the contract (a contract that already carries a stamp keeps it):

```rust
use genesis::discovery::register_with_contract;
use genesis::artifact_contract::ContractDef;
use genesis::artifact_contract::DeclaredArtifact;

let contract = ContractDef {
    consumes: vec![DeclaredArtifact::Path("src/lib.rs".into())],
    produces: vec![
        DeclaredArtifact::Path("docs/api.md".into()),
        DeclaredArtifact::Symbol("agents-md-block".into()),
    ],
    derived_from: vec![DeclaredArtifact::Path("src/lib.rs".into())],
    ..Default::default()
};

register_with_contract(
    &project_root,
    "wai",
    "API docs generator",
    "directory",
    ".wai",
    Some(env!("CARGO_PKG_VERSION")),
    Some(contract),
)?;
```

## What the checks report

All findings come from declarations alone — no filesystem probing.

| Finding | Meaning | Severity |
| :--- | :--- | :--- |
| `no-contract` | A registered tool declares nothing | Advisory |
| `duplicate-producer` | Two tools declare the same artifact as produced (same kind) | Finding |
| `dangling-consumer` | A declared consumed artifact no registered tool produces | `doctor` finding |
| `stale-contract` | The contract's recorded version does not match the installed tool version | Finding |
| `derivation-cycle` | `derived_from` edges form a cycle | Finding |

### Staleness

The declaration is itself a derived artifact: it was written by a specific
version of the tool's code and can outlive that code. The manifest entry
records the version that wrote it, and `stale-contract` fires when the
recorded version does not match the installed tool's version, naming both. An
entry with no recorded version is also stale — absence is not a pass. A
matching version is silent.

### Derivation cycles

`derived_from` edges must form a directed acyclic graph over the declared
names. Detection runs over names only, without resolution, so a symbol that
would resolve to a path elsewhere is never coerced. An acyclic chain is not an
error; a cycle is reported with its members in edge order.

### Absence of a declaration

A tool with no `contract` entry is reported (`no-contract`), never an error.
Declaring nothing keeps the gap visible instead of papered over.

## The honest boundary

These checks answer "who does the declarations say produces this", "who
consumes it", and "what does it say makes it stale". They do not verify that
the declarations match behavior: comparing declared producers against actual
writes, resolving symbols to paths, and resolving freshness across the fleet
happen where the whole fleet is visible — in the orchestrator. Genesis
converges and declares; it does not resolve or enforce fleet-wide.

## Troubleshooting: Common Fail-States

| Symptom | Cause | Fix |
| :--- | :--- | :--- |
| `no-contract` for your tool | Registered without a contract, or the trait impl is empty | Declare artifacts in the trait impl or pass a `ContractDef` to `register_with_contract` |
| `stale-contract` after upgrading your tool | The manifest entry records an older version | Re-run your tool's `init` to re-register with the current version |
| Labeled parse error on `tools.toml` | A contract artifact entry has both/neither of `path`/`symbol`, or empty text | Use exactly one key per entry: `{ path = "…" }` or `{ symbol = "…" }` |
| `dangling-consumer` for an artifact you do produce | The producing tool is not registered in the manifest | Register the producing tool, or check the kind matches (path vs symbol) |
| `duplicate-producer` naming your tool | Another registered tool declares the same artifact as produced | Drop it from one tool's `produces`, or make one a `Symbol` if it genuinely has no canonical path |

## Further Exploration

- [Adding a DoctorCheck](doctor.md) — how `DanglingConsumer` plugs into `doctor`
- [Module Reference](../reference/modules.md) — full `ArtifactContract` API
- [Architecture](../explanation/architecture.md) — why checks read the manifest, not the code

[discovery]: ../reference/modules.md
