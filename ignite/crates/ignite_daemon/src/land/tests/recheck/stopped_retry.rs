//! A retry after a stopped landing, which left no refusal.

use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;

use super::super::Records;
use super::world_with_db;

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
        .begin_run(&ticket, &first, world.clock.now(), None);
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
    let landed = super::super::resumed::run(&world, retry.as_str());

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let line = format!("after {first} ended without a verdict. Repair commands occupied 10 s");
    assert!(landed.text.contains(&line), "{}", landed.text);
    let breakdown = &landed.json.unwrap()["landing"]["retry"]["breakdown"];
    assert_eq!(breakdown["preceding"], "no-verdict");
    assert_eq!(breakdown["repair_s"], 10.0);
    assert_eq!(breakdown["unattributed_s"], 13.0);
    crate::outbox::flush(&open(), world.hub.as_ref()).unwrap();
    let records = world.hub.hub.stored_records();
    let repairs: Vec<_> = records
        .iter()
        .filter(|record| record.family.as_deref() == Some("land:retry-repair"))
        .map(|record| (record.at.seconds_since(stopped), record.wall_s))
        .collect();
    let waits: Vec<_> = records
        .iter()
        .filter(|record| record.family.as_deref() == Some("land:retry-wait"))
        .map(|record| (record.at.seconds_since(stopped), record.wall_s))
        .collect();
    assert_eq!(repairs, [(15.0, 10.0)]);
    assert_eq!(waits, [(5.0, 5.0), (23.0, 8.0)]);
}
