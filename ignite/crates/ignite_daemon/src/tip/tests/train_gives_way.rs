//! The machine that verifies a train does nothing else once the train needs it.
//!
//! On December 23 the second generation of train 34 waited 30 minutes for its first round. The
//! only machine that verifies trains was undoing the culprit on `staging` too, and listed every
//! check there first, while idle work ran beside it.
use super::deferred::{promoting, round, ship};
use super::propagation::queued;
use super::undo::UNDO;
use super::*;
use crate::idle::IdleJobVerb;
use crate::land::attribution;
use crate::main::NativeSweep;
use crate::steps::{Activity, Kind, Steps, Work};
use ignite_core::protocol::client::{Reply, Request};
use ignite_core::tipround::native::{Coverage, Schedule};
use ignite_core::tipround::shared::train::BranchDisposition as Branch;
use ignite_core::traits::Clock as _;
use std::sync::mpsc;
use std::time::Duration;

const STAGED: &str = "ffff005";
const LATER: &str = "cccc002";

/// Only ends a test in which nothing stops the work.
const HANG: Duration = Duration::from_secs(60);

fn activity(fleet: &Fleet) -> Arc<Activity> {
    Steps::new(fleet.world.clock.clone()).begin(Kind::Verb(ROUND_VERB.into()), Work::default())
}

fn wait_for_the_stop() {
    let round = crate::steps::current().expect("the work runs in the round");
    assert!(round.wait_stop_requested(HANG), "nothing ended the work");
}

/// A train whose broken build was undone on the train and is still to be undone on `staging`.
/// The train's new head has one check, which passes.
fn undone() -> Fleet {
    let fleet = Fleet::new();
    fleet.broken(&commit(CUT));
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let mut fixed = check("a", 'f');
    fixed.kind = TipCheckKind::Build;
    fleet.world.work.set_checks(&commit(UNDO), vec![fixed]);
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    fleet
}

#[test]
fn a_reverted_train_gets_its_verdicts_before_the_culprit_is_undone_on_staging() {
    for retained in [false, true] {
        let fleet = undone();
        fleet.clean(STAGED);
        *fleet.world.work.gate_fails.lock().unwrap() = retained;
        assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
        assert!(fleet.world.work.gated.lock().unwrap().is_empty());

        // The train passed on every platform, and ships once `staging` has its own decision.
        fleet.peer().verify(&fleet.windows, &commit(UNDO)).unwrap();
        assert_eq!(fleet.active().phase, Phase::Verifying);
        assert_eq!(fleet.recover(), TipOutcome::Recovered);
        let expected = if retained {
            Branch::Retained
        } else {
            Branch::Removed(commit(STAGED))
        };
        assert_eq!(fleet.decisions()[0].staging, expected);
        assert_eq!(fleet.active().phase, Phase::Promoting);
    }
}

#[test]
fn the_search_for_a_new_culprit_comes_before_the_undo_of_the_last_one_on_staging() {
    let fleet = undone();
    let broken = fleet.world.work.listed(&commit(UNDO)).remove(0);
    let work = &fleet.world.work;
    work.set_outcome(&commit(UNDO), &broken.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    assert_eq!(fleet.active().phase, Phase::Repairing);
    let next = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(next.recovery, Some(Operation::Attribute(Os::Linux)));
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
}

/// On December 24 release train 35 waited for a repair's `staging` copy before it searched
/// for the failing landing, so nothing was undone until the train was cut again.
#[test]
fn past_the_repair_window_the_search_comes_before_a_repairs_copy_to_staging() {
    let fleet = queued();
    let head = fleet.active().pin.head;
    let failing = check("a", 'f');
    let work = &fleet.world.work;
    work.set_checks(&head, vec![failing.clone()]);
    work.set_outcome(&head, &failing.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Repairing);
    let offered = || {
        let next = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
        next.recovery
    };

    fleet.world.clock.set(record.defer_at.unwrap());
    assert_eq!(offered(), Some(Operation::Attribute(Os::Linux)));

    let claim = Action::Claim {
        pin: record.pin,
        operation: Operation::Attribute(Os::Linux),
    };
    train::send(&fleet.linux, claim).unwrap();
    let copy = Operation::Propagate(fleet.decisions()[0].source.clone());
    assert_eq!(offered(), Some(copy));
}

/// The undo ends whether it lists `staging` or gates the revert. It stays pending: a cancelled
/// gate must not count as a failed one, which would leave the culprit on `staging` for good.
#[test]
fn an_undo_on_staging_ends_when_the_train_needs_the_machine() {
    for listing in [true, false] {
        let fleet = undone();
        fleet.clean(STAGED);
        if listing {
            *fleet.world.work.before_listing.lock().unwrap() =
                Some(Arc::new(|_| wait_for_the_stop()));
        } else {
            fleet.hold_the_gate_after(|| {});
        }
        let activity = activity(&fleet);
        let outcome = {
            let _entered = activity.enter();
            fleet.undo_on_staging()
        };
        assert_eq!(outcome, TipOutcome::Superseded { by: commit(UNDO) });
        assert!(!activity.stop_requested(), "the round answers for itself");
        assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
        assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
        *fleet.world.work.before_listing.lock().unwrap() = None;
        assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    }
}

/// A sweep of `master` ends while it still builds or lists, and the train's round is next.
#[test]
fn a_sweep_that_builds_or_lists_gives_way_to_a_train_within_two_minutes() {
    for listing in [true, false] {
        let (fleet, _, _) = promoting();
        let mut verifier = fleet
            .local()
            .renewing_claims_every(Duration::from_millis(1));
        ship(&fleet, &mut verifier);
        fleet.land(LATER, false);
        fleet.history(CUT, LATER, &[LATER]);
        let needed = Arc::new(Mutex::new(None));
        let (clock, at) = (fleet.world.clock.clone(), needed.clone());
        // The hub cuts the train at the boundary, and nothing but a stop ends the work.
        let busy = move || {
            clock.advance(6. * 3600.);
            *at.lock().unwrap() = Some(clock.now());
            wait_for_the_stop();
        };
        let work = &fleet.world.work;
        if listing {
            *work.before_listing.lock().unwrap() = Some(Arc::new(move |_| busy()));
        } else {
            let hook = Arc::new(busy);
            work.before_batches
                .lock()
                .unwrap()
                .insert("zeta".into(), hook);
        }
        let activity = activity(&fleet);
        let outcome = {
            let _entered = activity.enter();
            round(&fleet, &mut verifier)
        };
        assert!(matches!(outcome, TipOutcome::Superseded { .. }));
        assert!(!activity.stop_requested());
        *work.before_listing.lock().unwrap() = None;
        work.before_batches.lock().unwrap().clear();
        let next = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
        assert_eq!(next.verified_pin(), Some(&fleet.active().pin));
        let waited = fleet
            .world
            .clock
            .now()
            .seconds_since(needed.lock().unwrap().unwrap());
        assert!(waited <= 120., "the train waited {waited} s");
    }
}

/// Idle work that would run one command after another until something stops it.
struct Busy {
    name: &'static str,
    started: Mutex<mpsc::Sender<()>>,
    stopped: Mutex<mpsc::Sender<&'static str>>,
}

impl Verb for Busy {
    fn name(&self) -> &str {
        self.name
    }

    fn run(&self, _: &Context, _: &Request) -> Reply {
        self.started.lock().unwrap().send(()).unwrap();
        wait_for_the_stop();
        self.stopped.lock().unwrap().send(self.name).unwrap();
        Reply::text(Exit::Success, "stopped before the next command")
    }
}

/// A platform sweep's assignment, as the hub gives it.
fn sweep_assignment() -> Coverage {
    let schedule = Schedule {
        family: "matrix".into(),
        platform: Os::Linux,
        host: Some("local".into()),
        hours: 24,
        cloud: false,
        reserved: false,
        cpu_minutes: None,
    };
    Coverage::new(schedule, NOW)
}

/// Work that was already running stops when the round begins. An overdue platform sweep is not
/// idle work: it goes on, on the one core that the round leaves it.
#[test]
fn idle_work_starts_no_command_while_a_train_verifies_on_the_machine() {
    for overdue in [false, true] {
        let fleet = Fleet::new();
        let head = fleet.local().next_target(&fleet.linux).unwrap().unwrap();
        let work = &fleet.world.work;
        work.set_checks(&head, vec![check("unit", 'a')]);
        let ctx = fleet.linux.clone();
        let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
        let registry = crate::server::Registry::default();
        let server = Arc::new(crate::server::Server::new(ctx.clone(), registry, Some(db)).unwrap());
        let (started, starts) = mpsc::channel();
        let (stopped, stops) = mpsc::channel();
        let sweep = NativeSweep::request(&ctx, &sweep_assignment(), overdue);
        let job = Request {
            verb: IdleJobVerb::NAME.into(),
            args: vec!["explore".into(), "seeds".into()],
            ..sweep.clone()
        };
        let search = Request {
            verb: attribution::NAME.into(),
            ..job.clone()
        };
        let mut handles = Vec::new();
        for (name, request) in [
            (NativeSweep::NAME, sweep),
            (IdleJobVerb::NAME, job),
            (attribution::NAME, search),
        ] {
            let verb = Busy {
                name,
                started: Mutex::new(started.clone()),
                stopped: Mutex::new(stopped.clone()),
            };
            handles.push(server.start_internal(Arc::new(verb), request));
            starts.recv_timeout(HANG).unwrap();
        }
        // The round's checks do not finish before the idle work has stopped.
        let expected = if overdue { 2 } else { 3 };
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (during, stops) = (seen.clone(), Mutex::new(stops));
        work.before_batches.lock().unwrap().insert(
            "unit".into(),
            Arc::new(move || {
                let stops = stops.lock().unwrap();
                let names = (0..expected).map(|_| stops.recv_timeout(HANG).unwrap());
                during.lock().unwrap().extend(names);
            }),
        );
        let verb = TipRoundVerb::new(work.clone(), "test", "local", None);
        let mut tips =
            TipLoop::new(server.clone(), Arc::new(verb)).poll_every(Duration::from_millis(10));
        tips.turn(&ctx, 0).unwrap().unwrap();

        let mut seen = seen.lock().unwrap().clone();
        seen.sort_unstable();
        let all = [IdleJobVerb::NAME, attribution::NAME, NativeSweep::NAME];
        assert_eq!(seen, all[..expected]);
        let sweep = server.steps().by_handle(&handles[0]);
        assert_eq!(sweep.is_some_and(|a| !a.stop_requested()), overdue);
        server.stop_internal(&handles[0]);
    }
}

#[test]
fn staging_undo_lists_only_builds_and_the_failing_evidence_family() {
    let fleet = Fleet::new();
    fleet.receipts();
    let mut build = check("build", 'b');
    build.family = "build".into();
    build.check = CheckName::new("build:bin").unwrap();
    build.key.check = build.check.clone();
    build.kind = TipCheckKind::Build;

    let mut failing = check("card_a", 'a');
    failing.family = "scenarios".into();
    failing.check = CheckName::new("scenarios:set/card_a").unwrap();
    failing.key.check = failing.check.clone();

    let mut unrelated = check("slow", 'c');
    unrelated.family = "unrelated".into();
    unrelated.check = CheckName::new("unrelated:slow").unwrap();
    unrelated.key.check = unrelated.check.clone();

    let work = &fleet.world.work;
    work.set_checks(
        &commit(CUT),
        vec![build.clone(), failing.clone(), unrelated.clone()],
    );
    work.set_outcome(&commit(CUT), &failing.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &commit(CUT)).unwrap();

    // Attribution lists only build families and the failing check's family, narrowed to it.
    work.listed_families.lock().unwrap().clear();
    work.listed_partly.lock().unwrap().clear();
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    assert_eq!(
        *work.listed_families.lock().unwrap(),
        vec![BTreeSet::from(["build".to_owned(), "scenarios".to_owned()])]
    );
    assert_eq!(
        *work.listed_partly.lock().unwrap(),
        vec![BTreeSet::from(["scenarios".to_owned()])]
    );

    fleet.world.clock.advance(7200.);
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);

    // Undoing on staging likewise lists only build families and the failing evidence's family.
    work.listed_families.lock().unwrap().clear();
    work.listed_partly.lock().unwrap().clear();
    fleet.clean(STAGED);
    assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
    assert_eq!(
        fleet.decisions()[0].staging,
        Branch::Removed(commit(STAGED))
    );

    let listed = work.listed_families.lock().unwrap().clone();
    assert_eq!(
        listed,
        vec![BTreeSet::from(["build".to_owned(), "scenarios".to_owned()])]
    );
    let partly = work.listed_partly.lock().unwrap().clone();
    assert_eq!(partly, vec![BTreeSet::from(["scenarios".to_owned()])]);
}
