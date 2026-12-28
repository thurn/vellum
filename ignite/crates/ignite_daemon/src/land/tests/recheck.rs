//! A landing after a gate that refused the change for its own failures runs those checks alone
//! first (see `land::recheck_first`).

use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;
use ignite_store::local::land_refusals;

use super::{Landing, Records, World, world};

/// The world's landing with a daemon database, where the failures of a refused gate are kept,
/// and `unit:a` failing wherever `a.txt` holds "broken" or "still broken". The hub knows of no
/// open regression.
fn world_with_db(mode: LandMode) -> (World, Arc<Mutex<rusqlite::Connection>>) {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    let clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(db.clone()),
    });
    world.hub.hub.set_open_regressions(Vec::new());
    world.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", "broken"),
        ("unit:a", "a.txt", "still broken"),
    ]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "broken")]);
    (world, db)
}

/// Lands `t.1`, which its gate refuses for `unit:a`, then commits `text` into `a.txt`.
fn refused_then_edited(world: &World, text: &str) {
    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("the failure is yours"),
        "{}",
        refused.text
    );
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
    let path = std::path::Path::new("/ignite-test-trees/tree-01");
    world.git.commit_on(path, &[("a.txt", text)]);
}

/// The checks the last `run_checks` ran, not answered from the cache.
fn last_checks_run(world: &World) -> Vec<String> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.last().map_or_default(|(_, ran)| ran.clone())
}

#[test]
fn a_check_that_still_fails_refuses_the_next_landing_without_the_full_gate() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (world, _db) = world_with_db(mode);
        refused_then_edited(&world, "still broken");

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{mode:?}: {}", reply.text);
        assert!(reply.text.contains("ignite test unit:a"), "{}", reply.text);
        assert!(
            reply.text.contains("the failure is yours"),
            "{}",
            reply.text
        );
        assert_eq!(last_checks_run(&world), ["unit:a"], "{mode:?}");
        assert_eq!(
            world.gate.passes.lock().unwrap().len(),
            1,
            "{mode:?}: the full gate does not start"
        );
        assert!(world.git.pushes().is_empty());
    }
}

#[test]
fn a_recheck_that_passes_runs_the_full_gate_which_answers_it_from_the_cache_and_lands() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (world, db) = world_with_db(mode);
        refused_then_edited(&world, "fixed");

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{mode:?}: {}", reply.text);
        assert_eq!(last_checks_run(&world), ["unit:a"], "{mode:?}");
        let passes = world.gate.passes.lock().unwrap().clone();
        assert_eq!(passes.len(), 2, "{mode:?}: {passes:?}");
        assert!(
            !passes[1].iter().any(|check| check == "unit:a"),
            "{mode:?}: the full gate answers the recheck from the cache: {passes:?}"
        );
        let conn = db.lock().unwrap();
        assert_eq!(
            land_refusals::get(&conn, "t.1").unwrap(),
            None,
            "{mode:?}: the landed ticket's failures are forgotten"
        );
    }
}

#[test]
fn a_fleet_retry_keeps_the_first_gate_and_counts_overlapping_repairs_once() {
    use ignite_core::ids::{SessionId, TreeId};
    use ignite_core::protocol::client::Reply;
    use ignite_core::traits::Clock as _;

    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (mut world, _) = world_with_db(mode);
        std::fs::create_dir_all(&world.records).unwrap();
        let path = world.records.join("daemon.db");
        let open = || ignite_store::local::open(&path).unwrap();
        let handles =
            crate::handles::Handles::open(world.clock.clone(), Arc::new(Mutex::new(open())))
                .unwrap();
        let cache = Arc::new(crate::cache::ResultCache::new(
            open(),
            world.hub.clone(),
            world.ctx.machine.clone(),
            world.clock.clone(),
        ));
        Arc::get_mut(&mut world.landing).unwrap().records =
            Records::new(&world.records).with_retry_records(cache, "test-build".to_owned());
        let session = SessionId::new("local_a").unwrap();
        let tree = TreeId::new("tree-01").unwrap();
        let start = |verb| handles.create(verb, Some(&session), Some(&tree));

        let first = start("land");
        let refused = super::resumed::run(&world, first.as_str());
        assert_eq!(
            refused.exit,
            Exit::CheckFailed,
            "{mode:?}: {}",
            refused.text
        );
        let first_gate = refused.json.as_ref().unwrap()["landing"]["first_gate_at"].clone();
        handles.finish(&first, refused);
        let refusal = world.clock.now();

        world.clock.advance(5.0);
        let test = start("test");
        world.clock.advance(5.0);
        let build = start("run");
        world.clock.advance(10.0);
        handles.finish(&test, Reply::text(Exit::Success, "done"));
        world.clock.advance(5.0);
        handles.finish(&build, Reply::text(Exit::Success, "done"));
        world.git.commit_on(
            std::path::Path::new("/ignite-test-trees/tree-01"),
            &[("a.txt", "fixed")],
        );
        world.clock.advance(8.0);

        let retry = start("land");
        let landed = super::resumed::run(&world, retry.as_str());
        assert_eq!(landed.exit, Exit::Success, "{mode:?}: {}", landed.text);
        let timeline = &landed.json.unwrap()["landing"];
        assert!(first_gate.is_string());
        assert_eq!(timeline["first_gate_at"], first_gate);
        assert_eq!(timeline["retry"]["gap_s"], 33.0);
        assert_eq!(timeline["retry"]["breakdown"]["repair_s"], 20.0);
        assert_eq!(timeline["retry"]["breakdown"]["unattributed_s"], 13.0);
        let commands = timeline["retry"]["breakdown"]["commands"]
            .as_array()
            .unwrap();
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0]["handle"], test.as_str());
        assert_eq!(commands[1]["handle"], build.as_str());

        crate::outbox::flush(&open(), world.hub.as_ref()).unwrap();
        let waits: Vec<_> = world
            .hub
            .hub
            .stored_records()
            .into_iter()
            .filter(|record| record.family.as_deref() == Some("land:retry-wait"))
            .map(|record| {
                (
                    record.at.seconds_since(refusal),
                    record.wall_s,
                    record.cpu_s,
                )
            })
            .collect();
        assert_eq!(waits, [(5.0, 5.0, 0.0), (33.0, 8.0, 0.0)]);
    }
}

/// A landing that was stopped saves no refusal. The next one still accounts for the time in
/// between: the repair command's own records cover its time, and the rest is recorded once.
#[test]
fn a_landing_after_a_stopped_one_accounts_for_the_repair_between_them() {
    use ignite_core::ids::{SessionId, TicketId, TreeId};
    use ignite_core::protocol::client::Reply;
    use ignite_core::traits::Clock as _;

    let (mut world, _) = world_with_db(LandMode::Strict);
    std::fs::create_dir_all(&world.records).unwrap();
    let path = world.records.join("daemon.db");
    let open = || ignite_store::local::open(&path).unwrap();
    let handles =
        crate::handles::Handles::open(world.clock.clone(), Arc::new(Mutex::new(open()))).unwrap();
    let cache = Arc::new(crate::cache::ResultCache::new(
        open(),
        world.hub.clone(),
        world.ctx.machine.clone(),
        world.clock.clone(),
    ));
    Arc::get_mut(&mut world.landing).unwrap().records =
        Records::new(&world.records).with_retry_records(cache, "test-build".to_owned());
    let session = SessionId::new("local_a").unwrap();
    let tree = TreeId::new("tree-01").unwrap();
    let start = |verb| handles.create(verb, Some(&session), Some(&tree));

    let first = start("land");
    let ticket: TicketId = "t.1".parse().unwrap();
    world
        .landing
        .records
        .begin_run(&ticket, &first, world.clock.now());
    world.clock.advance(30.0);
    handles.finish_stopped(&first, Reply::text(Exit::CheckFailed, "stopped"));
    let stopped = world.clock.now();

    world.clock.advance(5.0);
    let test = start("test");
    world.clock.advance(10.0);
    handles.finish(&test, Reply::text(Exit::Success, "done"));
    world.git.commit_on(
        std::path::Path::new("/ignite-test-trees/tree-01"),
        &[("a.txt", "fixed")],
    );
    world.clock.advance(8.0);

    let retry = start("land");
    let landed = super::resumed::run(&world, retry.as_str());

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let line = format!("after {first} ended without a verdict. Repair commands occupied 10 s");
    assert!(landed.text.contains(&line), "{}", landed.text);
    let breakdown = &landed.json.unwrap()["landing"]["retry"]["breakdown"];
    assert_eq!(breakdown["repair_s"], 10.0);
    assert_eq!(breakdown["unattributed_s"], 13.0);
    crate::outbox::flush(&open(), world.hub.as_ref()).unwrap();
    let waits: Vec<_> = world
        .hub
        .hub
        .stored_records()
        .into_iter()
        .filter(|record| record.family.as_deref() == Some("land:retry-wait"))
        .map(|record| (record.at.seconds_since(stopped), record.wall_s))
        .collect();
    assert_eq!(waits, [(5.0, 5.0), (23.0, 8.0)]);
}

#[test]
fn with_the_key_off_the_next_landing_runs_the_full_gate() {
    let (mut world, _db) = world_with_db(LandMode::Strict);
    world.ctx.config.land.recheck_failures_first = false;
    refused_then_edited(&world, "still broken");

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 2);
}

#[test]
fn a_check_with_another_tickets_open_regression_is_not_rechecked() {
    let (world, _db) = world_with_db(LandMode::Strict);
    refused_then_edited(&world, "still broken");
    world
        .hub
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            check: "unit:a".parse().unwrap(),
            ticket: "t.9".parse().unwrap(),
            off: false,
            retiring: false,
        }]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(world.gate.passes.lock().unwrap().len(), 2, "{}", reply.text);
}

#[test]
fn a_consumer_failure_on_the_moved_tip_blocks_publication() {
    use super::races::{CORE, IGNITE_B, cloud_ignite_change_with};

    let world = cloud_ignite_change_with(vec![
        ("rel:independent", vec![CORE]),
        ("rel:consumer", vec![CORE, IGNITE_B]),
    ]);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(IGNITE_B, "new API")]));
    let other = world.clone();
    world.queue_hook(move || {
        other
            .gate
            .failing
            .lock()
            .unwrap()
            .insert("rel:consumer".to_owned());
    });

    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(
        *world.gate.passes.lock().unwrap(),
        [
            vec!["rel:independent", "rel:consumer"],
            vec!["rel:consumer"]
        ]
    );
    assert!(world.git.pushes().is_empty());
    assert!(super::release::released(&world).is_empty());
    assert!(world.landings().is_empty());
    assert!(reply.text.contains("rel:consumer"), "{}", reply.text);
    assert_eq!(
        reply.json.unwrap()["landing"]["passes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

/// Staging advances during a slow history read. The replay then pushes successfully but
/// loses the reply. Retrying must find the published commit without another gate or push.
#[test]
fn a_delayed_history_page_on_a_moving_tip_is_charged_once_and_publishes_once() {
    use std::sync::atomic::Ordering;

    use ignite_core::protocol::hub::CHECK_STATS_PAGE_SIZE;

    use crate::checks::{HubHistory, sources};
    use crate::hubclient::tests::FakeHttpHub;
    use crate::steps::{Kind, Steps, Work};

    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let land = Steps::new(world.clock.clone()).begin(Kind::Verb("land".into()), Work::default());
    let _entered = land.enter();
    let clock = world.clock.clone();
    let git = world.git.clone();
    let hub = FakeHttpHub::start(move |_, path, _| {
        clock.advance(19.0);
        let after = path.contains("&after=");
        if !after {
            git.land_other(&[("b.txt", "other")]);
        }
        // The old row limit would require a second trip for the last check.
        let limit = path
            .split_once("limit=")
            .unwrap()
            .1
            .split('&')
            .next()
            .unwrap();
        let limit = limit.parse::<usize>().unwrap();
        let start = if after { limit } else { 0 };
        let end = (start + limit).min(CHECK_STATS_PAGE_SIZE + 1);
        let checks = (start..end)
            .map(|i| {
                serde_json::json!({
                    "check": format!("unit:{i:05}"), "family": "unit", "state": "on",
                    "areas": [], "median_cost": 1.0, "unit": "cpu_s"
                })
            })
            .collect::<Vec<_>>();
        let next = (end <= CHECK_STATS_PAGE_SIZE).then(|| format!("unit:{:05}", end - 1));
        (
            200,
            serde_json::json!({
                "family": "unit", "family_rate": 0.0, "checks": checks, "next_after": next
            })
            .to_string(),
        )
    });
    let history = HubHistory {
        base: format!("http://127.0.0.1:{}/test/api", hub.port),
        token: "test".into(),
    };
    let clock = world.clock.clone();
    world.queue_hook(move || {
        let stats = sources::stats_of(&history, ["unit"].into_iter(), &[String::new()], None);
        assert_eq!(stats["unit"].checks.len(), CHECK_STATS_PAGE_SIZE + 1);
        clock.advance(7.0);
    });
    world
        .git
        .push_lands_then_fails
        .store(true, Ordering::SeqCst);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 2);
    let waits = land.wait_intervals();
    let waits = &waits["hub"];
    assert_eq!(waits.len(), 1);
    assert_eq!(
        waits[0].what,
        "the hub for GET /checks/stats (unit, page 1)"
    );
    assert_eq!(waits[0].at, waits[0].started.plus_seconds(19.0));

    let again = world.land_as("tree-01", "local_a");
    assert_eq!(again.exit, Exit::Success, "{}", again.text);
    assert_eq!(hub.seen().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.landings().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}
