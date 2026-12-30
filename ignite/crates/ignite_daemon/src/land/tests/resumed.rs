//! A landing that is run again under its handle, because its verb process died or its build was
//! recalled, goes on from the gate its earlier run passed (see `land::progress`).

use ignite_core::config::LandMode;
use ignite_core::ids::{CheckName, Handle};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::OpenRegression;

use super::{World, world};
use crate::steps::{self, Kind, Work};

/// Lands `t.1` as one run of the landing `handle`, as a verb process does.
pub(super) fn run(world: &World, handle: &str) -> Reply {
    let steps = steps::Steps::new(world.clock.clone());
    let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    activity.attach_handle(&Handle::new(handle).unwrap());
    let _entered = activity.enter();
    world.land_as("tree-01", "local_a")
}

/// Ends the next run of the landing once its gate has passed: it is stopped as it takes the
/// lease for its push.
fn ends_after_its_gate(world: &World) {
    world.hub.on_acquire(|_| {
        if let Some(activity) = steps::current() {
            let _ = activity.request_stop();
        }
    });
}

fn held(check: &str, off: bool) -> OpenRegression {
    OpenRegression {
        check: check.parse().unwrap(),
        ticket: "t.1".parse().unwrap(),
        off,
        retiring: false,
    }
}

/// `t.1`, which holds the regressions `open`, after a landing `L-1` that ended between its gate
/// and its push.
fn cut_off_after_the_gate(mode: LandMode, open: &[OpenRegression]) -> World {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    world.hub.hub.set_open_regressions(open.to_vec());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    ends_after_its_gate(&world);
    let ended = run(&world, "L-1");
    assert_ne!(ended.exit, Exit::Success, "{}", ended.text);
    assert!(world.git.pushes().is_empty());
    assert_eq!(gates(&world), 1);
    world.hub.on_acquire(|_| {});
    world.clock.advance(100.0);
    world
}

fn gates(world: &World) -> usize {
    world.gate.judged.lock().unwrap().len()
}

/// No stored verdict serves these tickets, because their landing must know which checks passed.
/// The off check is switched on by the gate that the first run passed.
#[test]
fn a_landing_run_again_lands_without_repeating_its_gate() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        for off in [true, false] {
            let world = cut_off_after_the_gate(mode, &[held("unit:a", off)]);

            let reads = world.git.repo.lock().unwrap().tree_id_reads;
            let reply = run(&world, "L-1");

            assert_eq!(reply.exit, Exit::Success, "{mode:?} {off}: {}", reply.text);
            assert_eq!(gates(&world), 1, "{mode:?} {off}: {}", reply.text);
            assert!(
                reply.text.contains("resumed  from the gate"),
                "{}",
                reply.text
            );
            assert!(
                reply
                    .text
                    .contains("100 s in earlier runs that were cut off"),
                "{}",
                reply.text
            );
            if mode == LandMode::Strict {
                // The first pass already read the Git tree ID to record its gate.
                assert!(reads > 0);
                assert_eq!(world.git.repo.lock().unwrap().tree_id_reads, reads);
            }
            assert_eq!(world.git.pushes().len(), 1);
            assert_eq!(world.landings().len(), 1);
            let landed = &world.landings()[0];
            let on: &[CheckName] = if off {
                &["unit:a".parse().unwrap()]
            } else {
                &[]
            };
            assert_eq!(landed.switch_on, on, "{mode:?}");
            let passes: Vec<_> = landed.work.repair_passes.iter().map(|k| &k.check).collect();
            assert_eq!(passes, [&"unit:a".parse::<CheckName>().unwrap()]);
        }
    }
}

#[test]
fn a_resumed_landing_reuses_completed_formatting_and_retries_failed_formatting() {
    use std::sync::atomic::Ordering;

    for mode in [LandMode::Strict, LandMode::Verdict] {
        for failed in [false, true] {
            let fixes = if failed {
                Vec::new()
            } else {
                vec![("a.txt", "formatted")]
            };
            let (mut world, format) = super::format::format_world(fixes);
            world.ctx.config.land.mode = mode;
            world
                .hub
                .hub
                .set_open_regressions(vec![held("unit:a", true)]);
            world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
            format.fails.store(failed, Ordering::Relaxed);
            ends_after_its_gate(&world);
            let interrupted = run(&world, "L-1");
            assert_ne!(interrupted.exit, Exit::Success, "{}", interrupted.text);
            assert!(world.git.pushes().is_empty());
            world.hub.on_acquire(|_| {});
            world.clock.advance(100.0);

            let reply = run(&world, "L-1");

            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert_eq!(gates(&world), 1);
            assert_eq!(world.git.pushes().len(), 1);
            let calls = if failed { 2 } else { 1 };
            assert_eq!(format.given.lock().unwrap().len(), calls);
            assert_eq!(
                *format.steps.lock().unwrap(),
                vec!["preparing landing format"; calls],
            );
            let timing = &reply.json.unwrap()["landing"];
            assert_eq!(timing["cut_off_s"], 100.0);
            assert_eq!(timing["took_s"], 100.0);
            if failed {
                assert!(
                    reply
                        .text
                        .contains("the formatter `rustfmt {files}` failed")
                );
            } else {
                assert!(reply.text.contains("2 formatters ran: committed"));
            }
        }
    }
}

#[test]
fn an_interrupted_landing_survives_a_proxy_restart_without_publishing_twice() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ignite_core::protocol::hub::OpenRegressions;

    use crate::cloud::tests::cloud_hub_for;
    use crate::hubclient::tests::FakeHttpHub;

    let open = held("unit:a", true);
    let world = cut_off_after_the_gate(LandMode::Strict, std::slice::from_ref(&open));
    let answer = serde_json::to_string(&OpenRegressions {
        regressions: vec![open],
    })
    .unwrap();
    let calls = AtomicUsize::new(0);
    let proxy = FakeHttpHub::start(move |method, path, _| {
        assert_eq!(method, "GET");
        assert_eq!(path, "/cloud/v1/regressions/open");
        if calls.fetch_add(1, Ordering::Relaxed) < 6 {
            (502, "Bad Gateway".to_owned())
        } else {
            (200, answer.clone())
        }
    });
    *world.hub.gate_reader.lock().unwrap() =
        Some(cloud_hub_for(proxy.port, "t.1".parse().unwrap()));

    let reply = run(&world, "L-1");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("resumed  from the gate"),
        "{}",
        reply.text
    );
    assert!(proxy.seen.lock().unwrap().len() >= 7);
    assert_eq!(gates(&world), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.landings().len(), 1);
}

#[test]
fn a_saved_gate_serves_only_its_own_handle() {
    let world = cut_off_after_the_gate(LandMode::Strict, &[held("unit:a", true)]);
    let reply = run(&world, "L-2");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(gates(&world), 2);
    assert!(!reply.text.contains("cut off"), "{}", reply.text);
}

/// The saved gate says nothing about a check switched off since, nor about a moved tip.
#[test]
fn a_run_again_gates_as_usual_once_anything_the_gate_depended_on_changed() {
    let held_since = cut_off_after_the_gate(LandMode::Strict, &[held("unit:a", true)]);
    held_since
        .hub
        .hub
        .set_open_regressions(vec![held("unit:a", true), held("unit:b", true)]);
    let moved = cut_off_after_the_gate(LandMode::Strict, &[held("unit:a", true)]);
    moved.git.land_other(&[("c.txt", "theirs")]);
    for world in [held_since, moved] {
        let reads = world.git.repo.lock().unwrap().tree_id_reads;
        let reply = run(&world, "L-1");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(gates(&world), 2, "{}", reply.text);
        assert!(world.git.repo.lock().unwrap().tree_id_reads > reads);
        assert_eq!(world.git.pushes().len(), 1);
        assert_eq!(world.landings().len(), 1);
        assert!(!reply.text.contains("resumed"), "{}", reply.text);
    }
}

/// A verb process takes 1 to 5 seconds to start, which every landing once reported as time lost
/// to restarts.
#[test]
fn a_landing_that_nothing_cut_off_reports_no_lost_time() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        for open in [vec![], vec![held("unit:a", true)]] {
            let mut world = world();
            world.ctx.config.land.mode = mode;
            world.hub.hub.set_open_regressions(open);
            *world.gate.handle_began.lock().unwrap() = Some(world.ctx.clock.now());
            world.clock.advance(5.0);
            world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);

            let reply = run(&world, "L-1");

            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert!(!reply.text.contains("cut off"), "{}", reply.text);
            assert!(reply.text.contains("landing  took 5 s"), "{}", reply.text);
            assert_eq!(reply.json.unwrap()["landing"]["cut_off_s"], 0.0);
        }
    }
}

#[test]
fn a_command_that_exits_during_restart_serves_one_landing() {
    use std::sync::{Arc, Mutex};

    use ignite_core::traits::Launcher;
    use ignite_store::local::{open_in_memory, rows, trees};

    use crate::handles::{Handles, Waited};
    use crate::server::{Registry, Server};
    use crate::steps::uncovered::INTERRUPTED;

    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let request = world.request("land", "tree-01", "local_a", &["-m", "the note"]);
    let conn = open_in_memory().unwrap();
    let tree = rows::Tree {
        id: "tree-01".into(),
        path: request.cwd.display().to_string(),
        kind: "ticket".into(),
        ticket: Some("t.1".into()),
        session: Some("local_a".into()),
        branch: None,
        built_commit: None,
        leased_at: None,
        last_used: None,
        owner: None,
        landing_refused_by_freeze: false,
        verifies_staging: false,
        state: "leased".into(),
    };
    trees::upsert(&conn, &tree).unwrap();
    let db = Arc::new(Mutex::new(conn));
    let first = Handles::open(world.clock.clone(), db.clone()).unwrap();
    let handle = first.create_for(
        "land",
        request.session.as_ref(),
        Some(&tree.id.parse().unwrap()),
        Some(&request),
    );
    let activity =
        steps::Steps::new(world.clock.clone()).begin(Kind::Verb("land".into()), Work::default());
    ignite_store::local::verb_waits::set(&db.lock().unwrap(), &activity.waits_so_far(&handle))
        .unwrap();
    drop(first);

    world.clock.advance(41.0);
    let (launcher, command) =
        crate::adopt::tests::finished_during_adoption(&world.records, &handle, 0);
    world.queue_hook(move || {
        let resumed = steps::current().unwrap();
        assert_eq!(launcher.run(&command).exit, Some(0));
        assert_eq!(launcher.waiting(), 0);
        let waits = resumed.wait_intervals();
        let gap = &waits[INTERRUPTED];
        assert_eq!(gap.len(), 1);
        assert_eq!(gap[0].at.seconds_since(gap[0].started), 41.0);
        assert_eq!(
            gap[0].what,
            "the landing ran again after this checkpoint gap"
        );
    });

    // Reopen the running handle in a new daemon. A further restart must find its
    // final reply without running the landing a second time.
    let restart = || {
        let mut registry = Registry::default();
        registry.register_resumable(Box::new(super::LandVerb {
            landing: world.landing.clone(),
        }));
        Server::with_steps(
            world.ctx.clone(),
            registry,
            Some(db.clone()),
            Arc::new(steps::Steps::new(world.clock.clone())),
        )
        .unwrap()
    };
    let reply = || {
        let server = restart();
        let Waited::Done(done) = server.handles().wait(&handle, 60, None) else {
            panic!("the original handle has no final reply");
        };
        assert_eq!(done.exit, Exit::Success, "{}", done.text);
        done
    };
    let landed = reply();
    assert_eq!(reply(), landed);
    assert_eq!(gates(&world), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.landings().len(), 1);
    assert_eq!(world.trees.released.lock().unwrap().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(
        std::fs::read_dir(world.records.join("runs"))
            .unwrap()
            .count(),
        1
    );
}

/// Work after a successful landing belongs to the new claim, even if the same
/// worker gets the same checkout back.
#[test]
fn a_successful_reclaim_starts_a_new_landing_timeline() {
    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "first")]);
    let landed = run(&world, "L-1");
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let first = landed.json.unwrap()["landing"]["first_gate_at"].clone();

    world.clock.advance(60.0);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "second")]);
    let landed = run(&world, "L-2");
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let timing = &landed.json.unwrap()["landing"];
    assert_ne!(timing["first_gate_at"], first);
    assert!(timing["retry"].is_null());
    assert_eq!(timing["cut_off_s"], 0.0);
    assert_eq!(gates(&world), 2);
}

#[test]
fn train_repair_exports_work_and_wait_before_its_new_gate() {
    use std::sync::{Arc, Mutex};

    use crate::handles::Handles;
    use crate::land::records::Records;
    use ignite_core::traits::Clock as _;

    let (mut world, _, pin) = super::train::repair();
    std::fs::create_dir_all(&world.records).unwrap();
    let open = || ignite_store::local::open(&world.records.join("daemon.db")).unwrap();
    let handles = Handles::open(world.clock.clone(), Arc::new(Mutex::new(open()))).unwrap();
    let cache = Arc::new(crate::cache::ResultCache::new(
        open(),
        world.hub.clone(),
        world.ctx.machine.clone(),
        world.clock.clone(),
    ));
    Arc::get_mut(&mut world.landing).unwrap().records =
        Records::new(&world.records).with_retry_records(cache, "test-build".to_owned());

    let session = "local_a".parse().unwrap();
    let tree = "tree-01".parse().unwrap();
    let start = |verb| handles.create(verb, Some(&session), Some(&tree));
    world
        .gate
        .failing
        .lock()
        .unwrap()
        .insert("rel:build".into());
    let first = start("land");
    let refused = run(&world, first.as_str());
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    handles.finish(&first, refused);
    let ended = world.clock.now();

    world.clock.advance(3.0);
    let test = start("test");
    world.clock.advance(2.0);
    let check = start("check");
    world.clock.advance(5.0);
    handles.finish(&test, Reply::text(Exit::Success, "done"));
    world.clock.advance(2.0);
    handles.finish(&check, Reply::text(Exit::Success, "done"));
    world.clock.advance(4.0);
    world.gate.failing.lock().unwrap().clear();
    super::train::compete(&world, &pin);
    let next = start("land");
    let landed = run(&world, next.as_str());
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let timing = &landed.json.unwrap()["landing"];
    assert_eq!(timing["train"], pin.train.0);
    assert_eq!(timing["retry"]["breakdown"]["repair_s"], 9.0);
    assert_eq!(timing["retry"]["breakdown"]["unattributed_s"], 7.0);
    assert_eq!(timing["started_at"], timing["retry"]["resumed_at"]);

    crate::outbox::flush(&open(), world.hub.as_ref()).unwrap();
    let intervals: Vec<_> = world
        .hub
        .hub
        .stored_records()
        .into_iter()
        .filter_map(|record| {
            let kind = record.family?.strip_prefix("land:retry-")?.to_owned();
            assert!(record.waiting_for.unwrap().contains("was refused"));
            Some((kind, record.at.seconds_since(ended), record.wall_s))
        })
        .collect();
    assert_eq!(
        intervals,
        [
            ("repair".to_owned(), 12.0, 9.0),
            ("wait".to_owned(), 3.0, 3.0),
            ("wait".to_owned(), 16.0, 4.0),
        ]
    );
}
