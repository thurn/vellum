//! The record that a landing leaves when it ends without landing (see `land::records::refusal`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::fakes::FakeHub;
use ignite_core::ids::{Handle, SessionId, TicketId, TreeId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{LAND_REFUSAL, Record};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::Clock as _;

use super::{Landing, Records, World, resumed, world};
use crate::cache::ResultCache;
use crate::handles::Handles;
use crate::land::env::ChecksGate;

/// `world` with a daemon database, so that its landings can leave records, and `t.1` ready to
/// land `a.txt`.
fn recording() -> (World, Handles) {
    let mut world = world();
    std::fs::create_dir_all(&world.records).unwrap();
    let path = world.records.join("daemon.db");
    let open = || ignite_store::local::open(&path).unwrap();
    let db = Arc::new(std::sync::Mutex::new(open()));
    let handles = Handles::open(world.clock.clone(), db).unwrap();
    let cache = Arc::new(ResultCache::new(
        open(),
        world.hub.clone(),
        world.ctx.machine.clone(),
        world.clock.clone(),
    ));
    let records = Records::new(&world.records).with_retry_records(cache, "test-build".to_owned());
    Arc::get_mut(&mut world.landing).unwrap().records = records;
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    (world, handles)
}

fn landing(handles: &Handles) -> Handle {
    let session = SessionId::new("local_a").unwrap();
    let tree = TreeId::new("tree-01").unwrap();
    handles.create("land", Some(&session), Some(&tree))
}

fn refusals(hub: &FakeHub) -> Vec<Record> {
    let records = hub.stored_records().into_iter();
    records.filter(|r| r.verb == LAND_REFUSAL).collect()
}

/// The reasons and checks of the refusals that `world` sent.
fn sent(world: &World) -> Vec<(String, Vec<String>)> {
    let conn = ignite_store::local::open(&world.records.join("daemon.db")).unwrap();
    crate::outbox::flush(&conn, world.hub.as_ref()).unwrap();
    let records = refusals(&world.hub.hub).into_iter();
    records
        .map(|r| (r.family.unwrap(), r.refusal.unwrap().checks))
        .collect()
}

fn reason(name: &str, checks: &[&str]) -> (String, Vec<String>) {
    let checks = checks.iter().map(|&check| check.to_owned()).collect();
    (name.to_owned(), checks)
}

/// The gate runs a real check command, which fails. The hub gets the failed command and why the
/// landing was refused.
#[test]
fn a_landing_with_a_failing_check_leaves_the_failure_and_the_reason() {
    let (checks, launcher, hub, dir) = crate::checks::tests::failing_runner();
    let mut world = world();
    world.ctx.launcher = launcher;
    let clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        records: Records::new(&world.records)
            .with_retry_records(checks.cache().clone(), "test-build".to_owned()),
        gate: Arc::new(ChecksGate {
            checks: checks.clone(),
        }),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: None,
    });
    // The runner has one directory for every tree, so it follows the landing to the base, where the
    // check passes.
    world.git.land_other(&[("src/a.py", "base")]);
    world.hold("tree-01", "t.1", "local_a", &[("src/a.py", "mine")]);
    world.git.start(&dir, &[("src/a.py", "mine")]);
    let git = world.git.clone();
    *world.trees.on_replay_checkout.lock().unwrap() =
        Some(Box::new(move |at| git.check_out(&dir, at)));

    let refused = resumed::run(&world, "L-1");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    crate::outbox::flush(&checks.cache().conn(), hub.as_ref()).unwrap();
    let failed: Vec<Record> = (hub.stored_records().into_iter())
        .filter(|r| r.outcome == Some(Outcome::Fail) && r.verb == "land")
        .collect();
    assert!(!failed.is_empty(), "{}", refused.text);
    for record in failed {
        assert_eq!(record.class, Class::Land);
        assert_eq!(record.family.as_deref(), Some("unit"));
        assert!(record.wall_s > 0.0);
    }
    let [reason] = refusals(&hub).try_into().unwrap();
    assert_eq!(reason.family.as_deref(), Some("failed-checks"));
    assert_eq!(reason.class, Class::Land);
    assert_eq!(reason.outcome, None);
    assert_eq!(reason.ticket, Some("t.1".parse().unwrap()));
    assert_eq!(reason.refusal.unwrap().checks, ["unit:a"]);
}

#[test]
fn a_landing_that_lands_leaves_no_refusal() {
    let (world, handles) = recording();
    let landed = resumed::run(&world, landing(&handles).as_str());
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert_eq!(sent(&world), []);
}

/// The push was applied, but neither its answer nor the branch could be read.
#[test]
fn a_landing_that_gets_no_answer_leaves_the_stage() {
    let (world, handles) = recording();
    let lost = &world.git.push_lands_then_fails;
    lost.store(true, std::sync::atomic::Ordering::SeqCst);
    let refused = resumed::run(&world, landing(&handles).as_str());
    assert_eq!(refused.exit, Exit::Unreachable, "{}", refused.text);
    assert!(refused.text.contains("without a second push"));
    assert_eq!(sent(&world), [reason("unreachable", &[])]);
    let stage = refusals(&world.hub.hub)[0].refusal.clone().unwrap().stage;
    let pushed = world.git.tip_now();
    let expected = format!("pushing {} to staging", super::super::short(&pushed));
    assert_eq!(stage, Some(expected));
}

#[test]
fn a_conflict_and_a_tip_that_keeps_moving_name_their_reason() {
    let (world, handles) = recording();
    let tree = PathBuf::from("/ignite-test-trees/tree-01");
    let files = vec!["a.txt".to_owned()];
    world.git.repo.lock().unwrap().conflicts.insert(tree, files);
    let refused = resumed::run(&world, landing(&handles).as_str());
    assert_eq!(refused.exit, Exit::Conflict, "{}", refused.text);
    assert_eq!(sent(&world), [reason("conflict", &[])]);
    let conflicted = refusals(&world.hub.hub)[0].refusal.clone().unwrap();
    assert_eq!(conflicted.conflicts, ["a.txt"]);

    // The same reason and files when the tip comes to conflict while the gate runs.
    let (world, handles) = recording();
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    let git = world.git.clone();
    world.queue_hook(move || {
        git.land_other(&[("a.txt", "theirs")]);
        let activity = crate::steps::current().expect("the landing's activity");
        assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
    });
    let handle = landing(&handles);
    let (_, refused) = super::watch::in_activity(|| resumed::run(&world, handle.as_str()));
    assert_eq!(refused.exit, Exit::Conflict, "{}", refused.text);
    assert_eq!(sent(&world), [reason("conflict", &[])]);
    let conflicted = refusals(&world.hub.hub)[0].refusal.clone().unwrap();
    assert_eq!(conflicted.conflicts, ["a.txt"]);

    let (world, handles) = recording();
    for n in 0..super::super::MAX_PASSES {
        let git = world.git.clone();
        world.queue_hook(move || git.land_other(&[("c.txt", &format!("other {n}"))]));
    }
    let refused = resumed::run(&world, landing(&handles).as_str());
    assert!(refused.text.contains("gave up after"), "{}", refused.text);
    assert_eq!(sent(&world), [reason("moved-tip", &[])]);
}

/// A landing whose process died says nothing itself. The ticket's next landing reports it once,
/// and does not report one that was refused, which had already said why.
#[test]
fn a_landing_that_was_cut_off_is_reported_by_the_next_one() {
    let (world, handles) = recording();
    let ticket: TicketId = "t.1".parse().unwrap();
    let first = landing(&handles);
    let records = &world.landing.records;
    records.begin_run(&ticket, &first, world.clock.now(), None);
    world.clock.advance(30.0);
    handles.finish(&first, Reply::text(Exit::CheckFailed, "its process died"));
    let died = world.clock.now();
    world.clock.advance(60.0);
    let failing = || world.gate.failing.lock().unwrap();
    failing().insert("unit:a".to_owned());

    let refused = resumed::run(&world, landing(&handles).as_str());
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    let expected = [reason("cut-off", &[]), reason("failed-checks", &["unit:a"])];
    assert_eq!(sent(&world), expected);
    let cut_off = &refusals(&world.hub.hub)[0];
    assert_eq!(cut_off.at, died);
    assert_eq!(cut_off.session, Some(SessionId::new("local_a").unwrap()));

    failing().clear();
    let path = Path::new("/ignite-test-trees/tree-01");
    world.git.commit_on(path, &[("a.txt", "fixed")]);
    let landed = resumed::run(&world, landing(&handles).as_str());
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert_eq!(sent(&world), expected);
}

#[test]
fn a_stopped_landing_says_so() {
    let (world, handles) = recording();
    world.hub.on_acquire(|_| {
        if let Some(activity) = crate::steps::current() {
            let _ = activity.request_stop();
        }
    });
    let stopped = resumed::run(&world, landing(&handles).as_str());
    assert_ne!(stopped.exit, Exit::Success, "{}", stopped.text);
    assert_eq!(sent(&world), [reason("stopped", &[])]);
}
