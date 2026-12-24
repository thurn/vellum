//! A train searches its failures one check family at a time, so a culprit it has confirmed is
//! recorded, and is reverted when the repair window ends, while other families are unsearched.

use super::undo::UNDO;
use super::*;
use ignite_core::tipround::shared::train::{BranchDisposition, TrainId};
use ignite_core::traits::Clock;

const LATER: &str = "cccc002";

impl Fleet {
    /// A train of two landings with two failures: `unit:a`, which only the first landing could
    /// have broken, and `wide:wide`, which either could. The train is repairing, with ten
    /// minutes of its repair window left. `act` runs when a probe first runs `wide:wide` at `at`.
    fn two_families(
        &self,
        at: &str,
        act: impl Fn() + Send + Sync + 'static,
    ) -> (TipCheck, TipCheck) {
        let (first, tip) = (commit(CUT), commit(LATER));
        self.land(LATER, false);
        self.receipts();
        let narrow = check("a", 'a');
        let mut wide = check("wide", 'b');
        wide.check = name("wide:wide");
        wide.key.check = wide.check.clone();
        wide.family = "wide".into();
        wide.inputs = vec!["src/a".to_owned(), "src/b".to_owned()].into();
        let work = &self.world.work;
        work.set_checks(&tip, vec![wide.clone(), narrow.clone()]);
        work.set_outcome(&first, &narrow.check, Outcome::Fail);
        work.set_outcome(&tip, &narrow.check, Outcome::Fail);
        work.set_outcome(&tip, &wide.check, Outcome::Fail);
        assert!(matches!(self.recover(), TipOutcome::Failed { .. }));
        self.peer().verify(&self.windows, &tip).unwrap();
        self.world.clock.advance(7200. - 600.);
        work.on_family_run
            .lock()
            .unwrap()
            .insert((commit(at), wide.family.clone()), Arc::new(act));
        (narrow, wide)
    }

    /// The checks whose failure the hub has attributed to the landing `source`.
    fn attributed_to(&self, train: TrainId, source: &Commit) -> Vec<CheckName> {
        journal::repairs::owners(&self.db.lock().unwrap(), train)
            .unwrap()
            .into_iter()
            .flat_map(|(_, repair)| repair.evidence)
            .filter_map(|seen| seen.attribution)
            .filter(|report| report.first_bad == *source)
            .map(|report| report.check)
            .collect()
    }
}

/// On December 23 a repair moved release train 32 while one search covered all its failures.
/// The search had run for 2 hours and 22 minutes and had reported none of what it found.
#[test]
fn a_culprit_found_before_a_repair_moves_the_train_stays_recorded() {
    let fleet = Fleet::new();
    let (db, git, linux, clock) = (
        fleet.db.clone(),
        fleet.world.git.clone(),
        fleet.linux.clone(),
        fleet.world.clock.clone(),
    );
    let (narrow, _) = fleet.two_families(CUT, move || {
        replace_pin(&db, &git, &linux, clock.now());
    });
    let train = fleet.active().pin.train;

    // The hub refuses the next thing the search does for the replaced generation.
    fleet.local().round(&fleet.linux, 0).unwrap_err();

    assert_eq!(fleet.attributed_to(train, &commit(CUT)), [narrow.check]);
    assert!(fleet.decisions().is_empty());
}

#[test]
fn a_confirmed_culprit_is_reverted_when_the_window_ends_during_another_familys_search() {
    let fleet = Fleet::new();
    let clock = fleet.world.clock.clone();
    let (narrow, wide) = fleet.two_families(CUT, move || clock.advance(600.));
    fleet.clean(UNDO);
    let before = fleet.world.work.runs().len();

    assert_eq!(fleet.recover(), TipOutcome::Recovered);

    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.source, commit(CUT));
    assert_eq!(decision.evidence, [narrow.key]);
    assert_eq!(decision.train, BranchDisposition::Removed(commit(UNDO)));
    // The other family's search stopped after the probe that was running.
    let wide_runs = fleet.world.work.runs()[before..]
        .iter()
        .filter(|(_, _, checks, _)| checks.contains(&wide.check))
        .count();
    assert_eq!(wide_runs, 1);
}

/// Release train 32 failed checks of three families that different landings had broken. One
/// revert for each would have cost the train a verification each time.
#[test]
fn culprits_confirmed_before_the_window_ends_are_reverted_by_one_commit() {
    let fleet = Fleet::new();
    let clock = fleet.world.clock.clone();
    // The window ends during the last run that confirms the second culprit.
    let (narrow, wide) = fleet.two_families(LATER, move || clock.advance(600.));
    fleet.clean(UNDO);

    assert_eq!(fleet.recover(), TipOutcome::Recovered);

    let mut decisions = fleet.decisions();
    decisions.sort_by(|a, b| a.source.as_str().cmp(b.source.as_str()));
    let removed = BranchDisposition::Removed(commit(UNDO));
    assert_eq!(
        decisions
            .iter()
            .map(|d| (&d.source, &d.train, d.evidence.as_slice()))
            .collect::<Vec<_>>(),
        [
            (&commit(CUT), &removed, [narrow.key].as_slice()),
            (&commit(LATER), &removed, [wide.key].as_slice()),
        ]
    );
    assert_ne!(decisions[0].owner, decisions[1].owner);
}

impl Fleet {
    /// A repairing train of two landings, either of which could have broken `wide:wide`, with ten
    /// minutes of its repair window left. The first probe of the search calls `act` and then runs
    /// until someone stops the round, as a long build does. Returns the failed check, a tip loop
    /// for the canonical host, and how many probes were stopped.
    fn endless_probe(
        &self,
        act: impl Fn() + Send + Sync + 'static,
    ) -> (TipCheck, TipLoop, Arc<std::sync::atomic::AtomicUsize>) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let tip = commit(LATER);
        self.land(LATER, false);
        self.receipts();
        let mut wide = check("wide", 'b');
        wide.inputs = vec!["src/a".to_owned(), "src/b".to_owned()].into();
        let work = &self.world.work;
        work.set_checks(&tip, vec![wide.clone()]);
        work.set_outcome(&tip, &wide.check, Outcome::Fail);
        assert!(matches!(self.recover(), TipOutcome::Failed { .. }));
        self.peer().verify(&self.windows, &tip).unwrap();
        self.world.clock.advance(7200. - 600.);
        let stopped = Arc::new(AtomicUsize::new(0));
        let count = stopped.clone();
        work.on_run.lock().unwrap().insert(
            commit(CUT),
            Arc::new(move || {
                act();
                let activity = crate::steps::current().unwrap();
                if activity.wait_stop_requested(std::time::Duration::from_secs(30)) {
                    count.fetch_add(1, Ordering::SeqCst);
                }
            }),
        );
        let server = crate::server::Server::new(
            self.linux.clone(),
            crate::server::Registry::default(),
            None,
        )
        .unwrap();
        let verb = TipRoundVerb::new(work.clone(), "test", "local", None);
        let tips = TipLoop::new(Arc::new(server), Arc::new(verb))
            .poll_every(std::time::Duration::from_millis(10));
        (wide, tips, stopped)
    }
}

/// Upkeep's recut once it has switched off every failure at `pin`'s head.
fn recut(db: &Mutex<rusqlite::Connection>, pin: &Pin, linux: &Context) {
    let mut conn = db.lock().unwrap();
    let tx = conn.transaction().unwrap();
    let now = linux.clock.now();
    journal::switch_offs::recut(&tx, pin, &linux.machine, "all switched off", now).unwrap();
    tx.commit().unwrap();
}

/// The repair window of release train 34 ended with no culprit confirmed, and 15 minutes later
/// its verifier was still building commits for the search.
#[test]
fn the_end_of_the_window_cancels_a_running_probe_and_the_next_generation_starts() {
    let fleet = Fleet::new();
    let clock = fleet.world.clock.clone();
    let (wide, mut tips, stopped) = fleet.endless_probe(move || clock.advance(600.));
    let pin = fleet.active().pin;

    let (_, outcome) = tips.turn(&fleet.linux, 0).unwrap().unwrap();

    assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");
    assert_eq!(stopped.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(fleet.attributed_to(pin.train, &commit(CUT)).is_empty());
    assert!(fleet.attributed_to(pin.train, &commit(LATER)).is_empty());
    // The hub does not offer the same search again.
    let next = fleet.local().next_candidate(&fleet.linux).unwrap();
    assert!(next.is_none_or(|selected| selected.recovery.is_none()));

    recut(&fleet.db, &pin, &fleet.linux);
    fleet
        .world
        .work
        .set_outcome(&pin.head, &wide.check, Outcome::Pass);
    let (tip, outcome) = tips.turn(&fleet.linux, 3600).unwrap().unwrap();
    assert_eq!((tip, outcome), (pin.head, TipOutcome::TrainChecked));
}

/// A repair or a recut can move the train while its window is still open.
#[test]
fn a_running_probe_is_cancelled_when_the_train_moves_to_another_generation() {
    let fleet = Fleet::new();
    let (db, linux, pin) = (fleet.db.clone(), fleet.linux.clone(), Mutex::new(None));
    let pin = Arc::new(pin);
    let old = pin.clone();
    let (_, mut tips, stopped) = fleet.endless_probe(move || {
        recut(&db, old.lock().unwrap().as_ref().unwrap(), &linux);
    });
    *pin.lock().unwrap() = Some(fleet.active().pin);

    let turn = tips.turn(&fleet.linux, 0);

    assert_eq!(
        stopped.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "{turn:?}"
    );
    assert_eq!(fleet.active().phase, Phase::Verifying);
}
