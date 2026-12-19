//! `[land] keep_base_on_sync`: `ignite sync` keeps the branch's base unless a file the branch
//! changes also changed on the tip, and `ignite land` still rebases onto the tip.

use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::client::{Exit, Reply};

use super::{SyncVerb, World, world};
use crate::server::Verb;

const TICKET: &str = "/ignite-test-trees/tree-01";

fn sync(world: &World, args: &[&str]) -> Reply {
    let req = world.request("sync", "tree-01", "local_a", args);
    let mut ctx = world.ctx.clone();
    ctx.session.clone_from(&req.session);
    ctx.tree = Some(TreeId::new("tree-01").unwrap());
    let verb = SyncVerb {
        landing: world.landing.clone(),
    };
    verb.run(&ctx, &req)
}

fn base(world: &World) -> Commit {
    world.git.repo.lock().unwrap().base[std::path::Path::new(TICKET)].clone()
}

/// A world with the key on and a ticket in `tree-01` that edits `a.txt`, whose base is the
/// commit returned.
fn keeping_world() -> (World, Commit) {
    let mut world = world();
    world.ctx.config.land.keep_base_on_sync = true;
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let started = base(&world);
    (world, started)
}

#[test]
fn a_sync_with_no_conflicting_file_keeps_the_base() {
    let (world, started) = keeping_world();
    world.git.land_other(&[("c.txt", "one")]);

    let reply = sync(&world, &[]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.starts_with("kept"), "{}", reply.text);
    assert_eq!(base(&world), started);
}

#[test]
fn a_sync_where_the_tip_changed_a_branch_file_moves_the_base() {
    let (world, started) = keeping_world();
    world.git.land_other(&[("a.txt", "theirs")]);

    let reply = sync(&world, &[]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("onto staging"), "{}", reply.text);
    assert_ne!(base(&world), started);
    assert_eq!(base(&world), world.git.tip_now());
}

#[test]
fn sync_rebase_moves_a_base_it_would_keep() {
    let (world, _) = keeping_world();
    world.git.land_other(&[("c.txt", "one")]);

    let reply = sync(&world, &["--rebase"]);

    assert!(reply.text.contains("onto staging"), "{}", reply.text);
    assert_eq!(base(&world), world.git.tip_now());
}

#[test]
fn with_the_key_off_a_sync_rebases_as_before() {
    let (mut world, _) = keeping_world();
    world.ctx.config.land.keep_base_on_sync = false;
    world.git.land_other(&[("c.txt", "one")]);

    let reply = sync(&world, &[]);

    assert!(reply.text.contains("onto staging"), "{}", reply.text);
    assert_eq!(base(&world), world.git.tip_now());
}

#[test]
fn a_land_after_a_kept_base_pushes_onto_the_tip() {
    let (world, started) = keeping_world();
    world.git.land_other(&[("c.txt", "one")]);
    let tip = world.git.tip_now();
    assert!(sync(&world, &[]).text.starts_with("kept"));
    assert_eq!(base(&world), started);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let pushes = world.git.pushes();
    let (_, landed) = pushes.last().expect("a push");
    assert_eq!(world.git.parent_of(landed), Some(tip));
}

#[test]
fn sync_refuses_an_unknown_argument() {
    let (world, _) = keeping_world();
    assert_eq!(sync(&world, &["--other"]).exit, Exit::Usage);
}
