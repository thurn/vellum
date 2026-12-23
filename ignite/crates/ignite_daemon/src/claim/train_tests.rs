use super::fakes::{World, id, ticket};
use super::{ReleaseVerb, StartVerb, lock};
use crate::server::Verb;
use crate::trees::continuation;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::TrainRepairTarget;
use ignite_core::protocol::tickets::RepairTarget;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Pin, TrainId};

#[test]
fn released_repairs_keep_their_work_and_follow_only_their_train() {
    let mut world = World::new();
    world
        .trees
        .rows
        .set(std::sync::Arc::downgrade(&world.claims))
        .unwrap();
    let reference = "refs/builds/current";
    world.ctx.config.train.enabled = true;
    world.ctx.config.repository.train = Some(reference.into());
    world.desk.add(ticket("Tq.1", "Repair", ""));
    world.desk.add(ticket("Tq.2", "Ordinary", ""));
    let start = |name: &str, worker: &str| {
        StartVerb(world.claims.clone()).run(
            &world.ctx,
            &world.request("start", &[name], "/repo", worker),
        )
    };
    let bind = |head: &str, generation| {
        let target = TrainRepairTarget {
            pin: Pin {
                train: TrainId(7),
                generation,
                head: head.parse().unwrap(),
            },
            source: None,
            defer_at: Timestamp::EPOCH.plus_seconds(7200.0),
        };
        world.git.set_tip(reference, target.pin.head.clone());
        lock(&world.desk.details)
            .get_mut(&id("Tq.1"))
            .unwrap()
            .repair_target = RepairTarget::Active(target.clone());
        target
    };
    let first = bind("bbbb", 1);
    let reply = start("Tq.1", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("at refs/builds/current bbbb"),
        "{}",
        reply.text
    );
    let landing = "only the checks that hold the train, which the ticket names, then `ignite land`";
    assert!(reply.text.contains(landing), "{}", reply.text);
    let leased = || {
        continuation::load(&lock(&world.claims.db), &"tree-01".parse().unwrap())
            .unwrap()
            .repair
    };
    assert_eq!(leased(), Some(first));
    world.trees.touch("tree-01", "file.rs");
    let req = world.request(
        "release",
        &["-m", "Resume elsewhere"],
        "/trees/tree-01",
        "local_a",
    );
    let reply = ReleaseVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let next = bind("cccc", 2);
    let reply = start("Tq.1", "local_b");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("resumes") && reply.text.contains("at refs/builds/current cccc"),
        "{}",
        reply.text
    );
    assert_eq!(leased(), Some(next));
    let ordinary = start("Tq.2", "local_c").text;
    assert!(ordinary.contains("at staging 8c1f2ab"), "{ordinary}");
    assert!(!ordinary.contains(landing), "{ordinary}");
}
