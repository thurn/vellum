//! The round's meter must forward the second selection to the build manager.

use super::*;
use crate::checks::{BatchCallbacks, tests::nextest_batches};
use crate::land::TestTrees;
use crate::tip::work::{CheckTipWork, RoundTree, TreeWait};
use ignite_core::ids::TreeId;

#[test]
fn a_metered_train_builds_both_claimed_packages_once_on_the_leased_tree() {
    let (ctx, checks, launches) = nextest_batches();
    let (_, ctx) = meter::Meter::start(&ctx, None);
    let work = CheckTipWork {
        checks,
        trees: Arc::new(TestTrees::default()),
        landing_trees: 1,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    };
    let batches = [
        (5, vec![name("rs:core::a")]),
        (2, vec![name("rs:cards::a")]),
    ];
    let tree = TreeId::new("tree-01").unwrap();
    let target = BatchTarget {
        tree: Some(&tree),
        commit: &commit("bbbb000"),
    };
    let callbacks = BatchCallbacks {
        claim: &|_| true,
        pair: Some(&|a, b| (a, b) == (5, 2)),
        passed: &|hits| assert_eq!(hits.len(), 1),
        failed: &|keys| assert!(keys.is_empty()),
        stop: None,
    };
    let (results, ran) = work.run_batches(&ctx, target, "rs", &batches, &callbacks, true);
    assert_eq!(ran, 2);
    assert_eq!(results.len(), 2);
    assert!(
        results.iter().all(|r| r.outcome == Outcome::Pass),
        "{results:?}"
    );
    assert_eq!(launches(), 1);
}
