//! Regeneration-idempotence assertions for [`Fixture`].
//!
//! Split out of the fixture root so the builder and its accessors stay
//! within the file/function size gates. The public API and failure format
//! are unchanged: [`Fixture::assert_regeneration_idempotent`] and
//! [`Fixture::assert_regeneration_idempotent_with_warmup`] remain inherent
//! methods on `Fixture`.

use super::Fixture;
use super::snapshot::{TreeDivergence, TreeSnapshot};

impl Fixture {
    /// Assert that a caller-supplied generator is idempotent over this
    /// fixture's tree: running it twice produces the same bytes as running
    /// it once.
    ///
    /// Runs `generator`, snapshots the tree (content hashes, `.git`
    /// ignored, modification times never observed), runs it again, and
    /// fails naming the first differing path with both content hashes and
    /// bounded excerpts. Zero warm-up runs.
    ///
    /// Opt-in per generator: absence of this assertion is not a finding —
    /// a generator with an intentionally incremental file simply does not
    /// assert it. The check proves convergence, not correctness of the
    /// converged content.
    pub fn assert_regeneration_idempotent<G>(&self, generator: G)
    where
        G: FnMut(&Fixture),
    {
        self.assert_regeneration_idempotent_with_warmup(generator, 0);
    }

    /// Same assertion with a declared warm-up: the generator runs
    /// `warm_up` times before the compared snapshots are taken, so a
    /// generator that converges only after its first run (e.g. a one-time
    /// migration that adds a missing block) is expressible without
    /// weakening the property.
    pub fn assert_regeneration_idempotent_with_warmup<G>(&self, mut generator: G, warm_up: usize)
    where
        G: FnMut(&Fixture),
    {
        for _ in 0..warm_up {
            generator(self);
        }
        let before = regenerate_and_snapshot(self, &mut generator, "before regeneration");
        let after = regenerate_and_snapshot(self, &mut generator, "after regeneration");
        if let Some(divergence) = before.diff(&after) {
            fail_not_idempotent(&divergence);
        }
    }
}

/// Run the generator once against the fixture, then snapshot the tree.
///
/// The first compared call establishes the tree state; the assertion
/// compares the SECOND call against it ("runs twice, diffs"), so creating
/// a file from an empty tree is not itself a divergence.
fn regenerate_and_snapshot<G>(fixture: &Fixture, generator: &mut G, stage: &str) -> TreeSnapshot
where
    G: FnMut(&Fixture),
{
    generator(fixture);
    TreeSnapshot::capture(&fixture.root)
        .unwrap_or_else(|e| panic!("snapshot fixture tree {stage}: {e:?}"))
}

/// Panic with the frozen idempotence-failure format: artifact path,
/// before/after hashes, and bounded excerpts.
fn fail_not_idempotent(divergence: &TreeDivergence) -> ! {
    panic!(
        "generator is not idempotent: file '{}' changed on regeneration\n  \
         before hash: {}\n  after hash:  {}\n  before excerpt: {}\n  \
         after excerpt:  {}",
        divergence.path.display(),
        divergence.before,
        divergence.after,
        divergence.before_excerpt,
        divergence.after_excerpt,
    );
}
