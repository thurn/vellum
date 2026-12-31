//! What a round costs: a covered family not run twice, claims sized by recorded cost and cut
//! alike on every machine, and the record of where the round's time went.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Barrier, mpsc};
use std::thread;

use ignite_core::protocol::Usage;
use ignite_core::protocol::hub::{MachineRegister, TipCheckFailures, TipFailure, TipVerified};
use ignite_core::tipround::{TipCandidate, TipCandidateUpdate};
use ignite_core::traits::RunResult;
use ignite_hub::server::{HubServer, RunningHub};
use ignite_store::hub::{self, tips};

use super::*;

mod capped;
mod last;
mod packages;

/// A check named `<family>:<text>` reading `src/<text>`, with an input hash that differs per
/// family and name.
pub(super) fn in_family(text: &str, family: &str) -> TipCheck {
    let mut check = check(text, 'a');
    check.check = name(&format!("{family}:{text}"));
    check.key.check = check.check.clone();
    let seed: u64 = format!("{family}:{text}").bytes().map(u64::from).sum();
    check.key.hash = InputHash::new(format!("{seed:064x}")).unwrap();
    check.family = family.to_owned();
    check
}

fn ran_checks(world: &World) -> BTreeSet<CheckName> {
    world.work.runs().into_iter().flat_map(|r| r.2).collect()
}

fn covered_world() -> (World, Commit) {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    world
        .work
        .covered_by
        .lock()
        .unwrap()
        .insert("slow".to_owned(), "fast".to_owned());
    (world, tip)
}

/// After a kernel change, tip verification ran both `b3d-interface` and `b3d-every-tick`,
/// although every fault the first finds the second finds too.
#[test]
fn a_covered_check_is_stood_for_by_its_covering_check() {
    let (world, tip) = covered_world();
    let covering = in_family("a", "fast");
    world.store(&covering.key, Outcome::Pass, "m-2");
    // `slow:b` has no counterpart, so it runs.
    let checks = vec![covering, in_family("a", "slow"), in_family("b", "slow")];
    world.work.set_checks(&tip, checks);

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(outcome, TipOutcome::Verified);
    assert_eq!(world.master(), tip);
    assert_eq!(ran_checks(&world), BTreeSet::from([name("slow:b")]));
}

#[test]
fn a_deferred_family_cannot_cover_a_required_check() {
    let (world, tip) = covered_world();
    let mut ctx = world.ctx("m-1");
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let mut covering = in_family("a", "fast");
    let mut covered = in_family("a", "slow");
    covering.key.platform = Some(Os::Macos);
    covered.key.platform = Some(Os::Macos);
    world
        .work
        .defer_platforms
        .lock()
        .unwrap()
        .insert("fast".to_owned(), vec![Os::Macos]);
    world
        .work
        .set_checks(&tip, vec![covering.clone(), covered.clone()]);

    let mut verifier = world.verifier().with_host("local");
    assert_eq!(
        verifier.round_at(&ctx, &tip, Seq(0)).unwrap(),
        TipOutcome::VerifiedWithDeferrals {
            checks: [(Os::Macos, vec![covering.check.clone()])].into(),
        }
    );
    assert_eq!(ran_checks(&world), BTreeSet::from([covered.check.clone()]));
    assert_eq!(world.master(), tip);
    assert!(verifier.due(&ctx, &tip));
    assert_eq!(
        verifier.round_at(&ctx, &tip, Seq(0)).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(
        ran_checks(&world),
        BTreeSet::from([covered.check, covering.check])
    );
}

#[test]
fn a_covered_check_with_an_open_regression_reports_its_own_pass() {
    let (world, tip) = covered_world();
    let covering = in_family("a", "fast");
    let regressed = in_family("a", "slow");
    world
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            check: regressed.check.clone(),
            ticket: ticket("tk.1"),
            off: false,
            retiring: false,
        }]);
    world.store(&covering.key, Outcome::Pass, "m-2");
    world
        .work
        .set_checks(&tip, vec![covering, regressed.clone()]);

    assert_eq!(
        world.verifier().verify(&world.ctx("m-1"), &tip).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(ran_checks(&world), BTreeSet::from([regressed.check]));
    let states = world.hub.tip_states();
    assert_eq!(
        states.last().unwrap().regression_passes.as_deref(),
        Some(&[regressed.key][..])
    );
}

#[test]
fn a_failing_covering_check_is_reported_once() {
    let (world, tip) = covered_world();
    let covering = in_family("a", "fast");
    world.work.set_outcome(&tip, &covering.check, Outcome::Fail);
    world
        .work
        .set_checks(&tip, vec![covering, in_family("a", "slow")]);

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(
        outcome,
        TipOutcome::Failed {
            promoted: None,
            checks: vec![name("fast:a")]
        }
    );
    let reported: Vec<CheckName> = world
        .hub
        .regressions()
        .into_iter()
        .map(|r| r.check)
        .collect();
    assert_eq!(reported, [name("fast:a")]);
    assert!(!ran_checks(&world).contains(&name("slow:a")));
}

/// A covering check that reads less than the covered one could pass on inputs the covered
/// check never saw, so it does not stand for it.
#[test]
fn a_covering_check_that_reads_less_does_not_stand_for_it() {
    let (world, tip) = covered_world();
    let covering = in_family("a", "fast");
    let mut covered = in_family("a", "slow");
    covered.inputs = vec!["src/a".to_owned(), "src/more".to_owned()].into();
    world.store(&covering.key, Outcome::Pass, "m-2");
    world.work.set_checks(&tip, vec![covering, covered]);

    world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(ran_checks(&world), BTreeSet::from([name("slow:a")]));
}

/// `count` checks of family `unit`, named so that they sort in order, each recorded at the hub
/// as costing `each` CPU seconds.
fn costed(world: &World, count: usize, each: f64) -> Vec<TipCheck> {
    (0..count)
        .map(|i| {
            let mut c = check(&format!("t{i:05}"), 'c');
            c.key.hash = InputHash::new(format!("{i:064x}")).unwrap();
            world.hub.set_check_cost(c.check.as_str(), each);
            c
        })
        .collect()
}

/// A kernel change made a round launch the program behind 9,153 interface checks 183 times,
/// once per 50 checks, although each check costs milliseconds.
#[test]
fn nine_thousand_cheap_checks_are_one_or_two_claims() {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 9_000, 0.01);
    world.work.set_checks(&tip, checks);

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(outcome, TipOutcome::Verified);
    let claims = world.hub.tip_claims().len();
    assert!((1..=2).contains(&claims), "{claims} claims");
}

#[test]
fn checks_of_thirty_seconds_are_claimed_two_at_a_time() {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 6, 30.0);
    world.work.set_checks(&tip, checks);

    world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    let sizes: Vec<usize> = world.work.runs().iter().map(|r| r.2.len()).collect();
    assert_eq!(sizes, [2, 2, 2]);
    assert_eq!(world.hub.tip_claims().len(), 3);
}

/// A family whose commands pay a large start-up declares a longer claim of its own, and its
/// batches are cut by that instead of `tip.claim_seconds`.
#[test]
fn a_family_claim_length_replaces_the_tip_claim_length() {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 6, 30.0);
    world.work.set_checks(&tip, checks);
    world
        .work
        .tip_claim_seconds
        .lock()
        .unwrap()
        .insert("unit".to_owned(), 90.0);

    world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    let sizes: Vec<usize> = world.work.runs().iter().map(|r| r.2.len()).collect();
    assert_eq!(sizes, [3, 3]);
}

/// Batches are claimed by number, so two machines must cut the same ones even when the
/// recorded costs change between their rounds and one has already run some of the checks.
#[test]
fn two_daemons_given_the_same_tip_cut_identical_batches() {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 6, 30.0);
    let names: Vec<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    world.work.set_checks(&tip, checks);
    // m-2 holds the first batch.
    let first = TipClaim {
        commit: tip.clone(),
        family: "unit".to_owned(),
        batch: 0,
        machine: MachineId::new("m-2").unwrap(),
        sole: false,
    };
    assert!(world.hub.tip_claim(&first).unwrap().granted);
    // A budget below what is left, so m-1 shares the family instead of leaving it to m-2.
    let mut ctx = world.ctx("m-1");
    ctx.config.tip.seconds = 1.0;
    let one = world.verifier().verify(&ctx, &tip).unwrap();
    assert!(matches!(one, TipOutcome::Waiting { .. }), "{one:?}");
    // Costs recorded since would put every check in one batch.
    for name in &names {
        world.hub.set_check_cost(name.as_str(), 1.0);
    }

    let two = world.verifier().verify(&world.ctx("m-2"), &tip).unwrap();

    assert_eq!(two, TipOutcome::Verified);
    let batches: Vec<(String, Vec<CheckName>)> = world
        .work
        .runs()
        .into_iter()
        .map(|r| (r.0.to_string(), r.2))
        .collect();
    assert_eq!(
        batches,
        [
            ("m-1".to_owned(), names[2..4].to_vec()),
            ("m-1".to_owned(), names[4..6].to_vec()),
            ("m-2".to_owned(), names[0..2].to_vec()),
        ]
    );
}

/// A check switched off as flaky after one machine cut its batches must not shift the
/// batches of a machine that lists the family afterwards: its batch 0 would then take in a
/// check of the first machine's batch 1, which would run on both machines at once.
#[test]
fn a_check_switched_off_mid_round_leaves_the_batches_alone() {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 6, 30.0);
    let names: Vec<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    world.work.set_checks(&tip, checks);
    // m-1 cut the family into three batches of two and holds batches 1 and 2, which it has
    // not run yet.
    for batch in [1, 2] {
        let claim = TipClaim {
            commit: tip.clone(),
            family: "unit".to_owned(),
            batch,
            machine: MachineId::new("m-1").unwrap(),
            sole: false,
        };
        assert!(world.hub.tip_claim(&claim).unwrap().granted);
    }
    // The hub switches the second check off before m-2 lists the family.
    world.work.switch_off(&tip, &names[1]);
    // A budget below what is left, so m-2 shares the family instead of leaving it to m-1.
    let mut ctx = world.ctx("m-2");
    ctx.config.tip.seconds = 1.0;

    let outcome = world.verifier().verify(&ctx, &tip).unwrap();

    assert!(matches!(outcome, TipOutcome::Waiting { .. }), "{outcome:?}");
    let runs: Vec<Vec<CheckName>> = world.work.runs().into_iter().map(|r| r.2).collect();
    assert_eq!(runs, [names[0..1].to_vec()]);
}

fn took(wall_s: f64, queued_s: f64) -> RunResult {
    RunResult {
        exit: Some(0),
        output: PathBuf::new(),
        usage: Usage {
            queued_s,
            wall_s,
            ..Usage::default()
        },
        hung: false,
    }
}

/// A 137-minute round spent 21 minutes listing families, and nothing said so.
#[test]
fn a_round_records_where_its_time_went_and_a_slow_one_files_one_ticket() {
    let world = World::new();
    world.launcher.advance_clock(world.clock.clone());
    world.launcher.script(&["list"], took(180.0, 0.0));
    world.launcher.script(&["run"], took(400.0, 20.0));
    let ctx = world.ctx("m-1");
    let tip = commit("bbbb000");
    world.land(&tip);
    let cached = check("cached", 'a');
    world.store(&cached.key, Outcome::Pass, "m-2");
    world.work.set_checks(&tip, vec![cached, check("new", 'b')]);
    let mut verifier = world.verifier();

    assert_eq!(verifier.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);

    let rounds = world.hub.tip_rounds();
    assert_eq!(rounds.len(), 1);
    let round = &rounds[0];
    assert_eq!((round.commit.clone(), round.ran, round.cached), (tip, 1, 1));
    assert!((round.wall_s - 600.0).abs() < 1e-6, "{round:?}");
    assert!((round.listing_s - 180.0).abs() < 1e-6, "{round:?}");
    // Nothing else ran beside the listing, so the round waited on all of it.
    let alone = round.listing_alone_s.unwrap();
    assert!((alone - 180.0).abs() < 1e-6, "{round:?}");
    assert!((round.checks_s - 400.0).abs() < 1e-6, "{round:?}");
    assert!((round.waiting_s - 20.0).abs() < 1e-6, "{round:?}");
    assert!(round.building_s.abs() < 1e-6, "{round:?}");
    assert_eq!(world.hub.round_tickets_filed(), 1);

    // A second slow round while that ticket is open files nothing.
    let newer = commit("cccc000");
    world.land(&newer);
    world.work.set_checks(&newer, vec![check("newer", 'c')]);
    assert_eq!(verifier.verify(&ctx, &newer).unwrap(), TipOutcome::Verified);
    assert_eq!(world.hub.tip_rounds().len(), 2);
    assert_eq!(world.hub.round_tickets_filed(), 1);
}

pub(super) fn running_hub(world: &World, name: &str) -> (RunningHub, PathBuf, Context) {
    let ctx = world.ctx("m-1");
    let database = ignite_core::test_files::temp_dir().join(format!("tip-{name}.sqlite"));
    let hub = HubServer {
        config: ctx.config.clone(),
        listen: "127.0.0.1:0".to_owned(),
        database: database.clone(),
        wordmark: None,
    }
    .start()
    .unwrap();
    let ctx = connect_machine(ctx, &hub, "local", Os::Macos);
    (hub, database, ctx)
}

pub(super) fn connect_machine(mut ctx: Context, hub: &RunningHub, name: &str, os: Os) -> Context {
    ctx.config.hub.url = format!("http://{}", hub.address());
    let register = crate::hubclient::HubClient::new(&ctx.config.hub, "", "tip-test");
    let machine = register
        .register(&MachineRegister {
            machine: ctx.machine.clone(),
            name: name.to_owned(),
            os,
            cores: 1,
            memory_mb: 1024,
            families: Vec::new(),
            version: "test".to_owned(),
        })
        .unwrap();
    ctx.hub = Arc::new(crate::hubclient::HubClient::new(
        &ctx.config.hub,
        &machine.token,
        "tip-test",
    ));
    ctx
}

pub(super) fn select(ctx: &Context, tip: &Commit) {
    let expected = ctx.hub.tip_candidate().unwrap();
    assert!(
        ctx.hub
            .update_tip_candidate(&TipCandidateUpdate {
                superseding: false,
                expected,
                replacement: TipCandidate {
                    commit: tip.clone(),
                    retry_on_new_tip: false,
                    fallback: None,
                },
            })
            .unwrap()
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn both_platforms_start_the_successor_while_the_failed_round_is_running() {
    let world = World::new();
    let (server, database, ctx) = running_hub(&world, "while-running");
    let windows = connect_machine(world.ctx("m-2"), &server, "windows", Os::Windows);
    let tip = commit("bbbb000");
    let newer = commit("cccc000");
    world.land(&tip);
    select(&ctx, &tip);
    let mut failed = in_family("a", "first");
    failed.key.platform = Some(Os::Macos);
    let unfinished = in_family("b", "second");
    world
        .work
        .set_checks(&tip, vec![failed.clone(), unfinished.clone()]);
    world.work.set_outcome(&tip, &failed.check, Outcome::Fail);
    world
        .work
        .set_outcome(&tip, &unfinished.check, Outcome::Incomplete);
    let mut mac_check = failed.clone();
    mac_check.key.hash = InputHash::new("c".repeat(64)).unwrap();
    let mut windows_check = in_family("c", "native");
    windows_check.key.platform = Some(Os::Windows);
    windows_check.runnable = false;
    world
        .work
        .set_checks(&newer, vec![mac_check.clone(), windows_check.clone()]);
    world.git.set_changed(&tip, &newer, &["src/a"]);
    world.land(&newer);
    let previous = world.master();
    for machine in [&ctx, &windows] {
        assert_eq!(
            world.verifier().next_target(machine).unwrap(),
            Some(tip.clone())
        );
    }
    *world.work.parallel.lock().unwrap() = 2;
    let resume = Arc::new(Barrier::new(2));
    let (ready, held) = mpsc::channel();
    let release = resume.clone();
    let finished = ready.clone();
    world.work.on_family_run.lock().unwrap().insert(
        (tip.clone(), "second".to_owned()),
        Arc::new(move || {
            ready.send(true).unwrap();
            release.wait();
        }),
    );
    let conn = hub::open(&database).unwrap();

    let (observed, mac, master_after_mac, windows, outcome) = thread::scope(|scope| {
        let round = scope.spawn(|| {
            let outcome = world.verifier().verify(&ctx, &tip);
            let _ = finished.send(false);
            outcome
        });
        assert!(
            held.recv().unwrap(),
            "round finished before the second batch ran"
        );
        *world.work.parallel.lock().unwrap() = 1;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while tips::candidate_failures(&conn).unwrap().is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "first family did not report its failure"
            );
            thread::sleep(std::time::Duration::from_millis(10));
        }
        let hub = &ctx.config.hub;
        let observed = ureq::get(format!("{}/{}/api/tips/failures", hub.url, hub.project))
            .call()
            .and_then(|mut reply| reply.body_mut().read_to_vec());
        let mac = world.verifier().round(&ctx, 0);
        let master_after_mac = world.master();
        mac_check.runnable = false;
        windows_check.runnable = true;
        world
            .work
            .set_checks(&newer, vec![mac_check, windows_check.clone()]);
        let windows = world.verifier().round(&windows, 0);
        resume.wait();
        (
            observed,
            mac,
            master_after_mac,
            windows,
            round.join().unwrap(),
        )
    });
    server.stop();

    let observed: Option<TipCheckFailures> = serde_json::from_slice(&observed.unwrap()).unwrap();
    assert_eq!(
        observed,
        Some(TipCheckFailures {
            commit: tip.clone(),
            checks: vec![failed.key.clone()],
        })
    );
    assert_eq!(
        mac.unwrap(),
        Some((
            newer.clone(),
            TipOutcome::Waiting {
                checks: vec![windows_check.check],
                unrunnable: Vec::new(),
            },
        ))
    );
    assert_eq!(master_after_mac, previous);
    assert_eq!(
        windows.unwrap(),
        Some((newer.clone(), TipOutcome::Verified))
    );
    assert_eq!(world.master(), newer);
    assert_eq!(outcome.unwrap(), TipOutcome::Superseded { by: newer },);
    assert_eq!(tips::candidate_failures(&conn).unwrap(), None);
    assert_eq!(
        tips::latest_failure(&conn, Timestamp::EPOCH).unwrap(),
        Some((
            TipCheckFailures {
                commit: tip,
                checks: vec![failed.key],
            },
            false,
        ))
    );
}

pub(super) fn store_pass(ctx: &Context, key: &ResultKey) {
    ctx.hub
        .store(&[NewResult {
            key: key.clone(),
            outcome: Outcome::Pass,
            machine: ctx.machine.clone(),
            record: RecordId(2),
            output: None,
            tail: None,
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();
}

#[test]
fn a_settled_failure_retries_the_same_tip_once_all_exact_keys_pass() {
    let world = World::new();
    let (server, database, ctx) = running_hub(&world, "recovered-tip");
    let peer = connect_machine(world.ctx("m-2"), &server, "peer", Os::Macos);
    let tip = commit("bbbb000");
    world.land(&tip);
    let mut first = in_family("a", "first");
    first.key.platform = Some(Os::Macos);
    let mut second = in_family("b", "first");
    second.key.platform = Some(Os::Macos);
    let checks = vec![first.clone(), second.clone()];
    for check in &checks {
        world.work.set_outcome(&tip, &check.check, Outcome::Fail);
    }
    world.work.set_checks(&tip, checks);
    let local = database.with_file_name("daemon.db");
    let remembering = || {
        world
            .verifier()
            .with_memory(ignite_store::local::open(&local).unwrap())
    };

    assert_eq!(
        remembering().round(&ctx, 0).unwrap(),
        Some((
            tip.clone(),
            TipOutcome::Failed {
                promoted: None,
                checks: vec![first.check.clone(), second.check.clone()],
            }
        ))
    );
    let failed_runs = world.work.runs();
    let regressions = ctx.hub.open_regressions().unwrap();
    assert_eq!(regressions.len(), 2);

    let mut wrong_platform = first.key.clone();
    wrong_platform.platform = Some(Os::Windows);
    let mut wrong_hash = first.key.clone();
    wrong_hash.hash = InputHash::new("c".repeat(64)).unwrap();
    for key in [&second.key, &wrong_platform, &wrong_hash] {
        store_pass(&peer, key);
    }
    assert_eq!(remembering().round(&ctx, 0).unwrap(), None);
    assert_eq!(remembering().round(&ctx, 0).unwrap(), None);
    assert_eq!(world.master(), commit("aaaa000"));
    assert_eq!(world.work.runs(), failed_runs);
    assert_eq!(ctx.hub.open_regressions().unwrap(), regressions);

    store_pass(&peer, &first.key);
    assert_eq!(
        remembering().round(&ctx, 0).unwrap(),
        Some((tip.clone(), TipOutcome::Verified))
    );
    assert_eq!(world.master(), tip);
    assert_eq!(world.work.runs(), failed_runs);
    assert_eq!(remembering().round(&ctx, 0).unwrap(), None);

    // A peer that was slow to report could still be holding the old failed verdict.
    peer.hub
        .tip_verified(&TipVerified {
            commit: tip.clone(),
            machine: peer.machine.clone(),
            state: TipState::Failed,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: Some(TipFailure {
                checks: vec![first.key.clone()],
                unverified_commits: Vec::new(),
            }),
        })
        .unwrap();
    let conn = hub::open(&database).unwrap();
    let state: String = conn
        .query_row(
            "SELECT state FROM tips WHERE commit_sha = ?1",
            [tip.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(state, "verified");
    assert_eq!(tips::candidate_failures(&conn).unwrap(), None);
    assert_eq!(
        tips::latest_failure(&conn, Timestamp::EPOCH).unwrap(),
        Some((
            TipCheckFailures {
                commit: tip,
                checks: vec![first.key, second.key],
            },
            true,
        ))
    );
    server.stop();
}

#[test]
fn a_superseded_failure_cannot_blame_a_new_candidate_or_replace_a_missing_result() {
    let world = World::new();
    let (server, database, ctx) = running_hub(&world, "superseded");
    let tip = commit("bbbb000");
    let newer = commit("cccc000");
    world.land(&tip);
    select(&ctx, &tip);
    let failed = check("a", 'a');
    world.work.set_checks(&tip, vec![failed.clone()]);
    world.work.set_outcome(&tip, &failed.check, Outcome::Fail);
    world.git.set_changed(&tip, &newer, &["src/a"]);
    world.land(&newer);

    let mut verifier = world.verifier();
    assert_eq!(
        verifier.verify(&ctx, &tip).unwrap(),
        TipOutcome::Failed {
            promoted: None,
            checks: vec![failed.check.clone()],
        }
    );
    assert!(ctx.hub.open_regressions().unwrap().is_empty());

    select(&ctx, &newer);
    ctx.hub
        .tip_check_failures(&TipCheckFailures {
            commit: tip,
            checks: vec![failed.key],
        })
        .unwrap();
    let missing = check("b", 'b');
    world
        .work
        .set_checks(&newer, vec![check("a", 'c'), missing.clone()]);
    world
        .work
        .set_outcome(&newer, &missing.check, Outcome::Incomplete);
    let outcome = verifier.verify(&ctx, &newer);
    let regressions = ctx.hub.open_regressions();
    server.stop();

    let conn = hub::open(&database).unwrap();
    assert_eq!(tips::candidate_failures(&conn).unwrap(), None);
    assert!(regressions.unwrap().is_empty());
    assert_eq!(world.master(), commit("aaaa000"));
    assert!(
        matches!(outcome.unwrap(), TipOutcome::Waiting { checks, .. } if checks == [missing.check])
    );
}

#[test]
fn the_successor_reports_a_failure_on_unchanged_inputs() {
    let world = World::new();
    let (server, _, ctx) = running_hub(&world, "unchanged-inputs");
    let tip = commit("bbbb000");
    let newer = commit("cccc000");
    let failed = check("a", 'a');
    world.land(&tip);
    select(&ctx, &tip);
    world.work.set_checks(&tip, vec![failed.clone()]);
    world.work.set_outcome(&tip, &failed.check, Outcome::Fail);
    // The old round stores its result and reports the failed batch before it can start blame.
    world.work.run(
        &ctx,
        &tip,
        std::slice::from_ref(&failed.check),
        false,
        false,
    );
    ctx.hub
        .tip_check_failures(&TipCheckFailures {
            commit: tip.clone(),
            checks: vec![failed.key.clone()],
        })
        .unwrap();

    world.land(&newer);
    world.git.set_changed(&tip, &newer, &["src/unrelated"]);
    world.work.set_checks(&newer, vec![failed.clone()]);
    world.work.set_outcome(&newer, &failed.check, Outcome::Fail);
    world.work.add_commit(tip.as_str(), &["src/a"]);

    let outcome = world.verifier().round(&ctx, 0).unwrap();
    assert_eq!(
        outcome,
        Some((
            newer,
            TipOutcome::Failed {
                promoted: None,
                checks: vec![failed.check.clone()],
            },
        ))
    );
    assert_eq!(world.master(), commit("aaaa000"));
    let regressions = ctx.hub.open_regressions().unwrap();
    assert_eq!(regressions.len(), 1);
    assert_eq!(regressions[0].check, failed.check);
    server.stop();
}

#[test]
fn a_failed_tip_promotes_the_newest_fully_cached_landing_before_the_culprit() {
    let world = World::new();
    let tip = commit("ffff000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'f')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    for (sha, hash) in [("bbbb000", 'a'), ("cccc000", 'b'), ("dddd000", 'c')] {
        world.work.add_commit(sha, &["docs/x"]);
        let changed = check("a", hash);
        let extra = check("b", hash);
        world.store(&changed.key, Outcome::Flaky, "m-2");
        if sha != "dddd000" {
            world.store(&extra.key, Outcome::Pass, "m-2");
        }
        world.work.set_checks(&commit(sha), vec![changed, extra]);
    }
    // Even a cached pass at the blamed landing cannot move master past its start.
    world.work.add_commit("eeee000", &["src/a"]);
    world
        .work
        .set_checks(&commit("eeee000"), vec![check("a", 'b')]);
    world.work.add_commit("ffff000", &["docs/x"]);

    let promoted = commit("cccc000");
    assert_eq!(
        world.verifier().verify(&world.ctx("m-1"), &tip).unwrap(),
        TipOutcome::Failed {
            checks: vec![name("unit:a")],
            promoted: Some(promoted.clone()),
        }
    );
    assert_eq!(world.master(), promoted);
    let runs = world.work.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].1, tip);
    assert_eq!(world.hub.regressions()[0].first_bad, commit("eeee000"));
    let states = world.hub.tip_states();
    assert_eq!(states[0].state, TipState::Failed);
    assert_eq!(states[1].state, TipState::Verified);
}

#[test]
fn a_failed_tip_cannot_promote_an_ancestor_missing_a_required_result() {
    let world = World::new();
    let ancestor = commit("bbbb000");
    let tip = commit("cccc000");
    world.work.add_commit("bbbb000", &["docs/x"]);
    world.work.add_commit("cccc000", &["src/a"]);
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'c')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    let cached = check("a", 'b');
    world.store(&cached.key, Outcome::Pass, "m-2");
    world.store(&check("b", 'e').key, Outcome::Pass, "m-2");
    world
        .work
        .set_checks(&ancestor, vec![cached, check("b", 'd')]);

    assert_eq!(
        world.verifier().verify(&world.ctx("m-1"), &tip).unwrap(),
        TipOutcome::Failed {
            checks: vec![name("unit:a")],
            promoted: None
        }
    );
    assert_eq!(world.master(), commit("aaaa000"));
    assert_eq!(world.work.runs().len(), 1);
}

#[test]
fn a_checking_round_stops_starting_families_after_the_grace_window() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let master = world.master();
    let tip = commit("bbbb000");
    let newer = commit("cccc000");
    world.land(&tip);
    world.git.set_not_ancestor(&tip, &master);
    select(&ctx, &tip);
    let first = in_family("a", "first");
    let second = in_family("b", "second");
    let third = in_family("c", "third");
    world
        .work
        .set_checks(&tip, vec![first.clone(), second.clone(), third.clone()]);
    let (hub, git, clock_half, clock_done, landed, old_tip) = (
        world.hub.clone(),
        world.git.clone(),
        world.clock.clone(),
        world.clock.clone(),
        newer.clone(),
        tip.clone(),
    );
    world.work.before_batches.lock().unwrap().insert(
        "first".to_owned(),
        Arc::new(move || {
            git.set_tip("staging", landed.clone());
            assert!(
                hub.update_tip_candidate(&TipCandidateUpdate {
                    superseding: false,
                    expected: Some(TipCandidate {
                        commit: old_tip.clone(),
                        retry_on_new_tip: false,
                        fallback: None,
                    }),
                    replacement: TipCandidate {
                        commit: landed.clone(),
                        retry_on_new_tip: false,
                        fallback: None,
                    },
                })
                .unwrap()
            );
        }),
    );
    world.work.before_batches.lock().unwrap().insert(
        "second".to_owned(),
        Arc::new(move || {
            clock_half.advance(crate::tip::CHECKING_GRACE_S * 0.5);
        }),
    );
    world.work.before_batches.lock().unwrap().insert(
        "third".to_owned(),
        Arc::new(move || {
            clock_done.advance(crate::tip::CHECKING_GRACE_S);
        }),
    );

    let outcome = world.verifier().verify(&ctx, &tip).unwrap();
    let ran = ran_checks(&world);

    assert_eq!(outcome, TipOutcome::Superseded { by: newer });
    assert!(
        ran.contains(&first.check),
        "first family should run within the grace window: {ran:?}"
    );
    assert!(
        ran.contains(&second.check),
        "second family should still run within the grace window: {ran:?}"
    );
    assert!(
        !ran.contains(&third.check),
        "third family should not start after the grace window expired: {ran:?}"
    );
}

#[test]
fn a_checking_round_stops_starting_families_when_superseded_by_a_revert() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let master = world.master();
    let tip = commit("bbbb000");
    let revert = commit("cccc000");
    world.land(&tip);
    world.git.set_not_ancestor(&tip, &master);
    select(&ctx, &tip);
    let first = in_family("a", "first");
    let second = in_family("b", "second");
    world.work.set_checks(&tip, vec![first, second.clone()]);
    world.git.set_subject(&revert, "revert: feat: broken");
    let (hub, git, landed, old_tip) = (
        world.hub.clone(),
        world.git.clone(),
        revert.clone(),
        tip.clone(),
    );
    world.work.before_batches.lock().unwrap().insert(
        "first".to_owned(),
        Arc::new(move || {
            git.set_tip("staging", landed.clone());
            assert!(
                hub.update_tip_candidate(&TipCandidateUpdate {
                    superseding: false,
                    expected: Some(TipCandidate {
                        commit: old_tip.clone(),
                        retry_on_new_tip: false,
                        fallback: None,
                    }),
                    replacement: TipCandidate {
                        commit: landed.clone(),
                        retry_on_new_tip: false,
                        fallback: None,
                    },
                })
                .unwrap()
            );
        }),
    );

    let outcome = world.verifier().verify(&ctx, &tip).unwrap();
    let ran = ran_checks(&world);

    assert_eq!(outcome, TipOutcome::Superseded { by: revert });
    assert!(
        !ran.contains(&second.check),
        "second family should not start once a revert superseded the candidate: {ran:?}"
    );
}

const CACHED_AND_EDITED_MANIFEST: &str = r#"
[product.cached-lister]
build = "make cached-lister"
inputs = ["game_rules"]
outputs = ["out-cached-lister"]

[product.cached-deps]
build = "make cached-deps"
inputs = ["src/a.py"]
outputs = ["out-cached-deps"]

[product.edited-deps]
build = "make edited-deps"
inputs = ["data/core.json"]
outputs = ["out-edited-deps"]

[family.cached]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["cached-deps"]
list_needs = ["cached-lister"]
list = "lister"
run = "runner {checks}"
inputs = ["src/a.py"]

[family.edited]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["edited-deps"]
list = "lister"
run = "runner {checks}"
inputs = ["data/core.json"]
"#;

/// On a follow-up round whose diff touches only one family while another family's listing
/// product moved, `TipVerifier` with `CheckTipWork` skips building the cached family's
/// `tip-candidate` product while still building and verifying the affected family's checks.
#[test]
fn a_tip_round_skips_cached_family_listing_builds_while_verifying_affected_checks() {
    use ignite_core::ids::{Oid, TreeId};
    use ignite_core::traits::BuildResult;

    use crate::checks::tip_test_world;
    use crate::land::TestTrees;
    use crate::land::env::GateTree;
    use crate::tip::work::{CheckTipWork, RoundTree, TreeWait};

    let (ctx, checks, git, hub, builds) = tip_test_world(
        CACHED_AND_EDITED_MANIFEST,
        &["src/a.py", "data/core.json"],
        "{\"check\": \"cached:a\"}\n{\"check\": \"edited:b\"}\n",
    );
    git.set_tip("master", commit("aaaa000"));
    git.set_object("game_rules", Oid::new("1".repeat(40)).unwrap());
    git.set_object("src/a.py", Oid::new("a".repeat(40)).unwrap());
    git.set_object("data/core.json", Oid::new("b".repeat(40)).unwrap());

    let tree_id = TreeId::new("tree-01").unwrap();
    let trees = TestTrees::default();
    trees.landing.lock().unwrap().push(GateTree {
        tree: tree_id.clone(),
        path: PathBuf::from("/ignite-test-trees/tree-01"),
    });
    let work = Arc::new(CheckTipWork {
        checks,
        trees: Arc::new(trees),
        landing_trees: 1,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    });
    let mut verifier = TipVerifier::new(work, "m-1".to_owned());

    // Round 1: verify `first` so both families are listed and cached.
    let first = commit("bbbb000");
    git.set_tip("staging", first.clone());
    assert_eq!(verifier.verify(&ctx, &first).unwrap(), TipOutcome::Verified);
    assert_eq!(git.tip("master").unwrap(), first);

    // Round 2: a follow-up commit edits only `data/core.json` and moves `cached-lister`'s
    // inputs (`game_rules`), leaving `cached`'s check inputs untouched and cached.
    let second = commit("cccc000");
    git.set_tip("staging", second.clone());
    git.set_object("game_rules", Oid::new("2".repeat(40)).unwrap());
    git.set_object("data/core.json", Oid::new("c".repeat(40)).unwrap());
    for product in ["cached-lister", "cached-deps", "edited-deps"] {
        builds.script(
            &tree_id,
            product,
            BuildResult::Built {
                usage: Usage::default(),
                units: vec![],
            },
        );
    }
    let before_builds = builds.requests().len();
    let before_records = hub.stored_records().len();

    assert_eq!(
        verifier.verify(&ctx, &second).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(git.tip("master").unwrap(), second);

    let all_builds = builds.requests();
    let round_builds: Vec<_> = all_builds[before_builds..]
        .iter()
        .map(|(_, product, _)| product.as_str())
        .collect();
    assert!(
        !round_builds.contains(&"cached-lister"),
        "cached family's listing product must not be built: {round_builds:?}"
    );
    assert!(
        !round_builds.contains(&"cached-deps"),
        "cached family's run product must not be built: {round_builds:?}"
    );
    assert!(
        round_builds.contains(&"edited-deps"),
        "affected family's product must still be built: {round_builds:?}"
    );
    assert!(
        hub.stored_records()[before_records..].iter().any(|r| {
            r.verb == "build-skipped"
                && r.family.as_deref() == Some("cached-lister")
                && r.build_reason.as_deref() == Some("tip-candidate")
        }),
        "expected build-skipped record for cached-lister"
    );
}

struct ScheduledTrainWork {
    inner: Arc<FakeWork>,
    scheduler: Arc<crate::sched::Scheduler>,
    resources: BTreeMap<String, Vec<String>>,
    trace: Arc<std::sync::Mutex<Vec<String>>>,
    finished: Arc<std::sync::atomic::AtomicBool>,
    wake: Arc<std::sync::Condvar>,
}

impl ScheduledTrainWork {
    fn note(&self, event: impl Into<String>) {
        self.trace.lock().unwrap().push(event.into());
        self.wake.notify_all();
    }

    fn mark_finished(&self) {
        self.finished
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.wake.notify_all();
    }

    fn wait_until(&self, predicate: impl Fn(&[String]) -> bool) {
        let mut trace = self.trace.lock().unwrap();
        while !predicate(&trace) {
            assert!(
                !self.finished.load(std::sync::atomic::Ordering::SeqCst),
                "round finished before trace matched predicate: {trace:?}"
            );
            trace = self.wake.wait(trace).unwrap();
        }
    }
}

impl TipWork for ScheduledTrainWork {
    fn candidate_history(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<Commit>> {
        self.inner.candidate_history(ctx, from, to)
    }

    fn checks(&self, ctx: &Context, commit: &Commit, phase: ListingPhase) -> Result<TipSet> {
        self.inner.checks(ctx, commit, phase)
    }

    fn cached_checks(&self, ctx: &Context, commit: &Commit) -> Result<Option<CachedTipSet>> {
        self.inner.cached_checks(ctx, commit)
    }

    fn check_states(
        &self,
        ctx: &Context,
        family: &str,
    ) -> Result<HashMap<CheckName, ignite_core::protocol::hub::CheckState>> {
        self.inner.check_states(ctx, family)
    }

    fn landings(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<TipLanding>> {
        self.inner.landings(ctx, from, to)
    }

    fn scoring(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[&TipCheck],
    ) -> Option<crate::checks::Scoring> {
        self.inner.scoring(ctx, from, to, checks)
    }

    fn edited_checks(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[TipCheck],
    ) -> Option<HashSet<CheckName>> {
        self.inner.edited_checks(ctx, from, to, checks)
    }

    fn tip_claim_seconds(&self) -> BTreeMap<String, f64> {
        self.inner.tip_claim_seconds()
    }

    fn covered_by(&self) -> BTreeMap<String, String> {
        self.inner.covered_by()
    }

    fn family_resources(&self) -> BTreeMap<String, Vec<String>> {
        self.resources.clone()
    }

    fn parallel(&self) -> usize {
        1
    }

    fn run(
        &self,
        ctx: &Context,
        commit: &Commit,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        let mut req_resources = Vec::new();
        for check in checks {
            if let Some(res) = self.resources.get(check.family()) {
                for name in res {
                    if !req_resources.contains(name) {
                        req_resources.push(name.clone());
                    }
                }
            }
        }
        for check in checks {
            self.note(format!("enter:{check}"));
        }
        let request = crate::sched::GrantRequest {
            class: ignite_core::protocol::Class::Tip,
            cores: 2,
            shrinks: false,
            grows: false,
            cores_file: None,
            resources: req_resources,
            memory_mb: None,
            priority_ticket: None,
            reserve: pre_move.then_some(ignite_core::traits::Reserve::TipRound),
            urgency: None,
            run: false,
            beside: None,
        };
        let Some(grant) = self
            .scheduler
            .acquire_until(&request, &crate::steps::stop_requested)
        else {
            for check in checks {
                self.note(format!("cancelled:{check}"));
            }
            return checks
                .iter()
                .map(|check| TipRun {
                    advisory: None,
                    check: check.clone(),
                    input_hash: None,
                    failure_key: None,
                    outcome: Outcome::Incomplete,
                    output: None,
                    reason: None,
                    build: None,
                })
                .collect();
        };
        for check in checks {
            self.note(format!("run:{check}"));
        }
        let runs = self.inner.run(ctx, commit, checks, rerun, pre_move);
        self.scheduler.release(&grant);
        for check in checks {
            self.note(format!("done:{check}"));
        }
        runs
    }
}

struct TrainResourceFixture {
    ctx: Context,
    db: Arc<std::sync::Mutex<rusqlite::Connection>>,
    scheduler: Arc<crate::sched::Scheduler>,
    work: Arc<ScheduledTrainWork>,
    verifier: TipVerifier,
    tip: Commit,
}

fn train_resource_setup(
    checks: Vec<TipCheck>,
    resources: BTreeMap<String, Vec<String>>,
) -> TrainResourceFixture {
    use ignite_core::capacity::Floor;
    use ignite_core::tipround::shared::Policy;
    use ignite_store::hub::candidate_round;

    struct IdleHost;
    impl ignite_os::hostcpu::HostCpu for IdleHost {
        fn cores(&self) -> u32 {
            16
        }
        fn busy(&self) -> std::io::Result<f64> {
            Ok(0.0)
        }
        fn free_memory_mb(&self) -> std::io::Result<u64> {
            Ok(64 * 1024)
        }
    }

    let world = World::new();
    let tip = commit("bbbb001");
    world.work.add_landing("TK.1", &["bbbb001"], &["src/a"]);
    world.land(&tip);
    world.work.set_checks(&tip, checks);

    let (mut ctx, _, db) = shared::shared(&world);
    ctx.config.train.enabled = true;
    ctx.config.repository.train = Some("refs/builds/review".into());
    {
        let conn = db.lock().unwrap();
        conn.execute(
            "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen) VALUES \
             ('m-1','local','linux',8,8192,'test',?1)",
            [Timestamp::EPOCH.to_string()],
        )
        .unwrap();
        conn.execute(
            "UPDATE machines SET train_version=?1",
            [ignite_core::tipround::shared::train::VERSION],
        )
        .unwrap();
        candidate_round::publish(&conn, &Policy::from_config(&ctx.config)).unwrap();
    }
    ctx.hub = Arc::new(
        crate::testhub::SpyHub::new(world.hub.clone())
            .with_candidates(db.clone())
            .with_clock(world.clock.clone())
            .with_verifier(ctx.machine.clone()),
    );

    let limits = crate::sched::Limits {
        cores: 16,
        reserved: 4,
        tip_build: 4,
        floor: Floor { batch: 4, tip: 2 },
        one_session: false,
        resources: BTreeMap::from([("bench-vm".to_owned(), 1)]),
    };
    let scheduler = Arc::new(crate::sched::Scheduler::new(
        limits,
        world.clock.clone(),
        Arc::new(IdleHost),
    ));
    let work = Arc::new(ScheduledTrainWork {
        inner: world.work.clone(),
        scheduler: scheduler.clone(),
        resources,
        trace: Arc::new(std::sync::Mutex::new(Vec::new())),
        finished: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        wake: Arc::new(std::sync::Condvar::new()),
    });
    let verifier = TipVerifier::new(work.clone(), "test").with_host("local");
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    TrainResourceFixture {
        ctx,
        db,
        scheduler,
        work,
        verifier,
        tip,
    }
}

fn bench_request(class: ignite_core::protocol::Class) -> crate::sched::GrantRequest {
    crate::sched::GrantRequest {
        class,
        cores: 2,
        shrinks: false,
        grows: false,
        cores_file: None,
        resources: vec!["bench-vm".to_owned()],
        memory_mb: None,
        priority_ticket: None,
        reserve: None,
        urgency: None,
        run: false,
        beside: None,
    }
}

/// With a single exclusive resource (`bench-vm`) held by another job, independent already-admitted
/// train families progress and finish before the resource is released, the waiting train check
/// gets the next eligible turn ahead of a competing landing request, and every selected check
/// reports exactly once.
#[test]
fn a_train_runs_independent_work_while_waiting_on_a_held_exclusive_resource() {
    use ignite_store::hub::train as journal;

    // Name families so `a_startup` sorts first in the family queue ahead of `b_indep` and `c_indep`.
    let checks = vec![
        in_family("a", "a_startup"),
        in_family("b", "b_indep"),
        in_family("c", "c_indep"),
    ];
    let expected: BTreeSet<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    let resources = BTreeMap::from([("a_startup".to_owned(), vec!["bench-vm".to_owned()])]);
    let TrainResourceFixture {
        ctx,
        db,
        scheduler,
        work,
        mut verifier,
        tip,
    } = train_resource_setup(checks, resources);

    let holder = scheduler.acquire(&bench_request(ignite_core::protocol::Class::Land));
    let work_round = work.clone();
    let round = thread::spawn(move || {
        let result = verifier.verify(&ctx, &tip);
        work_round.mark_finished();
        result
    });

    // Before `holder` releases `bench-vm`, the waiting train check is queued and both
    // independent families complete.
    work.wait_until(|trace| {
        trace.iter().any(|e| e == "enter:a_startup:a")
            && trace.iter().any(|e| e == "done:b_indep:b")
            && trace.iter().any(|e| e == "done:c_indep:c")
    });
    while scheduler
        .status()
        .resources
        .iter()
        .find(|r| r.name == "bench-vm")
        .map_or(0, |r| r.waiting)
        < 1
    {
        thread::yield_now();
    }

    // Queue a competing `Class::Land` request for `bench-vm` before releasing `holder`.
    let sched_comp = scheduler.clone();
    let work_comp = work.clone();
    let competing = thread::spawn(move || {
        let grant = sched_comp.acquire(&bench_request(ignite_core::protocol::Class::Land));
        work_comp.note("run:competing-land");
        sched_comp.release(&grant);
    });
    while scheduler
        .status()
        .resources
        .iter()
        .find(|r| r.name == "bench-vm")
        .map_or(0, |r| r.waiting)
        < 2
    {
        thread::yield_now();
    }

    work.note("release:holder");
    scheduler.release(&holder);

    assert_eq!(round.join().unwrap().unwrap(), TipOutcome::TrainChecked);
    competing.join().unwrap();

    let trace = work.trace.lock().unwrap().clone();
    let pos = |label: &str| {
        trace
            .iter()
            .position(|e| e == label)
            .unwrap_or_else(|| panic!("missing `{label}` in trace: {trace:?}"))
    };
    assert!(pos("done:b_indep:b") < pos("release:holder"), "{trace:?}");
    assert!(pos("done:c_indep:c") < pos("release:holder"), "{trace:?}");
    assert!(pos("release:holder") < pos("run:a_startup:a"), "{trace:?}");
    assert!(
        pos("run:a_startup:a") < pos("run:competing-land"),
        "waiting tip check must get the next turn ahead of competing land: {trace:?}"
    );

    let ran: Vec<CheckName> = work.inner.runs().into_iter().flat_map(|r| r.2).collect();
    assert_eq!(ran.len(), expected.len());
    assert_eq!(ran.into_iter().collect::<BTreeSet<_>>(), expected);

    let conn = db.lock().unwrap();
    let pin = journal::status(&conn).unwrap().active.unwrap().pin;
    let evidence = journal::evidence(&conn, &pin).unwrap().pop().unwrap();
    assert_eq!(evidence.passed.len(), expected.len());
    assert_eq!(
        evidence
            .passed
            .iter()
            .map(|k| k.check.clone())
            .collect::<BTreeSet<_>>(),
        expected
    );
}

/// When an exclusive-resource check is in `plan.recheck` (e.g. `reuse = false`) while independent
/// work is in `plan.queued`, `run_slice` overlaps them so independent work finishes before the
/// held resource is released, the recheck keeps tip precedence, and every check reports once.
#[test]
fn a_train_slice_runs_independent_queued_work_while_a_recheck_waits_on_a_held_resource() {
    use ignite_store::hub::train as journal;

    let mut startup = in_family("a", "a_startup");
    startup.reuse = false;
    let indep = in_family("b", "b_indep");
    let checks = vec![startup, indep];
    let expected: BTreeSet<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    let resources = BTreeMap::from([("a_startup".to_owned(), vec!["bench-vm".to_owned()])]);
    let TrainResourceFixture {
        ctx,
        db,
        scheduler,
        work,
        mut verifier,
        tip,
    } = train_resource_setup(checks, resources);

    let holder = scheduler.acquire(&bench_request(ignite_core::protocol::Class::Land));
    let work_round = work.clone();
    let round = thread::spawn(move || {
        let result = verifier.verify(&ctx, &tip);
        work_round.mark_finished();
        result
    });

    work.wait_until(|trace| {
        trace.iter().any(|e| e == "enter:a_startup:a")
            && trace.iter().any(|e| e == "done:b_indep:b")
    });
    while scheduler
        .status()
        .resources
        .iter()
        .find(|r| r.name == "bench-vm")
        .map_or(0, |r| r.waiting)
        < 1
    {
        thread::yield_now();
    }

    work.note("release:holder");
    scheduler.release(&holder);

    assert_eq!(round.join().unwrap().unwrap(), TipOutcome::TrainChecked);

    let trace = work.trace.lock().unwrap().clone();
    let pos = |label: &str| trace.iter().position(|e| e == label).unwrap();
    assert!(pos("done:b_indep:b") < pos("release:holder"), "{trace:?}");
    assert!(pos("release:holder") < pos("run:a_startup:a"), "{trace:?}");

    let ran: Vec<CheckName> = work.inner.runs().into_iter().flat_map(|r| r.2).collect();
    assert_eq!(ran.len(), expected.len());
    assert_eq!(ran.into_iter().collect::<BTreeSet<_>>(), expected);

    let conn = db.lock().unwrap();
    let pin = journal::status(&conn).unwrap().active.unwrap().pin;
    let evidence = journal::evidence(&conn, &pin).unwrap().pop().unwrap();
    assert_eq!(evidence.passed.len(), expected.len());
}

/// When every selected family needs the held exclusive resource (all-blocked), the train falls
/// back to queueing normally without claiming later blocked families early; and requesting stop
/// while waiting cancels cleanly without hanging.
#[test]
fn a_train_all_blocked_queues_normally_and_cancellation_unwinds_cleanly() {
    use ignite_store::hub::train as journal;

    // Part 1: all-blocked case.
    let checks = vec![in_family("a", "a_startup"), in_family("b", "b_startup")];
    let expected: BTreeSet<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    let resources = BTreeMap::from([
        ("a_startup".to_owned(), vec!["bench-vm".to_owned()]),
        ("b_startup".to_owned(), vec!["bench-vm".to_owned()]),
    ]);
    let TrainResourceFixture {
        ctx,
        db,
        scheduler,
        work,
        mut verifier,
        tip,
    } = train_resource_setup(checks, resources);

    let holder = scheduler.acquire(&bench_request(ignite_core::protocol::Class::Land));
    let work_round = work.clone();
    let round = thread::spawn(move || {
        let result = verifier.verify(&ctx, &tip);
        work_round.mark_finished();
        result
    });

    work.wait_until(|trace| trace.iter().any(|e| e == "enter:a_startup:a"));
    while scheduler
        .status()
        .resources
        .iter()
        .find(|r| r.name == "bench-vm")
        .map_or(0, |r| r.waiting)
        < 1
    {
        thread::yield_now();
    }
    {
        let trace = work.trace.lock().unwrap();
        assert!(
            !trace.iter().any(|e| e.starts_with("run:")),
            "no blocked check may run before release: {trace:?}"
        );
        assert!(
            !trace.iter().any(|e| e == "enter:b_startup:b"),
            "second blocked family must not claim or queue ahead of the first: {trace:?}"
        );
    }

    work.note("release:holder");
    scheduler.release(&holder);
    assert_eq!(round.join().unwrap().unwrap(), TipOutcome::TrainChecked);

    let ran: Vec<CheckName> = work.inner.runs().into_iter().flat_map(|r| r.2).collect();
    assert_eq!(ran.len(), expected.len());
    assert_eq!(ran.into_iter().collect::<BTreeSet<_>>(), expected);
    let conn = db.lock().unwrap();
    let pin = journal::status(&conn).unwrap().active.unwrap().pin;
    let evidence = journal::evidence(&conn, &pin).unwrap().pop().unwrap();
    assert_eq!(evidence.passed.len(), expected.len());

    // Part 2: cancellation while waiting on the held resource.
    let checks = vec![in_family("a", "a_startup"), in_family("b", "b_indep")];
    let resources = BTreeMap::from([("a_startup".to_owned(), vec!["bench-vm".to_owned()])]);
    let TrainResourceFixture {
        ctx,
        scheduler,
        work,
        mut verifier,
        tip,
        ..
    } = train_resource_setup(checks, resources);

    let holder = scheduler.acquire(&bench_request(ignite_core::protocol::Class::Land));
    let steps = crate::steps::Steps::new(ctx.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("train-cancel".to_owned()),
        crate::steps::Work::default(),
    );
    let worker_activity = activity.clone();
    let work_round = work.clone();
    let round = thread::spawn(move || {
        let _entered = worker_activity.enter();
        let result = verifier.verify(&ctx, &tip);
        work_round.mark_finished();
        result
    });

    work.wait_until(|trace| {
        trace.iter().any(|e| e == "enter:a_startup:a")
            && trace.iter().any(|e| e == "done:b_indep:b")
    });
    activity.request_stop().unwrap();
    let outcome = round.join().unwrap();
    assert!(
        matches!(outcome, Err(ignite_core::traits::Error::Conflict(ref msg)) if msg.contains("stopped")),
        "expected cancelled train round to return Conflict(stopped), got {outcome:?}"
    );
    scheduler.release(&holder);
}
