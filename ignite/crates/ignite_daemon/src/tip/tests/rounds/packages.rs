//! The round's meter must forward the second selection and reuse compatible builds.

use std::sync::Mutex;

use super::*;
use crate::checks::{
    BatchCallbacks,
    tests::{nextest_batches, nextest_overlapping_batches},
};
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

#[test]
fn overlapping_train_batches_reuse_covered_packages_and_keep_identical_verdicts() {
    let (ctx, checks, builds) = nextest_overlapping_batches();
    let (_, ctx) = meter::Meter::start(&ctx, None);
    let work = CheckTipWork {
        checks,
        trees: Arc::new(TestTrees::default()),
        landing_trees: 1,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    };
    let batches = [
        (1, vec![name("rs:core::a"), name("rs:cards::a")]),
        (2, vec![name("rs:cards::b"), name("rs:rules::a")]),
        (3, vec![name("rs:core::b"), name("rs:rules::b")]),
        (4, vec![name("rs:rules::c"), name("rs:ui::a")]),
        (5, vec![name("rs:core::c"), name("rs:ui::b")]),
    ];
    let tree = TreeId::new("tree-01").unwrap();
    let target = BatchTarget {
        tree: Some(&tree),
        commit: &commit("bbbb000"),
    };
    let paired_calls = Mutex::new(Vec::new());
    let pair = |a, b| {
        paired_calls.lock().unwrap().push((a, b));
        true
    };
    let passed = Mutex::new(Vec::new());
    let callbacks = BatchCallbacks {
        claim: &|_| true,
        pair: Some(&pair),
        passed: &|hits| {
            passed
                .lock()
                .unwrap()
                .extend(hits.iter().map(|(c, _)| c.clone()));
        },
        failed: &|keys| assert!(keys.is_empty()),
        stop: None,
    };
    let (results, ran) = work.run_batches(&ctx, target, "rs", &batches, &callbacks, true);
    assert_eq!(ran, 5);
    assert_eq!(results.len(), 10);
    assert!(
        results.iter().all(|r| r.outcome == Outcome::Pass),
        "{results:?}"
    );
    assert_eq!(passed.lock().unwrap().len(), 10);
    // Batch 1 pairs with 2 and pre-builds the uncovered union [cards, core, rules, ui]
    // across all queued uncached batches, so batches 2..=5 are already current with no
    // additional Cargo test builds.
    assert_eq!(*paired_calls.lock().unwrap(), [(1, 2)]);
    assert_eq!(
        builds(),
        [vec![
            "cargo", "test", "--no-run", "-p", "cards", "-p", "core", "-p", "rules", "-p", "ui"
        ]]
    );
}

#[test]
fn interleaved_train_batches_consolidate_distinct_package_sets_into_one_build() {
    let batches = [
        (1, vec![name("rs:core::a")]),
        (2, vec![name("rs:cards::a")]),
        (3, vec![name("rs:rules::a")]),
        (4, vec![name("rs:core::b")]),
        (5, vec![name("rs:ui::a")]),
        (6, vec![name("rs:cards::b")]),
        (7, vec![name("rs:rules::b")]),
        (8, vec![name("rs:ui::b")]),
    ];
    let run = |with_pair: bool| {
        let (ctx, checks, builds) = nextest_overlapping_batches();
        let (_, ctx) = meter::Meter::start(&ctx, None);
        let work = CheckTipWork {
            checks,
            trees: Arc::new(TestTrees::default()),
            landing_trees: 1,
            tree_wait: TreeWait::default(),
            round_tree: RoundTree::default(),
        };
        let tree = TreeId::new("tree-01").unwrap();
        let target = BatchTarget {
            tree: Some(&tree),
            commit: &commit("bbbb000"),
        };
        let paired_calls = Mutex::new(Vec::new());
        let pair = |a, b| {
            paired_calls.lock().unwrap().push((a, b));
            true
        };
        let passed = Mutex::new(Vec::new());
        let callbacks = BatchCallbacks {
            claim: &|_| true,
            pair: with_pair.then_some(&pair),
            passed: &|hits| {
                passed
                    .lock()
                    .unwrap()
                    .extend(hits.iter().map(|(c, _)| c.clone()));
            },
            failed: &|keys| assert!(keys.is_empty()),
            stop: None,
        };
        let (results, ran) = work.run_batches(&ctx, target, "rs", &batches, &callbacks, true);
        let verdicts: Vec<_> = results.into_iter().map(|r| (r.check, r.outcome)).collect();
        (
            builds(),
            paired_calls.into_inner().unwrap(),
            passed.into_inner().unwrap(),
            verdicts,
            ran,
        )
    };
    let (unpaired_builds, _, expected_passed, expected_verdicts, expected_ran) = run(false);
    let (paired_builds, paired_calls, actual_passed, actual_verdicts, actual_ran) = run(true);
    assert_eq!(unpaired_builds.len(), 4, "{unpaired_builds:?}");
    assert_eq!(paired_calls, [(1, 2)]);
    assert_eq!(
        paired_builds,
        [vec![
            "cargo", "test", "--no-run", "-p", "cards", "-p", "core", "-p", "rules", "-p", "ui"
        ]]
    );
    assert_eq!(actual_ran, expected_ran);
    assert_eq!(actual_passed, expected_passed);
    assert_eq!(actual_verdicts, expected_verdicts);
}

#[test]
fn expired_batch_lease_skips_unclaimed_batch_and_forgotten_tree_rebuilds() {
    let (ctx, checks, builds) = nextest_overlapping_batches();
    let (_, ctx) = meter::Meter::start(&ctx, None);
    let work = CheckTipWork {
        checks,
        trees: Arc::new(TestTrees::default()),
        landing_trees: 1,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    };
    let batches = [
        (1, vec![name("rs:core::a")]),
        (2, vec![name("rs:cards::a")]),
        (3, vec![name("rs:core::b")]),
    ];
    let tree = TreeId::new("tree-01").unwrap();
    let target = BatchTarget {
        tree: Some(&tree),
        commit: &commit("bbbb000"),
    };
    // Batch 2's claim expires after pairing, and the tree lease is forgotten before batch 3.
    let callbacks = BatchCallbacks {
        claim: &|batch| {
            if batch == 3 {
                ctx.builds.forget(&tree);
            }
            batch != 2
        },
        pair: Some(&|a, b| (a, b) == (1, 2)),
        passed: &|hits| assert_eq!(hits.len(), 1),
        failed: &|keys| assert!(keys.is_empty()),
        stop: None,
    };
    let (results, ran) = work.run_batches(&ctx, target, "rs", &batches, &callbacks, true);
    assert_eq!(ran, 2);
    let checks_run: Vec<_> = results.iter().map(|r| r.check.as_str()).collect();
    assert_eq!(checks_run, ["rs:core::a", "rs:core::b"]);
    assert!(results.iter().all(|r| r.outcome == Outcome::Pass));
    assert_eq!(
        builds(),
        [
            vec!["cargo", "test", "--no-run", "-p", "cards", "-p", "core"],
            vec!["cargo", "test", "--no-run", "-p", "core"],
        ]
    );
}
