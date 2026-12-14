//! The gate can resume after a restart, with a dirty successor in its own checkout.
use super::*;
use crate::trees::continuation::{Phase, Stack};
use ignite_core::protocol::hub::{StackAction, StackReply, StackRequest};

fn stacked() -> (World, PathBuf, PathBuf, Commit) {
    let mut w = world();
    let path = PathBuf::from("/ignite-test-trees/tree-01");
    w.hold("tree-01", "t.2", "local_a", &[("b.txt", "child")]);
    let spare = w.trees.landing.lock().unwrap()[0].path.clone();
    w.git.start(&spare, &[("a.txt", "parent")]);
    let at = w.git.repo.lock().unwrap().checked_out[&spare].clone();
    w.ctx.session = Some("local_a".parse().unwrap());
    w.ctx.tree = Some("tree-01".parse().unwrap());
    let child: TicketId = "t.2".parse().unwrap();
    let req = StackRequest {
        machine: w.ctx.machine.clone(),
        session: w.ctx.session.clone().unwrap(),
        tree: w.ctx.tree.clone().unwrap(),
        parent: "t.1".parse().unwrap(),
        commit: at.clone(),
        action: StackAction::Begin,
        pressure: None,
    };
    *w.hub.pending_stack.lock().unwrap() = Some(StackReply {
        child: Some(child.clone()),
        paused: false,
        published: None,
        discarded_cpu_s: 0.,
        wait_saved_s: 0.,
        gone: false,
    });
    w.trees.continuation.lock().unwrap().stack = Some(Stack {
        request: req,
        leased_at: "first".to_owned(),
        parent_branch: "topic".to_owned(),
        child,
        child_branch: "ticket/t.2".to_owned(),
        base: at.clone(),
        phase: Phase::Running,
    });
    let trees = w.trees.clone();
    let edit = path.clone();
    w.queue_hook(move || {
        trees
            .uncommitted
            .lock()
            .unwrap()
            .insert(edit, vec!["draft".to_owned()]);
    });
    (w, path, spare, at)
}

fn resume(w: &World) -> Reply {
    LandVerb {
        landing: w.landing.clone(),
    }
    .run(
        &w.ctx,
        &w.request("land", "tree-01", "local_a", &["--async"]),
    )
}

#[test]
fn a_resumed_async_gate_uses_the_frozen_parent_and_never_frees_a_busy_child() {
    let (w, path, spare, at) = stacked();
    assert!(!w.ctx.config.pool.adaptive_dispatch);
    let reply = resume(&w);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(w.git.pushes(), vec![(spare, at)]);
    assert_eq!(w.landings()[0].ticket.as_str(), "t.1");
    assert!(w.trees.released.lock().unwrap().is_empty());
    assert_eq!(w.trees.freed.lock().unwrap().len(), 1);
    assert_eq!(w.trees.uncommitted.lock().unwrap()[&path], ["draft"]);
    assert_eq!(resume(&w).exit, Exit::Success);
    assert_eq!(w.git.pushes().len(), 1);
    *w.hub.pending_stack.lock().unwrap() = None;
    let reply = SyncVerb {
        landing: w.landing.clone(),
    }
    .run(&w.ctx, &w.request("sync", "tree-01", "local_a", &[]));
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("reverted"));
    assert_eq!(w.trees.uncommitted.lock().unwrap()[&path], ["draft"]);
}

#[test]
fn a_failed_async_gate_pauses_the_child_before_any_checkout_change() {
    let (w, path, _, _) = stacked();
    w.gate.failing.lock().unwrap().insert("unit:a".to_owned());
    let reply = resume(&w);
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(w.hub.pending_stack.lock().unwrap().as_ref().unwrap().paused);
    assert_eq!(
        w.trees
            .continuation
            .lock()
            .unwrap()
            .stack
            .as_ref()
            .unwrap()
            .phase,
        Phase::Paused
    );
    assert!(w.git.pushes().is_empty());
    assert_eq!(w.trees.uncommitted.lock().unwrap()[&path], ["draft"]);
    assert_eq!(resume(&w).exit, Exit::Conflict);
}

// The hub has deleted the stack's row; `status` is what it says of the parent and successor.
fn gone(w: &World, status: &[(&str, &str, Option<&str>)]) {
    *w.hub.pending_stack.lock().unwrap() = Some(StackReply {
        child: None,
        paused: false,
        published: None,
        discarded_cpu_s: 0.,
        wait_saved_s: 0.,
        gone: true,
    });
    for (id, state, assignee) in status {
        let mut detail = super::ticket_titled(id, "A stacked ticket");
        detail.ticket.status = serde_json::from_value(serde_json::json!(state)).unwrap();
        detail.ticket.assignee = assignee.map(str::to_owned);
        w.hub.hub.insert_ticket(detail);
    }
}

fn sync(w: &World) -> Reply {
    SyncVerb {
        landing: w.landing.clone(),
    }
    .run(&w.ctx, &w.request("sync", "tree-01", "local_a", &[]))
}

// Both branches were saved, the edits with the checked-out one, and the tree is free.
fn assert_saved_and_free(w: &World, reply: &Reply, path: &PathBuf) {
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let tree: TreeId = "tree-01".parse().unwrap();
    assert_eq!(w.trees.released.lock().unwrap().as_slice(), [tree]);
    let saved = w.trees.saved.lock().unwrap();
    assert_eq!(saved[&"t.1".parse::<TicketId>().unwrap()].0, "topic");
    let child = &saved[&"t.2".parse::<TicketId>().unwrap()];
    assert_eq!(child, &("ticket/t.2".to_owned(), vec!["draft".to_owned()]));
    assert!(
        reply.text.contains("ignite/t.1 and ignite/t.2"),
        "{}",
        reply.text
    );
    assert_eq!(w.trees.uncommitted.lock().unwrap()[path], ["draft"]);
}

#[test]
fn a_stack_whose_parent_was_released_at_the_hub_saves_both_branches_and_frees_the_tree() {
    let (w, path, _, _) = stacked();
    w.trees
        .uncommitted
        .lock()
        .unwrap()
        .insert(path.clone(), vec!["draft".to_owned()]);
    // Releasing the parent at the hub cleared the stack and unassigned the successor.
    gone(&w, &[("t.1", "open", None), ("t.2", "open", None)]);
    let reply = sync(&w);
    assert_saved_and_free(&w, &reply, &path);
    assert!(w.git.pushes().is_empty());
}

#[test]
fn a_parent_that_landed_after_its_successor_closed_elsewhere_frees_the_stack_on_the_next_land() {
    let (w, path, _, _) = stacked();
    w.trees
        .uncommitted
        .lock()
        .unwrap()
        .insert(path.clone(), vec!["draft".to_owned()]);
    gone(
        &w,
        &[("t.1", "closed", Some("local_a")), ("t.2", "closed", None)],
    );
    let reply = resume(&w);
    assert_saved_and_free(&w, &reply, &path);
    assert!(w.git.pushes().is_empty());
}

#[test]
fn a_gone_stack_whose_successor_is_still_held_becomes_an_ordinary_lease() {
    let (w, path, _, _) = stacked();
    gone(
        &w,
        &[
            ("t.1", "open", None),
            ("t.2", "in_progress", Some("local_a")),
        ],
    );
    let reply = sync(&w);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("t.2 is now an ordinary lease on ticket/t.2")
    );
    assert!(w.trees.continuation.lock().unwrap().stack.is_none());
    let tree: TreeId = "tree-01".parse().unwrap();
    let held = w.trees.tickets.lock().unwrap()[&tree].clone();
    assert_eq!(held.ticket.as_str(), "t.2");
    assert_eq!(held.branch.as_deref(), Some("ticket/t.2"));
    assert!(w.trees.released.lock().unwrap().is_empty());
    assert!(w.trees.saved.lock().unwrap().is_empty());
    assert!(!w.trees.uncommitted.lock().unwrap().contains_key(&path));
}
