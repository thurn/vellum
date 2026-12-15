//! `ignite release` from a stack whose parent failed its gate or is being repaired.
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{StackAction, StackRequest};

use super::fakes::{World, id, session, ticket};
use super::{ReleaseVerb, StartVerb, lock};
use crate::server::Verb;
use crate::trees::continuation::{self, Lease, Phase, Stack};

const WORKER: &str = "local_worker";

// Starts `Tq.1` in tree-01 and makes the tree a stack in `phase`, whose successor is `Tq.2`.
fn stacked(phase: Phase) -> World {
    let world = World::new();
    world
        .trees
        .rows
        .set(std::sync::Arc::downgrade(&world.claims))
        .unwrap();
    world.desk.add(ticket("Tq.1", "Parent", ""));
    world.desk.add(ticket("Tq.2", "Successor", ""));
    let start = world.request("start", &["Tq.1"], "/repo", WORKER);
    let reply = StartVerb(world.claims.clone()).run(&world.ctx, &start);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    lock(&world.desk.holders).insert(id("Tq.2"), session(WORKER));
    let mut details = lock(&world.desk.details);
    details.get_mut(&id("Tq.2")).unwrap().ticket.assignee = Some(WORKER.to_owned());
    drop(details);
    let (holder, branch) = if phase == Phase::Paused {
        ("Tq.2", "stack:paused")
    } else {
        ("Tq.1", "stack:repair")
    };
    let db = lock(&world.claims.db);
    db.execute(
        "UPDATE trees SET ticket=?1,branch=?2 WHERE id='tree-01'",
        [holder, branch],
    )
    .unwrap();
    let leased_at: String = db
        .query_row("SELECT leased_at FROM trees WHERE id='tree-01'", [], |r| {
            r.get(0)
        })
        .unwrap();
    let stack = Stack {
        request: StackRequest {
            machine: world.ctx.machine.clone(),
            session: session(WORKER),
            tree: "tree-01".parse().unwrap(),
            parent: id("Tq.1"),
            commit: "1".repeat(40).parse().unwrap(),
            action: StackAction::Begin,
            pressure: None,
        },
        leased_at,
        parent_branch: "ignite/Tq.1".to_owned(),
        child: id("Tq.2"),
        child_branch: "stack/Tq.2".to_owned(),
        base: "1".repeat(40).parse().unwrap(),
        phase,
    };
    let lease = Lease {
        repair: None,
        bundle: false,
        stack: Some(stack),
    };
    let tree = "tree-01".parse().unwrap();
    continuation::save(&db, &tree, &session(WORKER), &id(holder), &lease).unwrap();
    drop(db);
    world
}

#[test]
fn a_release_from_a_failed_or_repaired_parent_gives_back_both_tickets_and_keeps_both_branches() {
    for phase in [Phase::Paused, Phase::Repair] {
        let world = stacked(phase);
        let req = world.request("release", &["-m", "Cannot pass"], "/trees/tree-01", WORKER);
        let reply = ReleaseVerb(world.claims.clone()).run(&world.ctx, &req);
        assert_eq!(reply.exit, Exit::Success, "{phase:?}: {}", reply.text);
        assert!(
            reply.text.contains("successor Tq.2 saved as ignite/Tq.2"),
            "{}",
            reply.text
        );
        let releases = lock(&world.desk.releases);
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0].ticket, id("Tq.1"));
        assert_eq!(releases[0].saved.branch, "ignite/Tq.1");
        assert!(releases[0].note.contains("Tq.2 is saved as ignite/Tq.2"));
        let saved = lock(&world.trees.saved);
        assert!(saved.contains_key(&id("Tq.1")) && saved.contains_key(&id("Tq.2")));
        assert_eq!(lock(&world.trees.resets).as_slice(), [id_tree()]);
        assert!(world.claims.held_for_session(&session(WORKER)).is_none());
    }
}

fn id_tree() -> ignite_core::ids::TreeId {
    "tree-01".parse().unwrap()
}

#[test]
fn a_lease_that_moved_through_a_stack_is_still_freed_when_its_ticket_is_lost() {
    // The stack moved the lease from Tq.1 to its successor and back to an ordinary branch.
    // Each move used to rebuild the held entry from the tree row, forgetting when the session
    // leased the tree, so a successor reopened at the hub kept its tree for good.
    let world = stacked(Phase::Paused);
    world.claims.tick(&world.ctx);
    lock(&world.claims.db)
        .execute(
            "UPDATE trees SET branch='stack/Tq.2' WHERE id='tree-01'",
            [],
        )
        .unwrap();
    world.claims.tick(&world.ctx);
    let held = world.claims.held_for_session(&session(WORKER)).unwrap();
    assert_eq!(held.ticket, id("Tq.2"));
    world.desk.reopen("Tq.2");
    world.claims.tick(&world.ctx);
    assert!(world.claims.held_for_session(&session(WORKER)).is_none());
    assert!(lock(&world.trees.saved).contains_key(&id("Tq.2")));
    assert_eq!(lock(&world.trees.resets).as_slice(), [id_tree()]);
}
