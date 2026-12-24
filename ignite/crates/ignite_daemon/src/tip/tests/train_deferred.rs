//! After a train promotes, each canonical verifier runs the checks the train deferred at the
//! shipped `master`, oldest newest result first, files a regression for each failure without
//! touching a train, and yields to a new train between batches. A `[train] helpers` machine
//! sweeps the portable ones too, while the canonical host verifies the next train.

use std::time::Duration;

use super::selection::{fleet as selecting, scored, verify};
use super::*;
use ignite_core::protocol::hub::OpenRegression;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};
use ignite_core::traits::Clock;

const LATER: &str = "cccc006";
const HELPER: &str = "helper";

/// A check of `family`, which sorts after `unit`.
fn other(text: &str, hash: char) -> TipCheck {
    let mut check = check(text, hash);
    check.check = name(&format!("zeta:{text}"));
    check.key.check = check.check.clone();
    check.family = "zeta".to_owned();
    check
}

/// A train that verified on Linux alone within one minute, requiring `cheap` and `edited` and
/// deferring `expensive` and `old`, and now promoting. `old`'s newest result is an hour older
/// than `expensive`'s, so the sweep runs it first even though its family sorts last.
pub(super) fn promoting() -> (Fleet, TipCheck, TipCheck) {
    promoting_with(|_| {})
}

/// [`promoting`], with `setup` applied to the fleet before the train is cut.
pub(super) fn promoting_with(setup: impl FnOnce(&mut Fleet)) -> (Fleet, TipCheck, TipCheck) {
    let (mut fleet, [cheap, expensive, edited]) = selecting(1);
    fleet.linux.config.train.sweep_deferred = true;
    setup(&mut fleet);
    let old = other("old", 'd');
    {
        let mut scoring = fleet.world.work.scoring.lock().unwrap();
        let records = &mut scoring.as_mut().unwrap().checks;
        records[1].last_result = Some(NOW.plus_seconds(-3600.));
        let mut record = scored(&old, 0.05, 200.0);
        record.last_result = Some(NOW.plus_seconds(-7200.));
        records.push(record);
    }
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap, expensive.clone(), edited, old.clone()]);
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    (fleet, expensive, old)
}

/// Promotes and reconciles the train, so that no train is active.
pub(super) fn ship(fleet: &Fleet, verifier: &mut TipVerifier) {
    assert_eq!(round(fleet, verifier), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(CUT));
    assert_eq!(round(fleet, verifier), TipOutcome::Recovered);
    fleet.complete();
}

pub(super) fn round(fleet: &Fleet, verifier: &mut TipVerifier) -> TipOutcome {
    verifier.round(&fleet.linux, 0).unwrap().unwrap().1
}

/// The checks run at `at` since run `from`, in order.
pub(super) fn ran_at(fleet: &Fleet, at: &str, from: usize) -> Vec<CheckName> {
    fleet.world.work.runs()[from..]
        .iter()
        .filter(|run| run.1 == commit(at))
        .flat_map(|run| run.2.clone())
        .collect()
}

#[test]
fn the_deferred_checks_run_at_the_promoted_master_oldest_newest_result_first() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let before = fleet.world.work.runs().len();
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    // Every check at this `master` has a verdict now, so nothing is due until it moves.
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

/// A check with no recorded result is new, or the hub did not answer for its family. It runs
/// before a check that ran an hour ago, but not before one that ran 20 hours ago: on December 23
/// such checks of one large family kept `client-test` over a day without a verdict.
#[test]
fn a_check_with_no_recorded_result_waits_for_one_near_the_verdict_bound() {
    for (expensive_hours, old_hours) in [(None, Some(20.)), (Some(1.), None)] {
        let (fleet, expensive, old) = promoting();
        let mut verifier = fleet.local();
        ship(&fleet, &mut verifier);
        let now = fleet.world.clock.now();
        for (check, hours) in [(&expensive, expensive_hours), (&old, old_hours)] {
            let mut scoring = fleet.world.work.scoring.lock().unwrap();
            let records = &mut scoring.as_mut().unwrap().checks;
            let record = records.iter_mut().find(|r| r.check == check.check).unwrap();
            record.last_result = hours.map(|hours: f64| now.plus_seconds(-hours * 3600.));
        }
        let before = fleet.world.work.runs().len();
        round(&fleet, &mut verifier);
        assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    }
}

#[test]
fn a_deferred_failure_files_one_regression_and_the_next_train_still_ships() {
    let (fleet, expensive, _) = promoting();
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_outcome(&cut, &expensive.check, Outcome::Fail);
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 2,
            failed: vec![expensive.check.clone()]
        }
    );
    let filed = fleet.world.hub.regressions();
    assert_eq!(filed.len(), 1, "{filed:?}");
    assert_eq!(filed[0].check, expensive.check);
    assert_eq!(filed[0].detected_at, Some(cut.clone()));

    // The hub now has the regression open. The next train, cut six hours later, defers the
    // failing check, whose fix it does not carry, and ships.
    let ticket = ticket("tk.1");
    fleet.world.hub.set_open_regressions(vec![OpenRegression {
        check: expensive.check.clone(),
        ticket: ticket.clone(),
        retiring: false,
        off: false,
    }]);
    // It is now also cheap and valuable enough that the budget alone would require it.
    {
        let mut scoring = fleet.world.work.scoring.lock().unwrap();
        let record = &mut scoring.as_mut().unwrap().checks[1];
        record.regression = Some(ticket);
        record.share = Some(ignite_core::score::shares::Share {
            value: 9.0,
            seconds: 1.0,
            limit: 1.0,
        });
    }
    fleet.land(LATER, false);
    fleet.history(CUT, LATER, &[LATER]);
    let listed = fleet.world.work.listed(&cut);
    fleet.world.work.set_checks(&commit(LATER), listed);
    fleet
        .world
        .work
        .set_outcome(&commit(LATER), &expensive.check, Outcome::Fail);
    fleet.world.clock.advance(6. * 3600.);
    let before = fleet.world.work.runs().len();
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().cut, commit(LATER));
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert!(!ran_at(&fleet, LATER, before).contains(&expensive.check));
    assert_eq!(fleet.world.hub.regressions().len(), 1);
}

#[test]
fn a_sweep_yields_to_a_new_train_between_batches() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    // The `unit` family runs after `zeta`, whose checks are older. Just before its batches,
    // a landing arrives and the next boundary passes, so the hub cuts a new train.
    fleet.land(LATER, false);
    fleet.history(CUT, LATER, &[LATER]);
    let clock = fleet.world.clock.clone();
    fleet.world.work.before_batches.lock().unwrap().insert(
        "unit".to_owned(),
        Arc::new(move || clock.advance(6. * 3600.)),
    );
    let before = fleet.world.work.runs().len();
    assert!(matches!(
        round(&fleet, &mut verifier),
        TipOutcome::Superseded { .. }
    ));
    assert_eq!(
        ran_at(&fleet, CUT, before),
        std::slice::from_ref(&old.check)
    );
    assert_eq!(fleet.active().phase, Phase::Preparing);
    fleet.world.work.before_batches.lock().unwrap().clear();

    // The tip loop starts the new train's round next, and only after it ships does the sweep
    // carry on, at the new `master`.
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert!(selected.pin.is_some(), "{selected:?}");
    assert!(!ran_at(&fleet, CUT, before).contains(&expensive.check));
}

/// Names a third machine, `helper`, in `[train] helpers`.
fn name_helper(fleet: &mut Fleet) {
    fleet.linux.config.train.helpers = vec![HELPER.into()];
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    let conn = fleet.db.lock().unwrap();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen,train_version)
         VALUES ('m-3',?1,'linux',8,8192,'test',?2,?3)",
        rusqlite::params![
            HELPER,
            NOW.to_string(),
            ignite_core::tipround::shared::train::VERSION
        ],
    )
    .unwrap();
    candidate_round::publish(&conn, &policy).unwrap();
}

/// The context of the machine [`name_helper`] named.
fn helper(fleet: &Fleet) -> Context {
    let mut helper = fleet.linux.clone();
    helper.machine = MachineId::new("m-3").unwrap();
    helper.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(helper.machine.clone()),
    );
    helper
}

#[test]
fn a_helper_sweeps_the_portable_deferred_checks_while_the_canonical_host_is_busy() {
    let (fleet, expensive, old) = promoting_with(name_helper);
    let helper = helper(&fleet);
    let mut owner = fleet.local();
    ship(&fleet, &mut owner);
    let before = fleet.world.work.runs().len();

    // With no train batch free, the helper's next round is the sweep at the shipped `master`.
    let mut helping = TipVerifier::new(fleet.world.work.clone(), "test").with_host(HELPER);
    let selected = helping.next_candidate(&helper).unwrap().unwrap();
    assert_eq!(selected.commit, commit(CUT));
    assert!(selected.pin.is_none() && !selected.portable, "{selected:?}");
    let (_, outcome) = helping.round(&helper, 0).unwrap().unwrap();
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    let by_helper: Vec<CheckName> = fleet.world.work.runs()[before..]
        .iter()
        .filter(|run| run.0.as_str() == "m-3" && run.1 == commit(CUT))
        .flat_map(|run| run.2.clone())
        .collect();
    assert_eq!(by_helper, [old.check, expensive.check]);
    assert!(helping.next_candidate(&helper).unwrap().is_none());

    // The canonical host's sweep finds every check answered and runs nothing.
    assert_eq!(
        round(&fleet, &mut owner),
        TipOutcome::Swept {
            ran: 0,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before).len(), 2);
}

/// A train cut while a sweep lists `master` takes the verifier as soon as the listing is made,
/// before the sweep runs any check. Listing a new `master` can build for many minutes.
#[test]
fn a_sweep_yields_to_a_train_cut_while_it_lists() {
    let (fleet, _, _) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    fleet.land(LATER, false);
    fleet.history(CUT, LATER, &[LATER]);
    let clock = fleet.world.clock.clone();
    *fleet.world.work.before_listing.lock().unwrap() =
        Some(Arc::new(move |_| clock.advance(6. * 3600.)));
    let before = fleet.world.work.runs().len();
    assert!(matches!(
        round(&fleet, &mut verifier),
        TipOutcome::Superseded { .. }
    ));
    assert!(ran_at(&fleet, CUT, before).is_empty());
    assert_eq!(fleet.active().phase, Phase::Preparing);
}

/// A day of trains cut back to back, as on December 17: each is cut as soon as the one before
/// it ships, so the canonical host verifies trains all day and never sweeps. The helper sweeps
/// each shipped `master` while the next train verifies, so every check a train deferred has a
/// verdict at the `master` it shipped in before the next train ships, well within the 24-hour
/// bound. Until then the hub refused every batch claim outside a train's lease, so the helper
/// listed and built at each `master` and ran nothing.
#[test]
fn a_helper_sweeps_every_master_through_a_day_of_back_to_back_trains() {
    let (fleet, expensive, old) = promoting_with(name_helper);
    let helper = helper(&fleet);
    let mut owner = fleet.local();
    let mut helping = TipVerifier::new(fleet.world.work.clone(), "test").with_host(HELPER);
    let heads = [CUT, "cccc006", "cccc007", "cccc008"];
    for ((shipped, next), hash) in heads.iter().zip(heads.iter().skip(1)).zip(['1', '2', '3']) {
        // The train ships, and the next is cut at once and verified to its promotion.
        assert_eq!(round(&fleet, &mut owner), TipOutcome::Verified);
        assert_eq!(fleet.world.master(), commit(shipped));
        assert_eq!(round(&fleet, &mut owner), TipOutcome::Recovered);
        assert!(
            journal::status(&fleet.db.lock().unwrap())
                .unwrap()
                .active
                .is_none()
        );
        fleet.land(next, false);
        fleet.history(shipped, next, &[next]);
        // Each train changes every check's inputs, so no earlier result answers for it.
        let mut listed = fleet.world.work.listed(&commit(shipped));
        for check in &mut listed {
            check.key.hash = InputHash::new(hash.to_string().repeat(64)).unwrap();
        }
        fleet.world.work.set_checks(&commit(next), listed);
        fleet.world.clock.advance(6. * 3600.);
        let before = fleet.world.work.runs().len();
        assert_eq!(verify(&fleet), Exit::Success);
        assert_eq!(fleet.active().cut, commit(next));
        assert_eq!(fleet.active().phase, Phase::Promoting);
        assert!(!ran_at(&fleet, next, before).contains(&expensive.check));

        // While it waits to promote, the helper sweeps the shipped `master`.
        let selected = helping.next_candidate(&helper).unwrap().unwrap();
        assert_eq!(selected.commit, commit(shipped));
        let (_, outcome) = helping.round(&helper, 0).unwrap().unwrap();
        assert_eq!(
            outcome,
            TipOutcome::Swept {
                ran: 2,
                failed: vec![]
            },
            "at {shipped}"
        );
        let swept: Vec<CheckName> = fleet.world.work.runs()[before..]
            .iter()
            .filter(|run| run.0.as_str() == "m-3" && run.1 == commit(shipped))
            .flat_map(|run| run.2.clone())
            .collect();
        assert_eq!(swept, [old.check.clone(), expensive.check.clone()]);
    }
}

#[test]
fn a_sweep_whose_claims_the_hub_refuses_sweeps_master_again() {
    let (fleet, expensive, old) = promoting_with(name_helper);
    let refusing = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut helper = helper(&fleet);
    let refused = refusing.clone();
    helper.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(helper.machine.clone())
            .refusing(move |name| {
                (name == "tip_claim" && refused.load(std::sync::atomic::Ordering::SeqCst)).then(
                    || ignite_core::traits::Error::Conflict("the hub refused the claim".into()),
                )
            }),
    );
    let mut owner = fleet.local();
    ship(&fleet, &mut owner);
    let before = fleet.world.work.runs().len();

    // The hub refuses every claim, so the helper runs nothing and `master` is not swept.
    let mut helping = TipVerifier::new(fleet.world.work.clone(), "test").with_host(HELPER);
    assert_eq!(
        helping.round(&helper, 0).unwrap().unwrap().1,
        TipOutcome::Swept {
            ran: 0,
            failed: vec![]
        }
    );
    assert!(ran_at(&fleet, CUT, before).is_empty());

    // Once the hub grants claims, the helper's next round sweeps the same `master` again.
    refusing.store(false, std::sync::atomic::Ordering::SeqCst);
    let selected = helping.next_candidate(&helper).unwrap().unwrap();
    assert_eq!(selected.commit, commit(CUT));
    assert_eq!(
        helping.round(&helper, 0).unwrap().unwrap().1,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    assert!(helping.next_candidate(&helper).unwrap().is_none());
}

/// [`name_helper`], with the helper declared as a Linux machine whose `tip_families` leaves out
/// every family the train defers, as cygnus's leaves portable families to the Macs.
fn name_portable_helper(fleet: &mut Fleet) {
    name_helper(fleet);
    fleet.linux.config.machine.insert(
        HELPER.into(),
        ignite_core::config::Machine {
            os: Some(Os::Linux),
            tip_families: Some(vec!["other".into()]),
            ..Default::default()
        },
    );
}

#[test]
fn a_helper_sweeps_deferred_families_its_tip_families_leave_out() {
    let (fleet, expensive, old) = promoting_with(name_portable_helper);
    let helper = helper(&fleet);
    let mut owner = fleet.local();
    ship(&fleet, &mut owner);
    let before = fleet.world.work.runs().len();

    // No train runs these families again, so the helper's sweep is their only schedule.
    let mut helping = TipVerifier::new(fleet.world.work.clone(), "test").with_host(HELPER);
    let (_, outcome) = helping.round(&helper, 0).unwrap().unwrap();
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    let by_helper: Vec<CheckName> = fleet.world.work.runs()[before..]
        .iter()
        .filter(|run| run.0.as_str() == "m-3" && run.1 == commit(CUT))
        .flat_map(|run| run.2.clone())
        .collect();
    assert_eq!(by_helper, [old.check, expensive.check]);
}

/// A helper on the canonical host's platform sweeps the checks keyed to that platform too,
/// before the portable ones, and leaves another platform's checks and machine-relative checks.
/// On December 22 the canonical macOS host verified trains all day, and the other Mac swept only
/// portable checks, so a family keyed to macOS went more than a day without a verdict.
#[test]
fn a_helper_sweeps_its_own_platforms_checks_before_the_portable_ones() {
    let (fleet, expensive, old) = promoting_with(name_portable_helper);
    let helper = helper(&fleet);
    let mut owner = fleet.local();
    ship(&fleet, &mut owner);
    let before = fleet.world.work.runs().len();

    // `expensive`'s newest result is newer than `old`'s, so only its platform puts it first.
    let keyed = |family: &str, os| {
        let mut check = expensive.clone();
        check.check = name(&format!("{family}:expensive"));
        check.key.check = check.check.clone();
        check.key.platform = Some(os);
        check.family = family.into();
        check
    };
    let native = keyed("zz-native", Os::Linux);
    let foreign = keyed("zz-foreign", Os::Macos);
    let mut measured = keyed("zz-measured", Os::Linux);
    measured.machine_relative = true;
    fleet.world.work.set_checks(
        &commit(CUT),
        vec![old.clone(), native.clone(), foreign, measured],
    );

    let mut helping = TipVerifier::new(fleet.world.work.clone(), "test").with_host(HELPER);
    let (_, outcome) = helping.round(&helper, 0).unwrap().unwrap();
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [native.check, old.check]);
}

/// cygnus is the canonical Linux host and a `[train] helpers` machine, but trains give every
/// portable family to the macOS host. Its sweep runs the portable checks the train deferred
/// as a helper would, so they do not wait for the macOS host's few hours between trains.
#[test]
fn a_canonical_host_that_owns_no_portable_family_sweeps_them_as_a_helper() {
    let (fleet, expensive, old) = promoting_with(name_helper);
    let mut owner = fleet.local();
    ship(&fleet, &mut owner);
    let before = fleet.world.work.runs().len();

    // A macOS host joins after the promotion and owns every portable family from now on.
    let mut linux = fleet.linux.clone();
    linux.config.machine.insert(
        "mac".into(),
        ignite_core::config::Machine {
            os: Some(Os::Macos),
            ..Default::default()
        },
    );
    linux
        .config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "mac".into());
    assert_eq!(linux.config.portable_verifier("zeta"), Some(Os::Macos));
    // cygnus lists a portable family it does not own from the owner's listing, with every
    // check not runnable here. Its sweep cut its batches from the runnable checks alone, so it
    // cut none and ran nothing.
    let cut = commit(CUT);
    let listed = fleet.world.work.listed(&cut);
    fleet.world.work.set_checks(
        &cut,
        listed
            .into_iter()
            .map(|mut check| {
                check.runnable = false;
                check
            })
            .collect(),
    );
    let (_, outcome) = owner.round(&linux, 0).unwrap().unwrap();
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
}

/// After a train promotes `master`, it may wait in `Phase::Reconciling` for a worker to land a
/// staging adaptation. No verifier operation is needed meanwhile, so the canonical host sweeps
/// the deferred checks at the promoted `master` instead of sitting idle.
#[test]
fn a_canonical_host_sweeps_master_while_a_promoted_train_awaits_reconciliation() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(CUT));
    let active = fleet.active();
    assert_eq!(active.phase, Phase::Reconciling);

    // Record a pending staging adaptation so reconciliation waits on a worker (`recovery = None`).
    let adaptation = TicketId::new("ADAPT").unwrap();
    let disposition = Disposition {
        pin: active.pin.clone(),
        source: commit(CUT),
        train: BranchDisposition::Applied(commit(CUT)),
        staging: BranchDisposition::Adaptation(adaptation.clone()),
        owner: TicketId::new("OWNER").unwrap(),
        evidence: Vec::new(),
        verified_replacement: None,
    };
    {
        let db = fleet.db.lock().unwrap();
        db.execute(
            "INSERT INTO tickets(id, title, body, acceptance, design, notes, status, type,
               priority, version, created_at, updated_at, created_by)
             VALUES (?1, 'Adapt staging', '', '', '', '', 'open', 'task', 1, 1, ?2, ?2, 'ignite')",
            rusqlite::params![adaptation.as_str(), NOW.to_string()],
        )
        .unwrap();
        db.execute(
            "INSERT INTO train_dispositions(train, source, excluded, disposition_json)
             VALUES (?1, ?2, 0, ?3)",
            rusqlite::params![
                active.pin.train.0 as i64,
                CUT,
                serde_json::to_string(&disposition).unwrap()
            ],
        )
        .unwrap();
    }

    let before = fleet.world.work.runs().len();
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    assert_eq!(fleet.active().phase, Phase::Reconciling);
}

#[test]
fn train_poll_schedule_polls_at_each_boundary_and_interval_without_spinning() {
    let (fleet, _, _) = promoting();
    let start = fleet.world.clock.now();
    let boundary = ignite_core::time::next_pacific_boundary(start, 6);
    let mut canonical =
        super::super::train::TrainPollSchedule::new(&fleet.linux, true, Duration::from_secs(60));
    assert!(!canonical.due(start));
    assert!(!canonical.due(start.plus_seconds(59.0)));
    assert!(canonical.due(start.plus_seconds(60.0)));
    assert!(!canonical.due(start.plus_seconds(61.0)));

    // Crossing a scheduled boundary triggers a poll even right after the previous poll,
    // and then advances the deadline so the next tick does not spin-poll.
    let just_before = boundary.plus_seconds(-10.0);
    assert!(canonical.due(just_before));
    assert!(!canonical.due(boundary.plus_seconds(-1.0)));
    assert!(canonical.due(boundary));
    assert!(!canonical.due(boundary.plus_seconds(1.0)));

    // Non-canonical helpers follow only the fixed poll interval.
    let mut helper_sched =
        super::super::train::TrainPollSchedule::new(&fleet.linux, false, Duration::from_secs(60));
    assert!(helper_sched.due(just_before));
    assert!(!helper_sched.due(boundary));
    assert!(helper_sched.due(just_before.plus_seconds(60.0)));
}

/// Crossing a scheduled train boundary while a deferred sweep is waiting (for a build, cores or
/// an in-flight batch) polls the hub, cancels the wait through the round's own stop, yields to
/// the due train before starting more sweep work, preserves already-completed sweep verdicts, and
/// finishes the remaining checks on the next sweep.
#[test]
fn a_sweep_yields_when_a_scheduled_boundary_passes_while_waiting_and_finishes_later() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet
        .local()
        .renewing_claims_every(Duration::from_millis(5));
    ship(&fleet, &mut verifier);

    fleet.land(LATER, false);
    fleet.history(CUT, LATER, &[LATER]);
    let listed = fleet.world.work.listed(&commit(CUT));
    fleet.world.work.set_checks(&commit(LATER), listed);

    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let work = fleet.world.work.clone();
    fleet.world.work.before_batches.lock().unwrap().insert(
        "unit".to_owned(),
        Arc::new(move || {
            work.until_stopped.lock().unwrap().insert(commit(CUT));
            let _ = entered_tx.send(());
        }),
    );

    let steps = crate::steps::Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("tip".to_owned()),
        crate::steps::Work::default(),
    );
    let before = fleet.world.work.runs().len();
    let boundary = ignite_core::time::next_pacific_boundary(fleet.world.clock.now(), 6);
    let clock = fleet.world.clock.clone();
    let outcome = std::thread::scope(|scope| {
        let driver = scope.spawn(move || {
            entered_rx
                .recv_timeout(Duration::from_secs(5))
                .expect("unit family started");
            clock.advance(boundary.seconds_since(clock.now()));
        });
        let _entered = activity.enter();
        let outcome = round(&fleet, &mut verifier);
        driver.join().unwrap();
        outcome
    });

    assert!(
        matches!(outcome, TipOutcome::Superseded { .. }),
        "{outcome:?}"
    );
    assert!(
        !activity.stop_requested(),
        "the sweep's own stop must be withdrawn after yielding"
    );
    assert_eq!(fleet.active().phase, Phase::Preparing);
    assert_eq!(fleet.active().cut, commit(LATER));
    assert_eq!(
        ran_at(&fleet, CUT, before),
        std::slice::from_ref(&old.check),
        "completed sweep work is preserved and no further sweep work runs after the boundary"
    );

    fleet.world.work.until_stopped.lock().unwrap().clear();
    fleet.world.work.before_batches.lock().unwrap().clear();

    // Linux selects, verifies, promotes and reconciles the due train first.
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert!(selected.pin.is_some(), "{selected:?}");
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(LATER));
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::Recovered);
    assert!(
        journal::status(&fleet.db.lock().unwrap())
            .unwrap()
            .active
            .is_none()
    );

    // The resumed sweep skips already-cached `old` and finishes only `expensive`.
    let resumed = fleet.world.work.runs().len();
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 1,
            failed: vec![]
        }
    );
    assert_eq!(
        ran_at(&fleet, LATER, resumed),
        std::slice::from_ref(&expensive.check)
    );
}

/// Crossing a scheduled boundary while waiting when no landing qualifies for a train polls the
/// hub once for that boundary and leaves the deferred sweep running to completion.
#[test]
fn a_boundary_without_a_qualifying_train_leaves_the_sweep_running() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet
        .local()
        .renewing_claims_every(Duration::from_millis(5));
    ship(&fleet, &mut verifier);

    let boundary = ignite_core::time::next_pacific_boundary(fleet.world.clock.now(), 6);
    let clock = fleet.world.clock.clone();
    let db = fleet.db.clone();
    fleet.world.work.before_batches.lock().unwrap().insert(
        "unit".to_owned(),
        Arc::new(move || {
            clock.advance(boundary.seconds_since(clock.now()));
            let deadline = std::time::Instant::now() + Duration::from_secs(2);
            while std::time::Instant::now() < deadline {
                let recorded: Option<String> = db
                    .lock()
                    .unwrap()
                    .query_row(
                        "SELECT value FROM meta WHERE key = 'train_schedule'",
                        [],
                        |row| row.get(0),
                    )
                    .ok();
                if recorded
                    .as_deref()
                    .is_some_and(|json| json.contains(&boundary.to_string()))
                {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }),
    );

    let steps = crate::steps::Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("tip".to_owned()),
        crate::steps::Work::default(),
    );
    let before = fleet.world.work.runs().len();
    let outcome = {
        let _entered = activity.enter();
        round(&fleet, &mut verifier)
    };
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    assert!(!activity.stop_requested());
    assert!(
        journal::status(&fleet.db.lock().unwrap())
            .unwrap()
            .active
            .is_none()
    );
}
