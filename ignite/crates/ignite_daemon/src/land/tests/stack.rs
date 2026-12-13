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
        child: child.clone(),
        paused: false,
        published: None,
        discarded_cpu_s: 0.,
        wait_saved_s: 0.,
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
