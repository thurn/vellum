//! `ignite close` on a tree with local changes, a promoted audit checkout, or a reverted landing.

use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};

use super::fakes::{World, id, ticket};
use super::{CloseVerb, StartVerb, lock};
use crate::server::Verb;
use crate::trees::tests::{Fixture, git};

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

const AUDIT: &str = "Tq.49";
const BASELINE: &str = "e45ac649";
const PROMOTED: &str = "713a4dcc";
const AUDIT_COMMIT: &str = "713a4dc refactor: share check setup";

fn holding_a_nightly_audit(worker_commits: &[&str]) -> World {
    let world = World::new();
    let mut audit = ticket(AUDIT, "Run the nightly audit", "");
    audit.metadata.insert(
        "nightly_audit".to_owned(),
        serde_json::json!({"commit": BASELINE, "family": "test", "night": "2026-12-27"}),
    );
    world.desk.add(audit);
    let promoted: Commit = PROMOTED.parse().unwrap();
    world
        .git
        .set_tip(&world.ctx.config.repository.master, promoted.clone());
    let req = world.request("start", &[AUDIT], "/repo", WORKER);
    let started = StartVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(started.exit, Exit::Success, "{}", started.text);

    let tree = "tree-01".parse().unwrap();
    let worker_commits: Vec<_> = worker_commits.iter().map(ToString::to_string).collect();
    lock(&world.trees.unlanded).insert(
        tree,
        [vec![AUDIT_COMMIT.to_owned()], worker_commits.clone()].concat(),
    );
    lock(&world.trees.unlanded_beyond_promotion)
        .insert(("tree-01".parse().unwrap(), promoted), worker_commits);
    world
}

#[test]
fn a_clean_nightly_audit_at_a_promoted_commit_closes_on_its_first_claim() {
    let world = holding_a_nightly_audit(&[]);

    let reply = close(&world, &["-m", "Finished all batches."]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(lock(&world.desk.claims).len(), 1);
    assert_eq!(lock(&world.desk.closes)[0].0, id(AUDIT));
    assert_eq!(lock(&world.trees.resets).len(), 1);
}

#[test]
fn a_nightly_audit_close_refuses_to_discard_a_worker_commit() {
    let worker_commit = "8407db6 fix: preserve the fixture";
    let world = holding_a_nightly_audit(&[worker_commit]);
    lock(&world.trees.saved).insert(id(AUDIT), vec![]);

    let reply = close(&world, &["-m", "Finished all batches."]);

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains(worker_commit), "{}", reply.text);
    assert!(!reply.text.contains(AUDIT_COMMIT), "{}", reply.text);
    assert!(lock(&world.desk.closes).is_empty());
    assert!(lock(&world.trees.resets).is_empty());
    assert!(lock(&world.trees.saved).contains_key(&id(AUDIT)));
}

#[test]
fn a_nightly_audit_close_requires_a_verifiable_baseline_to_exclude_promoted_history() {
    let world = holding_a_nightly_audit(&[]);
    world
        .git
        .set_not_ancestor(&BASELINE.parse().unwrap(), &PROMOTED.parse().unwrap());

    let reply = close(&world, &["-m", "Finished all batches."]);

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(
        reply.text.contains("could not be verified"),
        "{}",
        reply.text
    );
    assert!(lock(&world.desk.closes).is_empty());
    assert!(lock(&world.trees.resets).is_empty());
}

#[test]
fn a_nightly_audit_close_refuses_to_discard_uncommitted_edits() {
    let world = holding_a_nightly_audit(&[]);
    world.trees.touch("tree-01", "notes.txt");

    let reply = close(&world, &["-m", "Finished all batches."]);

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("notes.txt"), "{}", reply.text);
    assert!(lock(&world.desk.closes).is_empty());
    assert_eq!(
        lock(&world.trees.files).values().next().unwrap(),
        &["notes.txt"]
    );
}

#[test]
fn a_detached_audit_checks_the_ticket_branch_for_work() {
    let fixture = Fixture::new(1, 3);
    let lease = fixture.lease(AUDIT, false);
    let promoted = fixture.tip();
    let integration =
        ignite_git::refs::first_parents(&lease.path, &promoted, 3).unwrap()[2].clone();
    git(
        &lease.path,
        &["commit", "--quiet", "--allow-empty", "-m", "Worker commit"],
    );
    ignite_git::worktree::checkout_detached(&lease.path, &promoted).unwrap();

    let commits = ignite_git::refs::unlanded(
        &lease.path,
        &lease.branch,
        integration.as_str(),
        Some(&promoted),
    )
    .unwrap();

    assert_eq!(commits.len(), 1, "{commits:?}");
    assert!(commits[0].ends_with(" Worker commit"), "{commits:?}");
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
