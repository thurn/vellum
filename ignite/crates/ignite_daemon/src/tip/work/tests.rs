//! Tests of leasing landing trees for tip rounds and landings.

use std::cell::Cell;
use std::path::PathBuf;

use ignite_core::fakes::FakeClock;
use ignite_core::time::Timestamp;

use super::*;
use crate::checks::tip_test_runner;
use crate::land::TestTrees;

fn tip_work(landing_trees: usize) -> (Context, CheckTipWork) {
    let (ctx, checks) = tip_test_runner();
    let trees = TestTrees::default();
    trees
        .landing
        .lock()
        .unwrap()
        .extend((1..=landing_trees).map(|i| {
            let name = format!("landing-{i}");
            GateTree {
                tree: name.parse().unwrap(),
                path: PathBuf::from("/ignite-test-trees").join(name),
            }
        }));
    let work = CheckTipWork {
        checks,
        trees: Arc::new(trees),
        landing_trees,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    };
    (ctx, work)
}

#[test]
fn a_tip_family_cannot_lease_the_last_free_tree_for_its_products() {
    let (ctx, work) = tip_work(2);
    let tip = ctx.git.tip("staging").unwrap();
    let products = ["deps".to_owned()];

    assert!(
        work.try_lease("tip unit", &tip, &products)
            .unwrap()
            .is_some()
    );
    assert!(work.try_lease("tip rs", &tip, &products).unwrap().is_none());
    assert!(work.trees.lease_landing("land", &tip).unwrap().is_some());
}

#[test]
fn families_in_a_tip_phase_request_their_shared_product_in_one_tree() {
    use ignite_core::fakes::FakeBuilds;

    let (mut ctx, work) = tip_work(3);
    let builds = Arc::new(FakeBuilds::default());
    ctx.builds = builds.clone();
    let tip = ctx.git.tip("staging").unwrap();
    let listing = work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let mut verifier = super::super::TipVerifier::new(Arc::new(work), "test".to_owned());
    verifier.record_listing(&listing);
    let required: Vec<_> = listing
        .checks
        .iter()
        .filter(|check| check.runnable)
        .collect();
    assert!(required.iter().any(|check| check.family == "unit"));
    assert!(required.iter().any(|check| check.family == "rs"));
    let previous = builds.requests().len();

    let (_, runs, _) = verifier
        .run_families(
            &ctx,
            &tip,
            &required,
            super::super::families::RunPhase::BeforeMaster,
        )
        .unwrap();

    assert_eq!(runs.len(), required.len());
    let requests = builds.requests();
    let trees: std::collections::BTreeSet<_> = requests[previous..]
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(tree, _, _)| tree)
        .collect();
    assert_eq!(trees.len(), 1, "{requests:?}");
}

/// A tip round's second pass at a commit lists its families and reruns cached failures.
/// Those leases named no product, so they took whichever tree's checkout was nearest the
/// commit, and built the family's products again there when it was not the tree the first
/// pass built them in. Each lease now names the products, so the tree that holds them wins.
#[test]
fn listing_and_rechecks_lease_the_tree_for_their_products() {
    use ignite_core::fakes::FakeBuilds;

    let (mut ctx, work) = tip_work(3);
    let builds = Arc::new(FakeBuilds::default());
    ctx.builds = builds.clone();
    let trees = Arc::new(TestTrees::default());
    let work = CheckTipWork {
        trees: trees.clone(),
        ..work
    };
    trees
        .landing
        .lock()
        .unwrap()
        .extend((1..=3).map(|i| GateTree {
            tree: format!("landing-{i}").parse().unwrap(),
            path: PathBuf::from("/ignite-test-trees").join(format!("landing-{i}")),
        }));
    let tip = ctx.git.tip("staging").unwrap();

    work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let runs = work.run(&ctx, &tip, &["unit:a".parse().unwrap()], true, true);

    assert_eq!(runs[0].outcome, Outcome::Pass);
    let asked = trees.products.lock().unwrap().clone();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains(&"deps".to_owned()), "{asked:?}");
    assert_eq!(asked[1], ["deps".to_owned()]);
    // Both leases got the same tree, which built `deps` once.
    let requests = builds.requests();
    let deps: std::collections::BTreeSet<_> = requests
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(tree, _, _)| tree.clone())
        .collect();
    assert_eq!(deps.len(), 1, "{requests:?}");
}

#[test]
fn tip_checks_run_on_a_machine_with_one_landing_tree() {
    let (ctx, work) = tip_work(1);
    let tip = ctx.git.tip("staging").unwrap();

    let runs = work.run(&ctx, &tip, &["unit:a".parse().unwrap()], false, true);

    assert_eq!(runs[0].outcome, Outcome::Pass);
    assert!(work.cached_checks(&ctx, &tip).unwrap().is_some());
}

#[test]
fn a_round_waits_for_a_busy_landing_tree() {
    let clock = FakeClock::new(Timestamp::from_millis(0));
    let asks = Cell::new(0);
    let tree = wait_for_tree(
        &clock,
        |_| {
            asks.set(asks.get() + 1);
            Ok((asks.get() == 3).then_some("landing-2"))
        },
        || clock.advance(5.0),
    );
    assert_eq!(tree.unwrap(), "landing-2");
    assert_eq!(asks.get(), 3);
}

#[test]
fn a_round_gives_up_on_a_tree_that_stays_busy() {
    let clock = FakeClock::new(Timestamp::from_millis(0));
    let naps = Cell::new(0);
    let tree: Result<&str> = wait_for_tree(
        &clock,
        |_| Ok(None),
        || {
            naps.set(naps.get() + 1);
            clock.advance(5.0);
        },
    );
    assert!(matches!(tree, Err(Error::Conflict(_))));
    assert_eq!(naps.get(), 180);
}

/// On 2026-12-09 a release candidate run held one of cygnus's two landing trees for an hour. A
/// tip round keeps one tree free for a replay recheck, so it leased nothing until it may take that
/// one too.
#[test]
fn a_tip_round_takes_its_reserved_tree_after_waiting() {
    let (ctx, round) = tip_work(2);
    let tip = ctx.git.tip("staging").unwrap();
    assert!(round.trees.lease_landing("other", &tip).unwrap().is_some());

    assert!(
        round
            .lease_after("tip unit", &tip, &[], 0.0)
            .unwrap()
            .is_none()
    );
    let waited = round.lease_after("tip unit", &tip, &[], RESERVE_WAIT_S);
    assert!(waited.unwrap().is_some());
}

/// Each probe of release train 34's culprit search waited five minutes before it might take
/// the last free tree.
#[test]
fn a_run_the_tip_loop_waits_for_takes_the_last_free_tree_at_once() {
    let (ctx, work) = tip_work(2);
    let tip = ctx.git.tip("staging").unwrap();
    assert!(work.trees.lease_landing("other", &tip).unwrap().is_some());

    let runs = work.run(&ctx, &tip, &["unit:a".parse().unwrap()], true, true);

    assert_eq!(runs[0].outcome, Outcome::Pass);
    assert!(work.take_tree_wait_s() < 1.0);
}

/// The second of two searches would otherwise keep a landing's replay from running at all.
#[test]
fn a_search_beside_another_never_takes_the_last_free_tree() {
    let (mut ctx, work) = tip_work(2);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    ctx.clock = clock.clone();
    let tip = ctx.git.tip("staging").unwrap();
    let other = work.trees.lease_landing("other", &tip).unwrap().unwrap();
    let checks = ["unit:a".parse().unwrap()];

    let runs = std::thread::scope(|scope| {
        let search = scope.spawn(|| work.run_beside(&ctx, &tip, &checks, true));
        while !search.is_finished() {
            clock.advance(5.0);
            std::thread::yield_now();
        }
        search.join().unwrap()
    });
    assert_eq!(runs[0].outcome, Outcome::Incomplete);

    work.trees.release_landing(&other.tree, Some(&tip)).unwrap();
    let runs = work.run_beside(&ctx, &tip, &checks, true);
    assert_eq!(runs[0].outcome, Outcome::Pass);
}

/// While a round still leaves a tree free for landings it registers no wait, so no landing gives
/// its tree up for it, and it leaves a freed tree to the replay that waits.
#[test]
fn a_round_that_leaves_a_tree_free_asks_no_landing_for_one() {
    let (ctx, round) = tip_work(2);
    let tip = ctx.git.tip("staging").unwrap();
    let held = round.trees.lease_landing("other-a", &tip).unwrap().unwrap();
    round.trees.lease_landing("other-b", &tip).unwrap().unwrap();
    let ask = |waited| round.lease_after("tip unit", &tip, &[], waited).unwrap();

    assert!(ask(0.0).is_none());
    assert!(ask(RESERVE_WAIT_S - 1.0).is_none());
    assert!(!round.trees.replay_waits());

    let replay = || {
        let trees = &round.trees;
        trees.lease_landing_for_replay("local:T1:replay", &tip, &[])
    };
    assert!(replay().unwrap().is_none());
    round.trees.release_landing(&held.tree, Some(&tip)).unwrap();
    assert!(ask(RESERVE_WAIT_S - 1.0).is_none());
    assert_eq!(replay().unwrap().unwrap().tree, held.tree);
}

/// Once a round may take the last free tree it waits for one as a replay does, so that landings
/// that wait for the lease learn of it. It takes a freed tree although a replay waits too.
#[test]
fn a_round_that_may_take_the_last_tree_waits_for_one_as_a_replay_does() {
    let (ctx, round) = tip_work(2);
    let tip = ctx.git.tip("staging").unwrap();
    let held = round.trees.lease_landing("other-a", &tip).unwrap().unwrap();
    round.trees.lease_landing("other-b", &tip).unwrap().unwrap();
    let ask = || round.lease_after("tip unit", &tip, &[], RESERVE_WAIT_S);

    assert!(ask().unwrap().is_none());
    assert!(round.trees.replay_waits());
    let replay = round
        .trees
        .lease_landing_for_replay("local:T1:replay", &tip, &[]);
    assert!(replay.unwrap().is_none());

    round.trees.release_landing(&held.tree, Some(&tip)).unwrap();
    assert_eq!(ask().unwrap().unwrap().tree, held.tree);
    round.trees.cancel_landing_wait("local:T1:replay").unwrap();
    assert!(!round.trees.replay_waits(), "the round's wait is over");
}

/// A gate that is stopped while it waits for a tree withdraws, so that no landing gives up a tree
/// that nobody takes.
#[test]
fn a_stopped_gate_no_longer_waits_for_a_tree() {
    let (ctx, work) = tip_work(1);
    let tip = ctx.git.tip("staging").unwrap();
    work.trees.lease_landing("land", &tip).unwrap().unwrap();
    let steps = crate::steps::Steps::new(ctx.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("tip".to_owned()),
        crate::steps::Work::default(),
    );

    let gated = std::thread::scope(|scope| {
        let gate = scope.spawn(|| {
            let _entered = activity.enter();
            work.staging_gate(&ctx, &tip, &|| ())
        });
        while !work.trees.replay_waits() {
            std::thread::yield_now();
        }
        activity.request_stop().unwrap();
        gate.join().unwrap()
    });

    assert!(matches!(gated, Err(Error::Conflict(_))));
    assert!(!work.trees.replay_waits());
}

/// A check that runs after `master` moves is recorded under the `tipafter` stage, which is
/// what puts `tipafter` rows in the hub's `check_run_days`, and takes no cores from the tip
/// reserve. A check that runs before the move is recorded as `tipbefore` and may use it.
#[test]
fn checks_after_master_moves_run_in_the_tipafter_stage() {
    let before = options(false, true);
    assert_eq!(before.stage, RunStage::TipBefore);
    assert!(before.reserve.is_some());

    let after = options(false, false);
    assert_eq!(after.stage, RunStage::TipAfter);
    assert!(after.reserve.is_none());
}

/// The test trees and a [`CheckTipWork`] over them that records its builds, with three
/// landing trees.
pub(super) fn round_work() -> (
    Context,
    CheckTipWork,
    Arc<TestTrees>,
    Arc<ignite_core::fakes::FakeBuilds>,
) {
    let (mut ctx, work) = tip_work(0);
    let builds = Arc::new(ignite_core::fakes::FakeBuilds::default());
    ctx.builds = builds.clone();
    let trees = Arc::new(TestTrees::default());
    trees
        .landing
        .lock()
        .unwrap()
        .extend((1..=3).map(|i| GateTree {
            tree: format!("landing-{i}").parse().unwrap(),
            path: PathBuf::from("/ignite-test-trees").join(format!("landing-{i}")),
        }));
    let work = CheckTipWork {
        trees: trees.clone(),
        landing_trees: 3,
        ..work
    };
    (ctx, work, trees, builds)
}

/// A tip round freed its tree after each step. A landing that started between two steps took
/// the free tree whose checkout was nearest the tip, which was the one the round had just built
/// in, and the round's next step built the `client` product again in another tree: 171 of 611
/// tip builds of `client` from 2026-12-07 to 2026-12-10 repeated a build of the same commit on
/// the same machine. The round now keeps its tree until it ends, and every step at its commit
/// runs there.
#[test]
fn a_tip_round_reruns_in_the_tree_that_holds_its_commit_after_a_landing_leases() {
    let (ctx, work, trees, builds) = round_work();
    let tip = ctx.git.tip("staging").unwrap();
    work.begin_round(&tip);

    work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let kept = work.round_tree.kept().expect("the round keeps its tree");
    let landing = trees.lease_landing("land", &tip).unwrap().unwrap();
    assert_ne!(landing.tree, kept);
    let runs = work.run(&ctx, &tip, &["unit:a".parse().unwrap()], true, true);

    assert_eq!(runs[0].outcome, Outcome::Pass);
    let requests = builds.requests();
    let deps: std::collections::BTreeSet<_> = requests
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(tree, _, _)| tree.clone())
        .collect();
    assert_eq!(deps.iter().collect::<Vec<_>>(), [&kept], "{requests:?}");
    assert!(trees.freed.lock().unwrap().is_empty());

    work.end_round();
    assert_eq!(*trees.freed.lock().unwrap(), [(kept, Some(tip))]);
    assert!(work.round_tree.kept().is_none());
}

/// Work at another commit, such as an ancestor's cached listing, frees the tree the round keeps
/// before it leases, so keeping a tree never leaves such work without one.
#[test]
fn a_tip_round_frees_its_tree_for_work_at_another_commit() {
    let (ctx, work, trees, _) = round_work();
    let tip = ctx.git.tip("staging").unwrap();
    let ancestor = Commit::new("1".repeat(40)).unwrap();
    work.begin_round(&tip);
    work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let kept = work.round_tree.kept().unwrap();
    trees.lease_landing("land", &tip).unwrap().unwrap();

    assert!(work.cached_checks(&ctx, &ancestor).unwrap().is_some());

    assert!(work.round_tree.kept().is_none());
    assert_eq!(trees.freed.lock().unwrap()[0], (kept, Some(tip)));
}

/// The tree a round keeps goes to the replay that waits for it once the round ends, which a
/// sweep does before its next batch (see `Round::gives_tree_to_replay`).
#[test]
fn a_round_learns_that_a_replay_waits_and_its_kept_tree_goes_there_when_it_ends() {
    let (ctx, work, trees, _) = round_work();
    let tip = ctx.git.tip("staging").unwrap();
    work.begin_round(&tip);
    work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let kept = work.round_tree.kept().unwrap();
    while trees.lease_landing("land", &tip).unwrap().is_some() {
        trees.held.lock().unwrap().retain(|(h, _)| h != "land");
    }
    assert!(!work.replay_waits());
    let replay = || {
        trees
            .lease_landing_for_replay("local:T1:replay", &tip, &[])
            .unwrap()
    };
    assert!(replay().is_none());
    assert!(work.replay_waits());

    work.end_round();

    assert_eq!(replay().unwrap().tree, kept);
    assert!(!work.replay_waits());
}

/// A phase's families share the round's tree and hand it back to the round when they finish.
#[test]
fn a_tip_phase_runs_in_the_tree_the_round_keeps() {
    let (ctx, work, trees, _) = round_work();
    let tip = ctx.git.tip("staging").unwrap();
    work.begin_round(&tip);
    work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let kept = work.round_tree.kept().unwrap();

    let batch = work
        .lease_batch_tree(&ctx, &tip, &["unit".to_owned()], true)
        .unwrap()
        .unwrap();
    assert_eq!(batch.id(), &kept);
    drop(batch);

    assert_eq!(work.round_tree.kept(), Some(kept));
    assert!(trees.freed.lock().unwrap().is_empty());
    assert_eq!(trees.leased.lock().unwrap().len(), 1);
}

#[test]
fn shared_portable_families_use_the_owners_listing_without_a_second_build() {
    use ignite_core::config::Os;
    use ignite_core::fakes::FakeBuilds;
    let (mut ctx, work) = tip_work(3);
    let builds = Arc::new(FakeBuilds::default());
    ctx.builds = builds.clone();
    let tip = ctx.git.tip("staging").unwrap();
    ctx.config.candidate.enabled = true;
    ctx.config.candidate.canonical_hosts =
        [(Os::Linux, "linux".into()), (Os::Macos, "local".into())].into();
    let cold = work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    assert!(
        cold.unlisted
            .iter()
            .any(|entry| entry.family == "unit" && !entry.reportable)
    );
    assert!(cold.checks.iter().all(|check| check.family != "unit"));
    assert!(
        cold.checks
            .iter()
            .any(|check| check.family == "rs" && check.runnable)
    );
    ctx.config.candidate.canonical_hosts.remove(&Os::Linux);
    let local = work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let original = local
        .checks
        .iter()
        .find(|check| check.family == "unit")
        .unwrap();
    assert!(original.runnable);
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "linux".into());
    let prior = builds.requests().len();
    let warm = work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    assert!(
        warm.checks
            .iter()
            .any(|check| check.key == original.key && !check.runnable)
    );
    assert_eq!(builds.requests().len(), prior);
}

#[test]
fn a_restarted_train_search_reuses_its_midpoint_and_runs_fresh_boundaries() {
    use crate::tip::TipVerifier;
    use ignite_core::traits::{CommandSpec, Launcher, RunResult};

    // The first command consumes the search budget. Count only actual
    // check commands, since the runner still receives cache lookups.
    struct TimedRunner {
        inner: Arc<dyn Launcher>,
        clock: Arc<FakeClock>,
        runs: std::sync::Mutex<usize>,
    }
    impl Launcher for TimedRunner {
        fn run(&self, spec: &CommandSpec) -> RunResult {
            if spec.args[0] == "runner" {
                let mut runs = self.runs.lock().unwrap();
                *runs += 1;
                if *runs == 1 {
                    self.clock.advance(60.);
                }
            }
            self.inner.run(spec)
        }
    }

    let (mut ctx, work) = tip_work(1);
    ctx.config.train.enabled = true;
    let runner = Arc::new(TimedRunner {
        inner: ctx.launcher.clone(),
        clock: Arc::new(FakeClock::new(Timestamp::EPOCH)),
        runs: std::sync::Mutex::new(0),
    });
    ctx.clock = runner.clock.clone();
    ctx.launcher = runner.clone();
    let tip = ctx.git.tip("staging").unwrap();
    let listing = work.checks(&ctx, &tip, ListingPhase::All).unwrap();
    let check = listing
        .checks
        .iter()
        .find(|c| c.check.as_str() == "unit:a")
        .unwrap();
    let groups = ["bbbb001".parse().unwrap(), tip.clone()].map(|at| TipLanding {
        ticket: None,
        commits: vec![at],
        paths: vec![],
        gated_base: None,
    });
    let work = Arc::new(work);
    let attempt = || {
        let mut verifier = TipVerifier::new(work.clone(), "test");
        let deadline = ctx.clock.now().plus_seconds(60.);
        verifier
            .during_search(&ctx, &tip, vec![check.key.clone()], deadline, |v| {
                v.bisect_landings(&ctx, &"aaaa000".parse().unwrap(), &tip, &[check], &groups)
            })
            .unwrap();
    };
    attempt();
    assert_eq!(*runner.runs.lock().unwrap(), 1);
    attempt();
    assert_eq!(
        *runner.runs.lock().unwrap(),
        3,
        "the retry should launch only the two fresh boundary checks"
    );
}

/// A train requires each check whose own file one of its commits edits. Its changed paths say
/// which those are, so no check record is read.
#[test]
fn a_check_whose_own_file_a_commit_edits_is_named_from_the_changed_paths() {
    let (mut ctx, work) = tip_work(1);
    let repo = ignite_core::test_files::temp_dir().join("tip-edited-checks");
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--quiet"]);
    let commit = |file: &str| -> Commit {
        std::fs::write(repo.join(file), "x").unwrap();
        git(&["add", "."]);
        git(&["commit", "--quiet", "-m", file]);
        git(&["rev-parse", "HEAD"]).parse().unwrap()
    };
    let from = commit("tests/before.py");
    commit("tests/edited.py");
    let to = commit("src.py");
    ctx.repo.clone_from(&repo);
    let listed = work
        .checks(&ctx, &ctx.git.tip("staging").unwrap(), ListingPhase::All)
        .unwrap();
    let check = |name: &str| TipCheck {
        check: name.parse().unwrap(),
        ..listed.checks[0].clone()
    };
    let edited = work.edited_checks(
        &ctx,
        &from,
        &to,
        &[
            check("unit:tests/edited.py::test_a"),
            check("unit:tests/before.py::test_a"),
        ],
    );
    assert_eq!(
        edited,
        Some(["unit:tests/edited.py::test_a".parse().unwrap()].into())
    );
    let _ = std::fs::remove_dir_all(&repo);
}

/// A round past a train's deadline lists only the families something names. An edited check
/// is required only if its family is listed, so the kept listings name it.
#[test]
fn a_family_with_a_check_whose_own_file_a_commit_edits_is_named_from_its_kept_listing() {
    let (mut ctx, work) = tip_work(1);
    let repo = ignite_core::test_files::temp_dir().join("tip-edited-families");
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--quiet"]);
    let commit = |file: &str| -> Commit {
        std::fs::write(repo.join(file), "x").unwrap();
        git(&["add", "."]);
        git(&["commit", "--quiet", "-m", file]);
        git(&["rev-parse", "HEAD"]).parse().unwrap()
    };
    let base = commit("before");
    let unrelated = commit("unrelated");
    // The test listing holds `unit:a`, whose own file is `a`.
    let edits_a = commit("a");
    ctx.repo.clone_from(&repo);
    let tip = ctx.git.tip("staging").unwrap();
    work.checks(&ctx, &tip, ListingPhase::All).unwrap();

    assert!(work.edited_families(&ctx, &base, &unrelated).is_empty());
    assert_eq!(
        work.edited_families(&ctx, &base, &edits_a),
        ["unit".to_owned()].into()
    );
    let _ = std::fs::remove_dir_all(&repo);
}

/// On a two-landing-tree machine with train mode enabled, a deferred sweep's listing or batch
/// lease never takes the last free landing tree or registers as a priority waiter, leaving the
/// second landing tree free for concurrent landings.
#[test]
fn a_deferred_listing_and_batch_never_take_the_last_landing_tree_on_a_two_tree_machine() {
    let (mut ctx, work) = tip_work(2);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    ctx.clock = clock.clone();
    ctx.hub = Arc::new(ignite_core::fakes::FakeHub::default());
    ctx.config.candidate.enabled = true;
    ctx.config.train.enabled = true;
    let tip = ctx.git.tip("staging").unwrap();

    // First landing holds landing-1; landing-2 stays free for a second concurrent landing.
    let landing_1 = work.trees.lease_landing("land-1", &tip).unwrap().unwrap();
    let witnesses = std::collections::BTreeSet::new();
    let off = std::collections::BTreeSet::new();

    // A non-urgent (deferred sweep) listing waits without stealing landing-2 or registering a
    // priority waiter, even past RESERVE_WAIT_S, until TREE_WAIT_S expires.
    let listing = std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            work.candidate_checks(
                &ctx,
                &tip,
                ListingPhase::All,
                &witnesses,
                &off,
                super::super::FamilyFilter::All,
                false,
            )
        });
        while !handle.is_finished() {
            clock.advance(10.0);
            std::thread::yield_now();
        }
        handle.join().unwrap()
    });
    assert!(listing.is_err(), "deferred listing must not take last tree");
    assert!(!work.trees.replay_waits());

    // A non-urgent (deferred sweep) batch lease also leaves landing-2 free for a second landing.
    let batch = std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            work.lease_batch_tree(&ctx, &tip, &["unit".to_owned()], false)
        });
        while !handle.is_finished() {
            clock.advance(10.0);
            std::thread::yield_now();
        }
        handle.join().unwrap()
    });
    assert!(batch.is_err(), "deferred batch must not take last tree");
    assert!(!work.trees.replay_waits());

    // A second concurrent landing gets landing-2 immediately without waiting.
    let landing_2 = work
        .trees
        .lease_landing_for_replay("local:T2:replay", &tip, &[])
        .unwrap()
        .expect("second concurrent landing gets the spare tree immediately");
    assert_ne!(landing_2.tree, landing_1.tree);

    // Once both landings finish, the deferred listing and batch lease both acquire a tree.
    work.trees
        .release_landing(&landing_1.tree, Some(&tip))
        .unwrap();
    work.trees
        .release_landing(&landing_2.tree, Some(&tip))
        .unwrap();
    let res = work.candidate_checks(
        &ctx,
        &tip,
        ListingPhase::All,
        &witnesses,
        &off,
        super::super::FamilyFilter::All,
        false,
    );
    assert!(
        !matches!(res, Err(Error::Conflict(_))),
        "deferred listing must lease a tree once both landings finish: {res:?}"
    );
    assert!(
        work.lease_batch_tree(&ctx, &tip, &["unit".to_owned()], false)
            .unwrap()
            .is_some()
    );
}
