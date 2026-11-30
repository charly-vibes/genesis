# Writing Tests with Fixture

**TL;DR:** Use `Fixture::new()` to create temporary scratch directories with markers, config files, and git initialization for integration tests.

## Context & Prerequisites

This guide explains how to use the `fixture` module for test scratch environments. Before starting, ensure you have:

- Added `genesis-vibes` to your `Cargo.toml` (dev-dependencies is fine)
- A tool that operates on a project directory

## Creating a basic fixture

Build a temporary directory with markers and files:

```rust
use genesis::fixture::Fixture;

#[test]
fn test_detects_marker() {
    let fixture = Fixture::new()
        .with_marker(".my-tool")
        .with_file("config.toml", "key = \"value\"\n")
        .build()
        .expect("build fixture");

    // The fixture path is a real temp directory
    assert!(fixture.path(".my-tool").exists());
    assert!(fixture.path("config.toml").exists());

    // Contents match
    let contents = std::fs::read_to_string(fixture.path("config.toml")).unwrap();
    assert_eq!(contents, "key = \"value\"\n");
}
```

## Adding git initialization

Use `with_git_init()` to set up a git repo for commands that detect git state:

```rust
let fixture = Fixture::new()
    .with_marker(".wai")
    .with_git_init()
    .build()
    .expect("build fixture");

assert!(fixture.path(".git").exists());
```

## Running commands inside the fixture

Use `Fixture::run()` to execute a command with the fixture as the working directory:

```rust
#[test]
fn test_tool_init() {
    let fixture = Fixture::new()
        .build()
        .expect("build fixture");

    let output = fixture.run("my-tool", &["init"])
        .expect("run my-tool init");

    assert!(output.status.success());
    assert!(fixture.path(".my-tool/config.toml").exists());
}
```

## Writing TOML configs

Use `with_toml()` to write a serializable struct as a TOML file:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct ToolConfig {
    name: String,
    enabled: bool,
}

#[test]
fn test_reads_config() {
    let fixture = Fixture::new()
        .with_toml("my-tool.toml", &ToolConfig {
            name: "test".into(),
            enabled: true,
        })
        .build()
        .expect("build fixture");

    assert!(fixture.path("my-tool.toml").exists());
}
```

## Verifying fixture contents

Check that the fixture has the expected structure using standard Rust assertions:

```rust
let fixture = Fixture::new()
    .with_marker(".wai")
    .with_file("data.txt", "hello")
    .build()?;

assert!(fixture.path(".wai").exists());
assert!(fixture.path("data.txt").exists());
```

> **Note:** The fixture directory is automatically cleaned up when the `Fixture`
> value is dropped (it uses `tempfile::TempDir` internally).

## Asserting idempotence

If your generator writes into the fixture, assert that re-running it converges:

```rust
use genesis::fixture::Fixture;

#[test]
fn test_generator_is_idempotent() {
    let fixture = Fixture::new()
        .with_marker(".my-tool")
        .build()
        .expect("build fixture");

    fixture.assert_regeneration_idempotent(|fixture| {
        // Run your generator here, e.g. fixture.run("my-tool", &["sync"])
        // or direct calls into the library API.
    });
}
```

The assertion runs the generator, snapshots the tree, runs it again, and
snapshots again. The tree snapshot compares content hashes, not mtimes, so a
generator that legitimately touches files does not trip it; `.git` directories
are ignored, so a generator that commits does not either.

Some generators converge only after their first pass — a one-time migration
that adds a missing block, for example. Declare the warm-up rather than
weakening the property:

```rust
fixture.assert_regeneration_idempotent_with_warmup(|fixture| {
    // ... generator ...
}, 1);
```

With a warm-up of 1, the generator runs once before the two compared runs, so
"converges after one warm-up" is expressible and anything after that must be
byte-stable.

When the assertion fails, the panic names the first differing path in path
order, shows the content hash before and after, and a bounded excerpt of both
contents (at most 3 lines / 160 bytes), so the rewritten byte is usually
visible without re-running anything.

The snapshot primitive itself is `genesis::fixture::TreeSnapshot`: a
path-ordered map of relative path → content hash. Entries are ordered by
relative path, so diff output is deterministic regardless of directory-walk
order. Hashing reuses the same pinned hasher as the provenance footer — there
is no second hash implementation in the crate.

### BlockInjector's per-injection guarantee

`BlockInjector::inject` is idempotent per injection, not per process:

- Injecting identical block content twice leaves the file byte-identical
  after the first injection — the block is spliced in place, never appended
  or duplicated.
- Injecting changed content twice yields the second content once (one block
  body), not a concatenation of both.

This is weaker than process-level idempotence and is the guarantee the module
can honestly make. You can prove it for your own generator with the assertion
above.

### What this proves, and what it does not

The assertion proves **convergence**: running the generator again changes
nothing. It does not prove the converged content is *correct*. A generator
that writes the wrong config the same way every time converges and passes.
Correctness of the generated content stays with your regular assertions on
file contents.

## Troubleshooting: Common Fail-States

| Symptom | Cause | Fix |
| :--- | :--- | :--- |
| Fixture build fails with "EmptyCommand" | `Fixture::run()` called with empty program | Pass a program name as the first argument |
| `with_git_init()` fails | `git` not installed in test environment | Install git or use `Fixture::new()` without git init |
| Temp directory not cleaned up after test | Test panics before Fixture is dropped | Use `Fixture` in a test that doesn't panic, or wrap in `std::panic::catch_unwind` |

## Further Exploration

- [Module Reference](../reference/modules.md) — full `Fixture` API