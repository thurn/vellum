//! `ignite close` on a tree that holds commits the integration branch lacks, or on a ticket
//! whose landing a tip round reverted.

use ignite_core::protocol::client::{Exit, Reply};

use super::fakes::{World, id, ticket};
use super::{CloseVerb, StartVerb, lock};
use crate::server::Verb;

const WORKER: &str = "local_worker";

/// A world whose worker holds `Tq.48` in `tree-01`, which holds a fix that never landed, as a
/// tree resumed from an earlier worker's saved branch does.
fn holding_an_unlanded_fix() -> World {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Regression: pytest:a", ""));
    lock(&world.trees.saved).insert(id("Tq.48"), Vec::new());
    let req = world.request("start", &["Tq.48"], "/repo", WORKER);
    StartVerb(world.claims.clone()).run(&world.ctx, &req);
    lock(&world.trees.unlanded).insert(
        "tree-01".parse().unwrap(),
        vec!["8407db6 fix: sample store holds the token".to_owned()],
    );
    world
}

fn close(world: &World, args: &[&str]) -> Reply {
    let req = world.request("close", args, "/trees/tree-01", WORKER);
    CloseVerb(world.claims.clone()).run(&world.ctx, &req)
}

/// A worker once closed a regression ticket as "already fixed by" a commit that only its own
/// tree held, and the close deleted that fix with the saved branch.
#[test]
fn a_close_refuses_while_the_tree_holds_unlanded_commits() {
    let world = holding_an_unlanded_fix();

    let reply = close(&world, &["-m", "Already fixed by 8407db6."]);

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(
        reply.text.contains("8407db6 fix: sample store"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("ignite land"), "{}", reply.text);
    assert!(lock(&world.desk.closes).is_empty());
    assert!(lock(&world.trees.saved).contains_key(&id("Tq.48")));
}

#[test]
fn a_close_with_discard_deletes_the_unlanded_commits() {
    let world = holding_an_unlanded_fix();

    let reply = close(&world, &["-m", "Not needed.", "--discard"]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        lock(&world.desk.closes)[0],
        (id("Tq.48"), "Not needed.".to_owned())
    );
    assert!(lock(&world.trees.saved).is_empty());
}

/// A world whose worker holds `Tq.50`, which a tip round reverted.
fn holding_a_reverted_ticket() -> World {
    let world = World::new();
    let mut reverted = ticket("Tq.50", "Swap to a ready update", "");
    reverted.metadata.insert(
        "reverted".to_owned(),
        serde_json::json!({
            "revert": "391a7ec16d", "landed": ["ac14891256"], "checks": ["native:arm64-build"],
        }),
    );
    world.desk.add(reverted);
    let req = world.request("start", &["Tq.50"], "/repo", WORKER);
    StartVerb(world.claims.clone()).run(&world.ctx, &req);
    world
}

/// Closing a reverted ticket leaves its work reverted on the tip, so it needs an explicit reason.
#[test]
fn a_close_of_a_reverted_ticket_needs_abandon_reverted() {
    let world = holding_a_reverted_ticket();

    let reply = close(&world, &["-m", "The build passes now."]);

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(
        reply.text.contains("no longer on the tip"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("git revert --no-edit 391a7ec16d"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("--abandon-reverted"), "{}", reply.text);
    assert!(lock(&world.desk.closes).is_empty());

    let reply = close(
        &world,
        &[
            "-m",
            "Not needed.",
            "--abandon-reverted",
            "the owner dropped the feature",
        ],
    );

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        lock(&world.desk.closes)[0],
        (
            id("Tq.50"),
            "Not needed. (left reverted by 391a7ec16d: the owner dropped the feature)".to_owned()
        )
    );
}

/// `--replaced-by` reaches the hub, which decides whether the ticket owes a deferred landing's
/// repair. A value that is not a commit is a usage error.
#[test]
fn a_close_passes_the_commit_that_replaced_a_deferred_landing() {
    let world = World::new();
    world
        .desk
        .add(ticket("Tq.51", "Repair the deferred landing", ""));
    let req = world.request("start", &["Tq.51"], "/repo", WORKER);
    StartVerb(world.claims.clone()).run(&world.ctx, &req);

    let reply = close(
        &world,
        &["-m", "Repaired.", "--replaced-by", "not-a-commit"],
    );
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(lock(&world.desk.closes).is_empty());

    let reply = close(&world, &["-m", "Repaired.", "--replaced-by", "4ad73f01e2"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        lock(&world.desk.replaced_by).as_slice(),
        [Some("4ad73f01e2".parse().unwrap())]
    );
}
