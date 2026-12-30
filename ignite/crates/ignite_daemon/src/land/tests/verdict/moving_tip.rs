//! A landing by verdict whose failing check fails on `staging` too, while `staging` moves during
//! every run of the check there. The landing must end: on 2026-12-23 two landings ran the same
//! test on each new tip for up to 95 minutes, in a pass that no comment mentioned.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::BaselineResolution;
use ignite_core::protocol::tickets::Operation;

use super::super::fakes::edits;
use super::super::ticket_titled;
use super::super::watch::in_activity;
use super::older_base::incomplete_at_base;
use super::recheck::{BOTH_EDITS, overlapping_replay};
use super::{World, in_verdict_mode, world};

/// What `b.txt` holds after each landing of another machine. `unit:both` fails with each one.
const BROKEN: [&str; 12] = [
    "broken 0",
    "broken 1",
    "broken 2",
    "broken 3",
    "broken 4",
    "broken 5",
    "broken 6",
    "broken 7",
    "broken 8",
    "broken 9",
    "broken 10",
    "broken 11",
];

/// A cloud session's world in which `unit:both` fails on `staging` and the ticket changes
/// `a.txt` to `mine`. Another machine lands an edit of `b.txt` during every run of checks on a
/// replay or on `staging`, unless this landing holds the lease. The first `broken` edits leave
/// the check failing, and the later ones fix it.
fn moving(mine: &str, broken: usize) -> World {
    moving_slowly(mine, broken, 120.0)
}

/// As [`moving`], when each run of the checks takes `seconds`.
fn moving_slowly(mine: &str, broken: usize, seconds: f64) -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    let ticket = ticket_titled("t.1", "Edit a.txt");
    world.hub.hub.insert_ticket(ticket);
    {
        let mut rules = world.gate.broken_by.lock().unwrap();
        rules.extend(BROKEN.map(|text| ("unit:both", "b.txt", text)));
        rules.push(("unit:both", "a.txt", "bad"));
    }
    world.git.land_other(&[("b.txt", BROKEN[0])]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", mine)]);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let won = hub.other_takes("staging", || {
            let n = count.fetch_add(1, Ordering::SeqCst) as usize + 1;
            let text = if n < broken {
                BROKEN[n].to_owned()
            } else {
                format!("fixed {n}")
            };
            git.land_other(&[("b.txt", &text)]);
        });
        // The lease of a turn is renewed by a thread that sleeps in real time, so the clock
        // stands still during one.
        if won {
            clock.advance(seconds);
        }
    });
    world
}

/// Only the first `runs` runs of checks meet what [`moving`] does then. The tip stands still
/// during the later ones.
fn stands_still_after(world: &World, runs: u32) {
    let then = world.gate.on_recheck.lock().unwrap().take().unwrap();
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) < runs {
            then();
        }
    });
}

/// The comments the landing posted on its ticket.
fn comments(world: &World) -> Vec<String> {
    let batches = world.hub.hub.batches().into_iter();
    batches
        .flat_map(|batch| batch.ops)
        .filter_map(|op| match op {
            Operation::Comment { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn a_check_that_fails_on_staging_is_filed_although_the_tip_moves_during_every_run_of_it() {
    let world = moving("mine", BROKEN.len());

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both already fails on staging"),
        "{}",
        reply.text
    );
    // Filed once, at the commit that the pushed one sits on.
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    let onto = world.git.parent_of(&world.git.tip_now()).unwrap();
    assert_eq!(regressions[0].first_bad, onto);
    assert_eq!(world.git.pushes().len(), 1);
    // The gate ran once, and once more without the check.
    assert_eq!(world.gate.judged.lock().unwrap().len(), 2);
    // The gate's comparison, the first replay and its comparison, and the check in the turn.
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 4);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// Every pass that lost the tip is counted and posted, so that a landing that runs for long can
/// be told from one that is stuck.
#[test]
fn each_pass_that_lost_the_tip_during_the_comparison_is_commented() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    stands_still_after(&world, 4);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let comments = comments(&world);
    assert_eq!(comments.len(), 2, "{comments:?}");
    for (n, comment) in comments.iter().enumerate() {
        let pass = format!("Landing pass {} (by verdict)", n + 1);
        assert!(comment.starts_with(&pass), "{comment}");
        assert!(comment.contains("the tip moved from"), "{comment}");
    }
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
}

/// The change breaks the check as well, which shows once a commit on `staging` fixes it there.
#[test]
fn a_change_that_breaks_the_check_too_is_refused_although_the_tip_keeps_moving() {
    for broken in 1..5 {
        let world = moving_slowly("bad", broken, 300.0);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{broken}: {}", reply.text);
        assert!(
            reply.text.contains("unit:both: passes on staging"),
            "{broken}: {}",
            reply.text
        );
        assert!(world.git.pushes().is_empty());
        assert!(world.hub.hub.regressions().is_empty());
        assert_eq!(world.hub.holder("staging"), None);
    }
}

/// In a cloud container the hub answers for a failure on `staging`, and compares it with the
/// key the check had on the replay. The check does not run on the replay in the pass that files
/// it, so the report carries the key of the pass that did run it.
#[test]
fn the_hub_gets_the_replays_key_with_a_failure_that_ran_on_staging_first() {
    let repaired = moving("mine", BROKEN.len());
    let repair = BaselineResolution::Repair {
        ticket: "Trepair".parse().unwrap(),
    };
    *repaired.hub.cloud_baselines.lock().unwrap() = Some([repair].into());

    let reply = repaired.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both already fails on staging (Trepair)"),
        "{}",
        reply.text
    );
    let reports = repaired.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 1);
    assert_ne!(reports[0].key.hash, reports[0].candidate_hash);
    drop(reports);

    // A fleet machine passed it there, so only the fleet can judge the change.
    let passed = moving("mine", BROKEN.len());
    *passed.hub.cloud_baselines.lock().unwrap() = Some([BaselineResolution::Passed].into());

    let reply = passed.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("in this container too"),
        "{}",
        reply.text
    );
    assert!(passed.git.pushes().is_empty());
}

/// Whose the `staging` lease is during each run of checks on a replay or on `staging`, noted
/// before what [`moving`] does then.
fn holders(world: &World) -> Arc<Mutex<Vec<Option<String>>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (slot, hub) = (seen.clone(), world.hub.clone());
    let then = world.gate.on_recheck.lock().unwrap().take().unwrap();
    world.gate.during_recheck(move || {
        slot.lock().unwrap().push(hub.holder("staging"));
        then();
    });
    seen
}

fn verification() -> BaselineResolution {
    BaselineResolution::Verification {
        ticket: "Tverify".parse().unwrap(),
    }
}

/// The run on `staging` and the run on the replay take 16 minutes together. The landing never holds the lease through one, so another landing lands during each,
/// and it ends all the same.
#[test]
fn a_landing_whose_recheck_takes_over_fifteen_minutes_takes_no_turn_and_gives_up() {
    let world = moving_slowly("mine", BROKEN.len(), 480.0);
    let holders = holders(&world);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    for said in [
        "gave up after 5 passes",
        "takes longer than 15 minutes",
        "unit:both fails on staging too",
        "run ignite land again",
    ] {
        assert!(reply.text.contains(said), "{said}: {}", reply.text);
    }
    assert_eq!(world.hub.turns_taken(), 0);
    assert!(holders.lock().unwrap().iter().all(Option::is_none));
    assert!(world.git.pushes().is_empty());
    let comments = comments(&world);
    assert!(
        comments.last().unwrap().contains(
            "without a turn, because the checks it still has to run last took 960 s and a turn \
             lasts at most 240 s"
        ),
        "{comments:?}"
    );
}

/// The two runs take 10 minutes together. Such a landing takes no turn either, but it does not
/// give up after three lost passes: it lands once `staging` stands still.
#[test]
fn a_landing_whose_recheck_takes_four_to_fifteen_minutes_goes_on_until_the_tip_stands_still() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    // The gate's comparison, the first pass's two runs, and seven more lost passes.
    stands_still_after(&world, 10);
    let holders = holders(&world);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 9 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 0);
    assert!(holders.lock().unwrap().iter().all(Option::is_none));
    assert_eq!(world.hub.hub.regressions().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// Only the fleet can answer for the failure in a cloud container, and it does so at any newer
/// tip. The first pass asks it directly once staging has moved, without losing a pass to run
/// staging and the replay again, and never holds the lease.
#[test]
fn a_cloud_landing_asks_the_fleet_about_a_failure_on_staging_without_a_turn() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification()].into());
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);
    let holders = holders(&world);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("fleet verification is tracked in Tverify"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("ignite release --hold-until Tverify"),
        "{}",
        reply.text
    );
    assert_eq!(world.hub.turns_taken(), 0);
    assert!(holders.lock().unwrap().iter().all(Option::is_none));
    assert!(comments(&world).is_empty(), "{:?}", comments(&world));
    // Gate comparison, first replay, and its baseline comparison — no second pass.
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 3);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 1);
    assert!(reports[0].superseded);
    assert!(world.git.pushes().is_empty());
}

/// The change repairs the check that fails on `staging`. The answer about `staging` does not
/// stand in for the check's run on the replay, which passes, so the change lands.
#[test]
fn a_change_that_repairs_the_check_lands_although_the_fleet_has_yet_to_verify_it() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    stands_still_after(&world, 3);
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification()].into());
    // From the second pass's replay on, the change makes the check pass.
    let (gate, runs) = (world.gate.clone(), AtomicU32::new(0));
    let then = world.gate.on_recheck.lock().unwrap().take().unwrap();
    world.gate.during_recheck(move || {
        if runs.fetch_add(1, Ordering::SeqCst) == 4 {
            gate.broken_by.lock().unwrap().clear();
        } else {
            then();
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

/// When the tip stands still for the answer because the landing has its turn, the turn ends with
/// an answer that can only refuse the landing. The replay then runs without the lease.
#[test]
fn a_turn_ends_once_only_the_fleet_can_answer_for_the_failure() {
    let world = moving("mine", BROKEN.len());
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification()].into());
    let holders = holders(&world);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("Tverify"), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    let own = Some("cloud-cse_test:t.1".to_owned());
    let seen = holders.lock().unwrap().clone();
    assert_eq!(seen[seen.len() - 2..], [own, None], "{seen:?}");
}

/// The failure showed only on the replay, whose pass ends for the fleet's answer. The landing then
/// lands in the same command, with the check left out.
#[test]
fn a_cloud_landing_refused_on_its_replay_waits_for_the_fleet_and_lands() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    stands_still_after(&world, 4);
    let repair = BaselineResolution::Repair {
        ticket: "Trepair".parse().unwrap(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification(), repair].into());
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);
    let (hub, tip) = (world.hub.clone(), world.git.tip_now());
    *world.hub.fleet_answer.lock().unwrap() = Some(Box::new(move || {
        assert_eq!(hub.holder("staging"), None);
        BaselineResolution::Moved { tip: tip.clone() }
    }));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("Trepair"), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn an_unrelated_move_during_comparison_needs_no_second_replay_to_ask_the_fleet() {
    let world = moving_slowly("mine", BROKEN.len(), 300.0);
    let then = world.gate.on_recheck.lock().unwrap().take().unwrap();
    let git = world.git.clone();
    let runs = AtomicU32::new(0);
    world
        .gate
        .during_recheck(move || match runs.fetch_add(1, Ordering::SeqCst) {
            0 => then(),
            2 => {
                git.land_other(&[("c.txt", "unrelated")]);
            }
            _ => {}
        });
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification()].into());
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);
    let holders = holders(&world);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("Tverify"), "{}", reply.text);
    assert_eq!(*holders.lock().unwrap(), [None, None, None]);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 1);
    assert!(reports[0].superseded);
    assert_ne!(reports[0].key.hash, reports[0].candidate_hash);
    assert!(world.git.pushes().is_empty());
}

/// A failing check from a build family (`recheck.families`) is judged on `staging` first on the
/// next pass, filed, and skipped on the replay instead of losing passes while `staging` moves.
#[test]
fn a_build_family_check_failing_on_staging_is_filed_and_skipped_on_replay() {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world
        .hub
        .hub
        .insert_ticket(ticket_titled("t.1", "Edit a.txt"));
    {
        let mut rules = world.gate.broken_by.lock().unwrap();
        rules.extend(BROKEN.map(|text| ("unit:both", "b.txt", text)));
    }
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    super::store_verdict(&world, &super::base_of(&world));
    world.git.land_other(&[("b.txt", BROKEN[0])]);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let won = hub.other_takes("staging", || {
            let n = count.fetch_add(1, Ordering::SeqCst) as usize + 1;
            git.land_other(&[("b.txt", BROKEN[n.min(BROKEN.len() - 1)])]);
        });
        if won {
            clock.advance(120.0);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both already fails on staging"),
        "{}",
        reply.text
    );
    assert_eq!(world.hub.hub.regressions().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.turns_taken(), 1);
}

/// The ticket edits both a.txt and d.txt, but the check left to the replay reads only
/// a.txt and b.txt. A conflict in d.txt makes even this reusable check unnecessary.
#[test]
fn a_conflict_outside_the_listed_inputs_starts_no_command_or_second_pass() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    let (git, hub) = (world.git.clone(), world.hub.clone());
    world
        .gate
        .on_replay_listing
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            assert!(hub.other_takes("staging", || git.land_other(&[("d.txt", "theirs")])));
        }));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["rebase_conflict"][0], "d.txt");
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
    assert!(world.git.pushes().is_empty());
    // Only the other landing took the lease.
    assert_eq!(world.hub.acquired.lock().unwrap().len(), 1);
}

/// The fake clock stands still. A conflict must interrupt a running recheck even
/// before the four minutes that protect useful work from an ordinary input change.
#[test]
fn a_conflict_interrupts_a_running_recheck_before_it_takes_the_push_lease() {
    let world = super::turn::gated();
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    let (git, hub) = (world.git.clone(), world.hub.clone());
    world.gate.during_recheck(move || {
        assert!(hub.other_takes("staging", || git.land_other(&[("a.txt", "theirs")])));
        let activity = crate::steps::current().unwrap();
        assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
    });

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["rebase_conflict"][0], "a.txt");
    assert!(!activity.stop_requested());
    assert!(world.gate.checks_runs.lock().unwrap()[0].1.is_empty());
    assert!(world.git.pushes().is_empty());
    // Only the other landing took the lease.
    assert_eq!(world.hub.acquired.lock().unwrap().len(), 1);
}

/// A clean advance changes even an input of the check left to the replay. That
/// check counts on any tip, and the next pass can use the probe's clean merge.
#[test]
fn a_clean_probe_supplies_the_next_candidate_and_keeps_the_replays_pass() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    let head = super::checked_out(&world);
    let (git, hub) = (world.git.clone(), world.hub.clone());
    world
        .gate
        .on_replay_listing
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            assert!(hub.other_takes("staging", || git.land_other(&[("b.txt", "fixed again")])));
        }));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["passes"], 2);
    let runs = world.gate.checks_runs.lock().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].1, ["unit:both"]);
    let repo = world.git.repo.lock().unwrap();
    let pushed_on = &repo.parent[&repo.pushes[0].1];
    assert_eq!(
        repo.replays
            .iter()
            .filter(|(_, tip)| tip == pushed_on)
            .count(),
        1
    );
    assert!(repo.replays.iter().all(|(source, _)| *source == head));
}

/// A cloud landing whose build family fails on its first replay and on `staging`, and passes with
/// the change from the second replay on, although `staging` still fails it. Every later pass loses
/// its push to one of `landed`, files another machine then lands. The hub shares comparisons.
fn passes_from_the_second_replay(landed: &[&'static str]) -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.machine = "cloud-cse_test".parse().unwrap();
    world.ctx.config.land.recheck_builds = true;
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world.gate.builds.lock().unwrap().push("unit");
    let ticket = ticket_titled("t.1", "Edit a.txt");
    world.hub.hub.insert_ticket(ticket);
    let broken = BROKEN.map(|text| ("unit:both", "b.txt", text));
    world.gate.broken_by.lock().unwrap().extend(broken);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    super::store_verdict(&world, &super::base_of(&world));
    world.git.land_other(&[("b.txt", BROKEN[0])]);
    *world.hub.cloud_baselines.lock().unwrap() = Some((0..40).map(|_| verification()).collect());
    let (git, gate) = (world.git.clone(), world.gate.clone());
    let count = AtomicU32::new(0);
    world
        .gate
        .during_recheck(move || match count.fetch_add(1, Ordering::SeqCst) {
            1 => git.land_other(&[("b.txt", BROKEN[1])]),
            // The first pass's two runs, and the second's on `staging`.
            3 => gate.broken_by.lock().unwrap().clear(),
            _ => {}
        });
    let moves = landed.iter().map(|path| vec![(*path, "theirs")]);
    let mut before = world.git.landed_before_push.lock().unwrap();
    before.extend(moves);
    drop(before);
    world
}

/// The pass on the replay answers the check in every later pass, until a commit changes one of its
/// inputs. It then runs again on `staging` and on the replay.
#[test]
fn a_check_that_passed_on_the_replay_is_not_compared_again_until_its_inputs_change() {
    for (landed, runs, reports) in [
        (vec!["c.txt", "c.txt", "c.txt"], 4, 1),
        (vec!["c.txt", "c.txt", "b.txt", "c.txt"], 6, 1),
    ] {
        let world = passes_from_the_second_replay(&landed);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(reply.json.unwrap()["passes"], 2 + landed.len());
        let ran = world.gate.checks_runs.lock().unwrap().clone();
        // A pass still lists the family, because a landed commit may have added a check to it.
        let ran = ran.iter().filter(|(_, checks)| !checks.is_empty()).count();
        let reported = world.hub.baseline_reports.lock().unwrap().len();
        assert_eq!((ran, reported), (runs, reports), "{landed:?}");
        // Only the last push went through, onto the newest of the other landings.
        assert!(world.git.landed_before_push.lock().unwrap().is_empty());
        assert_eq!(world.git.pushes().len(), 1);
        let repo = world.git.repo.lock().unwrap();
        let [.., newest, pushed] = &repo.history[..] else {
            panic!("nothing landed")
        };
        assert_eq!(repo.pushes[0].1, *pushed);
        assert_eq!(repo.parent[pushed], *newest);
    }
}

/// Another machine lands an unrelated file whenever checks run and the lease is free, so a pass
/// lands only in a turn that lasts until its push. Each turn used to end when the hub answered
/// again for the failure on `staging`, and this landing gave up after 20 passes and 10 turns.
#[test]
fn a_turn_is_kept_when_the_replay_already_passed_what_fails_on_staging() {
    let world = passes_from_the_second_replay(&[]);
    let then = world.gate.on_recheck.lock().unwrap().take().unwrap();
    let (hub, git, count) = (world.hub.clone(), world.git.clone(), AtomicU32::new(0));
    world.gate.during_recheck(move || {
        then();
        if count.fetch_add(1, Ordering::SeqCst) >= 3 {
            hub.other_takes("staging", || git.land_other(&[("c.txt", "theirs")]));
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["passes"], 4);
    assert_eq!(world.hub.turns_taken(), 2);
    assert_eq!(world.hub.baseline_reports.lock().unwrap().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// Has the tip move to a commit that conflicts with `t.1` in `c.txt` during run `nth` of the
/// replay's checks, which stays open until the landing ends it. With `goes_away` the next commit
/// no longer conflicts.
fn conflicts_during_run(world: &World, nth: u32, goes_away: bool) {
    let (git, count) = (world.git.clone(), AtomicU32::new(0));
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) != nth {
            return;
        }
        let conflict = (
            "/ignite-test-trees/tree-01".into(),
            vec!["c.txt".to_owned()],
        );
        git.repo.lock().unwrap().conflicts.extend([conflict]);
        git.land_other(&[("c.txt", "theirs")]);
        let activity = crate::steps::current().expect("the landing's activity");
        assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
        if goes_away {
            git.land_other(&[("c.txt", "reverted")]);
            let mut repo = git.repo.lock().unwrap();
            repo.conflicts.clear();
            // The merge driver merges `a.txt` in the next replay too.
            repo.replay_merges
                .push_back(edits(&[("a.txt", BOTH_EDITS)]));
        }
    });
}

/// A check that failed on the replay is compared with `staging`, which may build it for many
/// minutes. That comparison went on after the change could no longer land.
#[test]
fn a_tip_that_conflicts_ends_the_comparison_of_a_failed_replay_check() {
    let world = overlapping_replay("unit:a");
    let broken = ("unit:a", "a.txt", BOTH_EDITS);
    world.gate.broken_by.lock().unwrap().push(broken);
    conflicts_during_run(&world, 1, false);

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("c.txt"), "{}", reply.text);
    assert!(!activity.stop_requested());
    // The check ran on the replay, and not on `staging`.
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    assert_eq!(runs.iter().filter(|(_, ran)| !ran.is_empty()).count(), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_replay_check_ended_for_a_conflict_that_is_gone_runs_on_the_newest_tip_before_the_push() {
    let world = overlapping_replay("unit:a");
    conflicts_during_run(&world, 0, true);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("unit:a passed on"), "{}", reply.text);
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    assert_eq!(runs.last().unwrap().1, ["unit:a"]);
    assert_eq!(world.git.pushes().len(), 1);
}
