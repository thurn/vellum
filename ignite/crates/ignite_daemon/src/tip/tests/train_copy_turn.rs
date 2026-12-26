//! The staging copy of a train's repair takes its turn ahead of the queued landings.
use super::propagation::{queued, replay};
use super::*;
use ignite_core::protocol::tickets::{LeaseOp, LeaseReply, Status};
use ignite_core::tipround::shared::train::BranchDisposition as Branch;
use ignite_core::traits::Clock as _;
use ignite_store::hub::{leases, tickets};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const FIX: &str = "eeee004";
const COPY: &str = "ffff005";
const LATER: &str = "cccc006";
const FRESH: &str = "aaaa007";

type Db = Mutex<rusqlite::Connection>;

/// A landing on another machine asks for the `staging` lease, and joins the queue if it is taken.
fn landing_asks(db: &Db, holder: &str, ttl_s: u64, now: Timestamp) -> bool {
    let op = LeaseOp::Acquire {
        holder: holder.into(),
        ttl_s,
        payload: None,
        no_queue: false,
        lost: Some(5),
    };
    let reply = leases::apply(&mut db.lock().unwrap(), "staging", &op, "m-9", now).unwrap();
    matches!(reply, LeaseReply::Held(_))
}

/// Lets 15 minutes pass for a round that renews its train lease on time, as its timer does. The
/// lease must have at least 8 minutes left.
fn fifteen_minutes(db: &Db, clock: &ignite_core::fakes::FakeClock) {
    let expiry = || -> String {
        let db = db.lock().unwrap();
        let newest = "SELECT expires_at FROM train_leases ORDER BY serial DESC LIMIT 1";
        db.query_row(newest, [], |row| row.get(0)).unwrap()
    };
    let before = expiry();
    clock.advance(8. * 60.);
    while expiry() == before {
        std::thread::yield_now();
    }
    clock.advance(7. * 60.);
}

/// The train no longer has a verdict from any platform, as after a new repair.
fn needs_verdicts(db: &Db) {
    let db = db.lock().unwrap();
    db.execute("DELETE FROM train_evidence", []).unwrap();
}

/// A fleet whose Linux machine has verified the repaired head, so only the copy is left to do.
fn ready() -> Fleet {
    let fleet = queued();
    let mut fixed = check("a", 'f');
    fixed.kind = TipCheckKind::Build;
    fleet.world.work.set_checks(&commit(FIX), vec![fixed]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    replay(&fleet, CUT, COPY);
    // The landing that will move `staging`.
    let work = &fleet.world.work;
    work.add_landing("TK.2", &[LATER], &["src/b"]);
    replay(&fleet, LATER, FRESH);
    fleet
}

fn memory(name: &str) -> PathBuf {
    ignite_core::test_files::temp_dir().join(name)
}

impl Fleet {
    /// Calls `event` with how many calls about a lease Linux made before, at each of them.
    fn at_each_lease_call(&mut self, event: impl Fn(usize) + Send + Sync + 'static) {
        let calls = AtomicUsize::new(0);
        self.linux.hub = Arc::new(
            SpyHub::new(self.world.hub.clone())
                .with_candidates(self.db.clone())
                .with_clock(self.world.clock.clone())
                .with_verifier(self.linux.machine.clone())
                .spying(move |method| {
                    if method == "lease" {
                        event(calls.fetch_add(1, Ordering::SeqCst));
                    }
                }),
        );
    }

    /// Nobody holds the `staging` lease or waits for it with a higher rank than a landing.
    fn assert_lease_is_free(&self) {
        let now = self.world.clock.now();
        assert!(landing_asks(&self.db, "afterwards", 30, now));
    }
}

/// On December 23 the copy of train 33's repair passed its gate twice, found the lease with a
/// landing both times, and became a ticket that was still open 92 minutes later.
#[test]
fn a_copy_waits_ahead_of_the_landings_queued_for_the_staging_lease() {
    let mut fleet = ready();
    let now = fleet.world.clock.now();
    assert!(landing_asks(&fleet.db, "landing", 30, now));
    assert!(!landing_asks(&fleet.db, "queued", 30, now));
    let (clock, db) = (fleet.world.clock.clone(), fleet.db.clone());
    fleet.at_each_lease_call(move |call| {
        // The landing's lease ends before the copy asks again, and the queued landing, which
        // has lost five passes, asks first.
        if call == 1 {
            clock.advance(31.);
            assert!(!landing_asks(&db, "queued", 30, clock.now()));
        }
    });
    assert_eq!(
        fleet.copy_in_a_round(&memory("copy-ahead.db")),
        TipOutcome::Recovered
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(COPY)));
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(COPY));
    assert_eq!(*fleet.world.work.gated.lock().unwrap(), [commit(COPY)]);
}

#[test]
fn a_copy_whose_tip_moved_is_gated_again_while_it_holds_the_lease() {
    let fleet = ready();
    let (git, work) = (fleet.world.git.clone(), fleet.world.work.clone());
    let (clock, db) = (fleet.world.clock.clone(), fleet.db.clone());
    *fleet.world.work.during_gate.lock().unwrap() = Some(Box::new(move || {
        *work.during_gate.lock().unwrap() = Some(Box::new(move || {
            assert!(!landing_asks(&db, "landing", 30, clock.now()));
        }));
        git.set_tip("staging", commit(LATER));
    }));
    assert_eq!(
        fleet.copy_in_a_round(&memory("copy-moved.db")),
        TipOutcome::Recovered
    );
    assert!(fleet.world.work.during_gate.lock().unwrap().is_none());
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(FRESH)]
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(FRESH)));
}

/// Three landings moved `staging` during the first gate of train 35's last copy on December 24,
/// and the gate under the lease then took 15 minutes.
#[test]
fn a_copy_far_behind_the_tip_gates_again_before_it_asks_for_the_lease() {
    let mut fleet = ready();
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    fleet.at_each_lease_call(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let (git, work) = (fleet.world.git.clone(), fleet.world.work.clone());
    let (clock, db) = (fleet.world.clock.clone(), fleet.db.clone());
    *fleet.world.work.during_gate.lock().unwrap() = Some(Box::new(move || {
        git.set_tip("staging", commit(LATER));
        fifteen_minutes(&db, &clock);
        *work.during_gate.lock().unwrap() = Some(Box::new(move || {
            assert_eq!(asked.load(Ordering::SeqCst), 0, "no lease was asked for");
            assert!(landing_asks(&db, "landing", 1, clock.now()));
            clock.advance(2.);
        }));
    }));
    assert_eq!(
        fleet.copy_in_a_round(&memory("copy-far-behind.db")),
        TipOutcome::Recovered
    );
    assert!(fleet.world.work.during_gate.lock().unwrap().is_none());
    // The tip stood still through the second gate, so nothing ran under the lease.
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(FRESH)]
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(FRESH)));
}

#[test]
fn a_copy_gives_the_lease_back_after_15_minutes_and_a_second_overrun_files_a_ticket() {
    let mut fleet = ready();
    let memory = memory("copy-overruns.db");
    let (git, clock) = (fleet.world.git.clone(), fleet.world.clock.clone());
    *fleet.world.work.during_gate.lock().unwrap() =
        Some(Box::new(move || git.set_tip("staging", commit(LATER))));
    let (work, db) = (fleet.world.work.clone(), fleet.db.clone());
    // The gate that runs under the lease never ends by itself.
    fleet.at_each_lease_call(move |call| {
        let (clock, db) = (clock.clone(), db.clone());
        if call == 0 {
            *work.during_gate.lock().unwrap() = Some(Box::new(move || {
                fifteen_minutes(&db, &clock);
                let gate = crate::steps::current().unwrap();
                assert!(gate.wait_stop_requested(std::time::Duration::from_secs(60)));
            }));
        }
    });
    assert_eq!(fleet.copy_in_a_round(&memory), TipOutcome::Recovered);
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(FRESH)]
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    fleet.assert_lease_is_free();

    // In the next round the lease never comes free.
    let clock = fleet.world.clock.clone();
    let day = 24 * 60 * 60;
    // The first round's train lease runs out, so this round starts with a new one.
    clock.advance(15. * 60.);
    assert!(landing_asks(&fleet.db, "stuck", day, clock.now()));
    let db = fleet.db.clone();
    fleet.at_each_lease_call(move |call| {
        if call == 1 {
            fifteen_minutes(&db, &clock);
        }
    });
    assert_eq!(fleet.copy_in_a_round(&memory), TipOutcome::Recovered);
    let Branch::Adaptation(owner) = fleet.decisions().remove(0).staging else {
        panic!("expected an adaptation ticket after two overruns");
    };
    let ticket = tickets::load(&fleet.db.lock().unwrap(), owner.as_str())
        .unwrap()
        .unwrap();
    assert_eq!((ticket.priority, ticket.status), (0, Status::Open));
    assert!(ticket.body.contains("2 consecutive rounds"));
    assert_eq!(
        ticket.metadata["train_adaptation"]["conflicts"],
        serde_json::json!([])
    );
    assert_eq!(fleet.world.git.pushes().len(), 1);
}

#[test]
fn a_copy_that_holds_the_lease_gives_way_when_the_train_needs_the_machine() {
    let fleet = ready();
    let (git, work) = (fleet.world.git.clone(), fleet.world.work.clone());
    let db = fleet.db.clone();
    *fleet.world.work.during_gate.lock().unwrap() = Some(Box::new(move || {
        git.set_tip("staging", commit(LATER));
        *work.during_gate.lock().unwrap() = Some(Box::new(move || {
            needs_verdicts(&db);
            let gate = crate::steps::current().unwrap();
            assert!(gate.wait_stop_requested(std::time::Duration::from_secs(60)));
        }));
    }));
    assert_eq!(
        fleet.copy_in_a_round(&memory("copy-holds.db")),
        TipOutcome::Superseded { by: commit(FIX) }
    );
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(FRESH)]
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(LATER));
    fleet.assert_lease_is_free();
}

#[test]
fn a_copy_that_waits_for_the_lease_gives_way_when_the_train_needs_the_machine() {
    let mut fleet = ready();
    let now = fleet.world.clock.now();
    assert!(landing_asks(&fleet.db, "landing", 30, now));
    let db = fleet.db.clone();
    fleet.at_each_lease_call(move |call| {
        if call == 1 {
            needs_verdicts(&db);
        }
    });
    assert_eq!(
        fleet.copy_in_a_round(&memory("copy-waits.db")),
        TipOutcome::Superseded { by: commit(FIX) }
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
    // The copy left the queue, so the next landing need not wait for it.
    fleet.world.clock.advance(31.);
    fleet.assert_lease_is_free();
}

#[test]
fn a_copy_whose_pre_lease_gate_runs_past_20_minutes_counts_as_an_overrun() {
    let mut fleet = ready();
    let memory = memory("copy-ahead-overruns.db");
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    fleet.at_each_lease_call(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let overrun_ahead = |fleet: &Fleet| {
        let (clock, db) = (fleet.world.clock.clone(), fleet.db.clone());
        *fleet.world.work.during_gate.lock().unwrap() = Some(Box::new(move || {
            fifteen_minutes(&db, &clock);
            clock.advance(6. * 60.);
            let gate = crate::steps::current().unwrap();
            assert!(gate.wait_stop_requested(std::time::Duration::from_secs(60)));
        }));
    };

    overrun_ahead(&fleet);
    assert_eq!(fleet.copy_in_a_round(&memory), TipOutcome::Recovered);
    assert_eq!(asked.load(Ordering::SeqCst), 0, "no lease was asked for");
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);

    // After the train lease expires, a second pre-lease overrun hands the copy to a ticket.
    fleet.world.clock.advance(15. * 60.);
    overrun_ahead(&fleet);
    assert_eq!(fleet.copy_in_a_round(&memory), TipOutcome::Recovered);
    assert_eq!(asked.load(Ordering::SeqCst), 0, "no lease was asked for");
    let Branch::Adaptation(owner) = fleet.decisions().remove(0).staging else {
        panic!("expected an adaptation ticket after two pre-lease overruns");
    };
    let ticket = tickets::load(&fleet.db.lock().unwrap(), owner.as_str())
        .unwrap()
        .unwrap();
    assert_eq!((ticket.priority, ticket.status), (0, Status::Open));
    assert!(ticket.body.contains("2 consecutive rounds"));
}
