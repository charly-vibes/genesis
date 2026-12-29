//! Tree content snapshots for regeneration-idempotence assertions.
//!
//! [`TreeSnapshot`] captures `path → content hash` for every file under a
//! root (`.git` ignored, path-ordered), so a caller can run a generator
//! twice and assert the second run produced the same bytes as the first.
//! Hashing reuses the provenance-footer hasher family
//! ([`content_sha8`](crate::core::managed_block::content_sha8) /
//! [`bytes_sha8`](crate::core::managed_block::bytes_sha8), one pinned FNV-1a
//! implementation) — no second hash implementation in the crate.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use crate::core::managed_block::bytes_sha8;

/// How many bytes a failure excerpt shows at most.
const EXCERPT_MAX_BYTES: usize = 160;
/// How many lines a failure excerpt shows at most.
const EXCERPT_MAX_LINES: usize = 3;

/// Placeholder hash/excerpt for a file present in only one snapshot.
const ABSENT: &str = "<absent>";

/// Content snapshot of a fixture tree: relative path → content hash.
///
/// Entries are ordered by relative path (`BTreeMap`), so iteration and
/// diff output are deterministic regardless of directory-walk order.
/// `.git` directories are ignored, so a generator that commits does not
/// trip the comparison; modification times are never observed, so a
/// generator that legitimately touches files is not a false positive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeSnapshot {
    /// Relative path → truncated content hash (8 hex chars).
    hashes: BTreeMap<PathBuf, String>,
    /// Relative path → full content, kept only to bound excerpts on
    /// divergence. Never compared.
    contents: BTreeMap<PathBuf, String>,
}

/// First divergence between two snapshots, in path order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeDivergence {
    /// Relative path of the first differing (or missing/extra) file.
    pub path: PathBuf,
    /// Hash of the file in the first snapshot (`"<absent>"` when the file
    /// exists only in the second).
    pub before: String,
    /// Hash of the file in the second snapshot (`"<absent>"` when the file
    /// exists only in the first).
    pub after: String,
    /// Bounded excerpt of the first snapshot's content.
    pub before_excerpt: String,
    /// Bounded excerpt of the second snapshot's content.
    pub after_excerpt: String,
}

impl TreeSnapshot {
    /// Snapshot every file under `root`, relative paths, `.git` ignored.
    ///
    /// Files that are not valid UTF-8 are hashed through a lossy
    /// conversion; fixture trees are text and this only affects hashing of
    /// binary content, never detection of a changed byte.
    pub fn capture(root: &Path) -> io::Result<TreeSnapshot> {
        let mut hashes = BTreeMap::new();
        let mut contents = BTreeMap::new();
        capture_dir(root, root, &mut hashes, &mut contents)?;
        Ok(TreeSnapshot { hashes, contents })
    }

    /// The captured `relative path → hash` map, path-ordered.
    pub fn hashes(&self) -> &BTreeMap<PathBuf, String> {
        &self.hashes
    }

    /// First difference between `self` and `other`, in path order.
    ///
    /// Returns `None` when the two snapshots are byte-identical over all
    /// observed files.
    pub fn diff(&self, other: &TreeSnapshot) -> Option<TreeDivergence> {
        for path in union_paths(&self.hashes, &other.hashes) {
            let before = self.hashes.get(&path);
            let after = other.hashes.get(&path);
            if before != after {
                return Some(self.divergence(other, &path, before, after));
            }
        }
        None
    }

    /// Build the divergence record for one differing path, using each
    /// snapshot's stored content to bound the excerpts.
    fn divergence(
        &self,
        other: &TreeSnapshot,
        path: &Path,
        before: Option<&String>,
        after: Option<&String>,
    ) -> TreeDivergence {
        TreeDivergence {
            path: path.to_path_buf(),
            before: before.cloned().unwrap_or_else(|| ABSENT.to_string()),
            after: after.cloned().unwrap_or_else(|| ABSENT.to_string()),
            before_excerpt: excerpt_of(&self.contents, path, before),
            after_excerpt: excerpt_of(&other.contents, path, after),
        }
    }
}

/// Sorted union of two path-ordered maps' keys.
fn union_paths(a: &BTreeMap<PathBuf, String>, b: &BTreeMap<PathBuf, String>) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = a.keys().chain(b.keys()).cloned().collect();
    paths.sort();
    paths.dedup();
    paths
}

/// Bounded excerpt for one side of a divergence: the snapshot's stored
/// content when the file exists in that snapshot, `<absent>` otherwise.
fn excerpt_of(contents: &BTreeMap<PathBuf, String>, path: &Path, hash: Option<&String>) -> String {
    let content = hash.map(|_| contents.get(path).cloned().unwrap_or_default());
    content
        .as_deref()
        .map(bounded_excerpt)
        .unwrap_or_else(|| ABSENT.to_string())
}

/// Recursively capture files under `dir`, paths relative to `root`.
fn capture_dir(
    root: &Path,
    dir: &Path,
    hashes: &mut BTreeMap<PathBuf, String>,
    contents: &mut BTreeMap<PathBuf, String>,
) -> io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        capture_entry(root, &entry.path(), hashes, contents)?;
    }
    Ok(())
}

/// Capture one directory-walk entry: skip `.git`, recurse into
/// directories, hash files.
fn capture_entry(
    root: &Path,
    path: &Path,
    hashes: &mut BTreeMap<PathBuf, String>,
    contents: &mut BTreeMap<PathBuf, String>,
) -> io::Result<()> {
    if path.file_name().and_then(|n| n.to_str()) == Some(".git") && path.is_dir() {
        return Ok(());
    }
    if path.is_dir() {
        return capture_dir(root, path, hashes, contents);
    }
    if path.is_file() {
        capture_file(root, path, hashes, contents)?;
    }
    Ok(())
}

/// Hash and store one file's content under its root-relative path.
fn capture_file(
    root: &Path,
    path: &Path,
    hashes: &mut BTreeMap<PathBuf, String>,
    contents: &mut BTreeMap<PathBuf, String>,
) -> io::Result<()> {
    let rel = path
        .strip_prefix(root)
        .map(Path::to_path_buf)
        .unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read(path)?;
    let text = String::from_utf8_lossy(&content).into_owned();
    hashes.insert(rel.clone(), bytes_sha8(text.as_bytes()));
    contents.insert(rel, text);
    Ok(())
}

/// Bounded excerpt of differing content: first lines, capped in bytes.
fn bounded_excerpt(content: &str) -> String {
    let mut excerpt = content
        .lines()
        .take(EXCERPT_MAX_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    if excerpt.chars().count() > EXCERPT_MAX_BYTES {
        let cut: String = excerpt.chars().take(EXCERPT_MAX_BYTES).collect();
        excerpt = format!("{cut}…");
    }
    excerpt
}
