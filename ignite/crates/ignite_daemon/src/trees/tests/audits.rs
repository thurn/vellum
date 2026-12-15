//! A funded scheduled audit may lease the last free landing tree, and a landing or a tip round
//! that then finds none free stops the audit and takes its tree.

use std::time::Duration;

use ignite_core::ids::Handle;
use ignite_store::local::handles as handle_store;

use super::*;
use crate::idle::{AUDIT_HOLDER, LANDING_HOLDER};
use crate::steps::{Activity, Kind as StepKind, Work};

impl Fixture {
    /// Records the handle `id` in the trees' database as `state`, as the server does for a verb.
    pub(crate) fn record_handle(&self, id: &str, state: &str) {
        handle_store::upsert(
            &self.trees.lock().db,
            &rows::Handle {
                id: id.to_owned(),
                verb: "land".to_owned(),
                session: Some("local_a".to_owned()),
                tree: Some("tree-01".to_owned()),
                state: state.to_owned(),
                exit: None,
                reply: None,
                started_at: "2026-11-18T00:00:00.000Z".to_owned(),
                finished_at: None,
                pid: None,
                executable: None,
                protocol: None,
            },
        )
        .unwrap();
    }
}

/// The idle job `I-1`, running, as the daemon lists a verb process.
fn audit_job(f: &Fixture) -> (Handle, Arc<Activity>) {
    let owner = Handle::new("I-1").unwrap();
    f.record_handle(owner.as_str(), "running");
    let activity =
        crate::steps::global().begin(StepKind::Verb("idle-job".to_owned()), Work::default());
    activity.attach_handle(&owner);
    (owner, activity)
}

/// Two landing trees: a tip round keeps one, and the audit leases the other, the last free one.
fn audit_on_the_last_tree(f: &Fixture) -> (TreeLease, Handle, Arc<Activity>) {
    f.trees
        .lease_landing("tip round", &f.tip())
        .unwrap()
        .unwrap();
    let (owner, activity) = audit_job(f);
    let audit = f
        .trees
        .lease_landing_keeping(AUDIT_HOLDER, Some(&owner), &f.tip(), 0)
        .unwrap()
        .expect("the audit takes the last free tree");
    (audit, owner, activity)
}

#[test]
fn a_landing_stops_the_audit_on_the_last_free_tree_and_takes_it() {
    let f = Fixture::with_landing(0, 2, 2);
    let (audit, _, activity) = audit_on_the_last_tree(&f);
    // Idle work, and work that leaves a tree free, wait rather than stop the audit.
    assert!(
        f.trees
            .lease_spare_landing(LANDING_HOLDER, &f.tip())
            .unwrap()
            .is_none()
    );
    assert!(
        f.trees
            .lease_landing_keeping("attribution", None, &f.tip(), 1)
            .unwrap()
            .is_none()
    );
    assert!(!activity.stop_requested());

    let (trees, tree, job) = (f.trees.clone(), audit.tree.clone(), activity.clone());
    let stopping = std::thread::spawn(move || {
        // The audit's commands end, and its job frees the tree and reports before it exits.
        assert!(job.wait_stop_requested(Duration::from_secs(60)));
        trees.release_landing(&tree, None).unwrap();
        job.finish();
    });
    let landing = f
        .trees
        .lease_landing("land", &f.tip())
        .unwrap()
        .expect("the landing takes the audit's tree");
    stopping.join().unwrap();

    assert_eq!(landing.tree, audit.tree);
    let row = f.trees.row(&landing.tree).unwrap();
    assert_eq!(row.ticket.as_deref(), Some("land"));
    assert_eq!(row.owner, None);
}

/// A landing waits only while the audit stops: an audit that refuses the stop costs it no wait,
/// and one that agrees but never frees its tree costs it the stop wait, after which the landing
/// gets no tree, as when no audit held one.
#[test]
fn a_landing_never_waits_longer_than_the_audit_takes_to_stop() {
    let mut f = Fixture::with_landing(0, 2, 2);
    // A refused stop that waited would wait an hour, past the test's timeout.
    Arc::get_mut(&mut f.trees.inner).unwrap().stop_wait = Duration::from_secs(3600);
    let (audit, _, activity) = audit_on_the_last_tree(&f);
    assert!(activity.refuse_stop("writing its result"));
    assert!(f.trees.lease_landing("land", &f.tip()).unwrap().is_none());
    assert!(!activity.stop_requested());
    assert_eq!(f.state(audit.tree.as_str()), "landing");
    activity.finish();

    let mut f = Fixture::with_landing(0, 2, 2);
    Arc::get_mut(&mut f.trees.inner).unwrap().stop_wait = Duration::from_millis(50);
    let (audit, _, activity) = audit_on_the_last_tree(&f);
    assert!(f.trees.lease_landing("land", &f.tip()).unwrap().is_none());
    assert!(activity.stop_requested());
    assert_eq!(f.state(audit.tree.as_str()), "landing");
    activity.finish();
}

/// A stopped sweep can release its lease while a supervised command still has
/// the checkout open. A tip round must leave the old master intact until it exits.
#[test]
fn a_tip_cannot_reset_a_preempted_native_tree_under_a_live_command() {
    let f = Fixture::new(0, 2);
    let owner = Handle::new("N-7").unwrap();
    f.record_handle(owner.as_str(), "running");
    let activity = crate::steps::global().begin(
        StepKind::Verb(crate::main::NativeSweep::NAME.into()),
        Work::default(),
    );
    activity.attach_handle(&owner);
    let pinned = &f.commits[0];
    let lease = f
        .trees
        .lease_landing_for(AUDIT_HOLDER, &owner, pinned)
        .unwrap()
        .unwrap();
    let command = command_lock(&lease.path).unwrap();
    command.lock_shared().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(activity.wait_stop_requested(Duration::from_secs(60)));
            f.trees.release_landing(&lease.tree, None).unwrap();
            activity.finish();
        });
        assert!(
            f.trees
                .lease_landing("tip round", &f.tip())
                .unwrap()
                .is_none()
        );
    });
    assert_eq!(head::commit_at(&lease.path).as_ref(), Some(pinned));
    drop(command);
    let tip = f
        .trees
        .lease_landing("tip round", &f.tip())
        .unwrap()
        .unwrap();
    assert_eq!(tip.tree, lease.tree);
    assert_eq!(head::commit_at(&tip.path), Some(f.tip()));
}

/// A ticket occupies the only ordinary slot. A funded audit must still run on
/// a warm or cold landing tree. A repair that leases a different, cold tree
/// needs the same slot even though it never asked for the audit's checkout.
#[test]
fn a_funded_audit_borrows_the_landing_slot_and_yields_it_to_a_cold_tip_build() {
    for warm in [true, false] {
        let f = Fixture::with_landing(1, 2, 1);
        super::slots::set_slot_budget(&f, 2);
        let ticket = f.lease("T.1", false);
        write(&ticket.path, "out/compiled", "ticket");
        if warm {
            let lease = f.trees.lease_landing("tip", &f.tip()).unwrap().unwrap();
            write(&lease.path, "out/compiled", "warm");
            f.trees
                .release_landing(&lease.tree, Some(&f.tip()))
                .unwrap();
        }
        let (owner, activity) = audit_job(&f);
        let audit = f
            .trees
            .lease_landing_for(AUDIT_HOLDER, &owner, &f.tip())
            .unwrap()
            .expect("the audit can use the landing tree");
        assert_eq!(audit.path.join("out/compiled").exists(), warm);
        let slot = f
            .trees
            .take_build_slot(&audit.tree, &[], true)
            .unwrap()
            .expect("the audit can build under sustained ticket load");
        write(&audit.path, "out/compiled", "audit");
        assert_eq!(f.trees.build_slots().free, 0);
        let tip = f.trees.lease_landing("tip", &f.tip()).unwrap().unwrap();
        assert_ne!(tip.tree, audit.tree);
        assert!(!activity.stop_requested());
        assert!(
            f.trees
                .take_build_slot(&tip.tree, &[], true)
                .unwrap()
                .is_none()
        );
        assert!(activity.stop_requested());
        assert!(audit.path.join("out/compiled").exists());
        drop(slot);
        f.trees.release_landing(&audit.tree, None).unwrap();
        activity.finish();
        let _repair = f
            .trees
            .take_build_slot(&tip.tree, &[], true)
            .unwrap()
            .expect("the repair gets the released slot");
        assert!(ticket.path.join("out/compiled").exists());
        assert!(!audit.path.join("out").exists());
    }
}
