//! A landing by verdict whose failing check fails on `staging` too, while `staging` moves during
//! every run of the check there. The landing must end: on 2026-12-23 two landings ran the same
//! test on each new tip for up to 95 minutes, in a pass that no comment mentioned.

use std::sync::atomic::{AtomicU32, Ordering};

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::BaselineResolution;
use ignite_core::protocol::tickets::Operation;

use super::super::ticket_titled;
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
            clock.advance(300.0);
        }
    });
    world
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
    // The gate's comparison, the first replay and its comparison, the check on the second tip,
    // and the check in the turn.
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 5);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// Every pass that lost the tip is counted and posted, so that a landing that runs for long can
/// be told from one that is stuck.
#[test]
fn each_pass_that_lost_the_tip_during_the_comparison_is_commented() {
    let world = moving("mine", BROKEN.len());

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
        let world = moving("bad", broken);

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
