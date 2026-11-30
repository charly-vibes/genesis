//! Integration tests for the regeneration-idempotence harness
//! (add-regeneration-idempotence-harness §1–2): `TreeSnapshot`
//! determinism and `Fixture::assert_regeneration_idempotent`.

// pretender: role=test

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use genesis::fixture::{Fixture, TreeSnapshot};

/// Contextful unwrap for integration tests (testutil is crate-private).
fn req<T, E: std::fmt::Debug>(result: Result<T, E>, why: &str) -> T {
    result.unwrap_or_else(|e| panic!("{why}: {e:?}"))
}

fn build_fixture(files: &[(&str, &str)]) -> Fixture {
    let mut builder = Fixture::new();
    for (path, content) in files {
        builder = builder.with_file(path, content);
    }
    req(builder.build(), "build fixture")
}

/// Capture a fixture's snapshot for direct inspection.
fn snap(fixture: &Fixture) -> TreeSnapshot {
    req(
        TreeSnapshot::capture(fixture.root()),
        "snapshot fixture tree",
    )
}

fn write(fixture: &Fixture, relative: &str, content: &str) {
    let path = fixture.path(relative);
    if let Some(parent) = path.parent() {
        req(std::fs::create_dir_all(parent), "create parent");
    }
    req(std::fs::write(path, content), "write file");
}

/// Change a file's mtime without touching its content.
fn touch(path: &Path) {
    req(
        std::fs::File::options()
            .write(true)
            .open(path)
            .and_then(|f| {
                f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(7))
            }),
        "touch file",
    );
}

// ── TreeSnapshot (tasks 1.1 / 1.2) ────────────────────────────────

/// Two captures of an unchanged tree are identical, and paths iterate in
/// sorted order regardless of directory-walk order.
#[test]
fn snapshot_is_deterministic_and_path_ordered() {
    let fixture = build_fixture(&[("b.txt", "b"), ("a/nested.txt", "n"), ("a.txt", "a")]);
    let first = snap(&fixture);
    let second = snap(&fixture);
    assert_eq!(first, second, "unchanged tree must snapshot identically");

    let paths: Vec<std::path::PathBuf> = first.hashes().keys().cloned().collect();
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(paths, sorted, "snapshot paths must be path-ordered");
    assert_eq!(
        paths,
        vec![
            std::path::PathBuf::from("a/nested.txt"),
            std::path::PathBuf::from("a.txt"),
            std::path::PathBuf::from("b.txt"),
        ],
        "snapshot must cover every file under the root"
    );
}

/// A rewritten byte changes exactly one entry; a touched-but-unchanged file
/// changes nothing.
#[test]
fn snapshot_diff_detects_only_rewritten_bytes() {
    let fixture = build_fixture(&[("changed.txt", "one"), ("touched.txt", "same")]);
    let before = snap(&fixture);

    write(&fixture, "changed.txt", "two");
    // Touch mtime without changing content.
    let touched_path = fixture.path("touched.txt");
    touch(&touched_path);

    let after = snap(&fixture);
    let divergence = req(
        before.diff(&after).ok_or("no divergence"),
        "rewritten byte must be detected",
    );
    assert_eq!(
        divergence.path,
        Path::new("changed.txt"),
        "exactly the rewritten file must differ"
    );
    assert_ne!(divergence.before, divergence.after, "both hashes reported");

    // A touched-but-unchanged tree (no rewrite at all) is identical.
    let untouched_before = snap(&fixture);
    touch(&touched_path);
    assert_eq!(
        untouched_before.diff(&snap(&fixture)),
        None,
        "mtime-only change must not appear in the snapshot"
    );
}

/// `.git` directories are ignored, so a generator that commits does not
/// trip the comparison.
#[test]
fn snapshot_ignores_git_directory() {
    let fixture = build_fixture(&[("tracked.txt", "one")]);
    let git_dir = fixture.path(".git");
    req(std::fs::create_dir_all(&git_dir), "create .git");
    req(
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n"),
        "write HEAD",
    );

    let before = snap(&fixture);
    assert!(
        !before.hashes().keys().any(|p| p.starts_with(".git")),
        ".git contents must not be snapshotted"
    );

    // A changed .git file does not count as divergence.
    req(
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/other\n"),
        "rewrite HEAD",
    );
    let after = snap(&fixture);
    assert_eq!(
        before.diff(&after),
        None,
        ".git-only changes must be ignored"
    );
}

// ── assert_regeneration_idempotent (tasks 2.1 / 2.2) ─────────────

/// An idempotent generator — one that rewrites files with identical bytes
/// on every run — passes.
#[test]
fn idempotent_generator_passes() {
    let fixture = build_fixture(&[("out.txt", "")]);
    let generator = |f: &Fixture| {
        // Rewrites on every run, but always with the same bytes.
        write(f, "out.txt", "stable\n");
    };
    fixture.assert_regeneration_idempotent(generator);
    fixture.assert_file_contains("out.txt", "stable");
    assert_eq!(
        snap(&fixture).diff(&snap(&fixture)),
        None,
        "stable tree must diff clean after the passing run"
    );
}

/// A deliberately non-converging generator (appends a line each run) fails,
/// naming the artifact and both hashes.
#[test]
fn non_converging_generator_fails_naming_artifact_and_hashes() {
    let fixture = build_fixture(&[("log.txt", "")]);
    let generator = |f: &Fixture| {
        let path = f.path("log.txt");
        let mut content = std::fs::read_to_string(&path).unwrap_or_default();
        content.push_str("appended\n");
        req(std::fs::write(&path, content), "append line");
    };

    let result = catch_unwind(AssertUnwindSafe(|| {
        fixture.assert_regeneration_idempotent(generator);
    }));
    let payload = req(
        result.err().ok_or("non-converging generator must fail"),
        "non-converging generator must fail",
    );
    let message = panic_message(payload);
    assert!(
        message.contains("log.txt"),
        "failure must name the artifact: {message}"
    );
    assert!(
        message.contains("before hash:") && message.contains("after hash:"),
        "failure must report both hashes: {message}"
    );
    assert!(
        message.contains("appended"),
        "failure must include a bounded excerpt: {message}"
    );
}

/// A generator that converges only after its first run passes with
/// `warm_up(1)` but fails with the default warm-up of zero.
#[test]
fn warm_up_generator_passes_only_with_warm_up() {
    let generator = |f: &Fixture| {
        let path = f.path("marker.txt");
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        // Converges on its second pass: the first run opens the block,
        // the second finishes it, later runs leave the file alone.
        if content.is_empty() {
            req(std::fs::write(&path, "<!-- M:START -->\n"), "open block");
        } else if content.ends_with("<!-- M:START -->\n") {
            req(
                std::fs::write(&path, format!("{content}body\n<!-- M:END -->\n")),
                "close block",
            );
        }
    };

    let cold = Fixture::new().with_file("marker.txt", "").build();
    let cold = req(cold, "build fixture");
    let result = catch_unwind(AssertUnwindSafe(|| {
        cold.assert_regeneration_idempotent(generator);
    }));
    assert!(
        result.is_err(),
        "warm-up-1 generator must fail with the default warm-up of zero"
    );

    let warm = Fixture::new().with_file("marker.txt", "").build();
    let warm = req(warm, "build fixture");
    warm.assert_regeneration_idempotent_with_warmup(generator, 1);
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "unknown panic payload".to_string())
}
