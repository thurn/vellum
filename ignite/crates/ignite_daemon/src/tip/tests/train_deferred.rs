//! After a train promotes, each canonical verifier runs the checks the train deferred at the
//! shipped `master`, oldest newest result first, files a regression for each failure without
//! touching a train, and yields to a new train between batches. A `[train] helpers` machine
//! sweeps the portable ones too, while the canonical host verifies the next train.

use super::selection::{fleet as selecting, scored, verify};
use super::*;
use ignite_core::protocol::hub::OpenRegression;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};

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
fn promoting() -> (Fleet, TipCheck, TipCheck) {
    promoting_with(|_| {})
}

/// [`promoting`], with `setup` applied to the fleet before the train is cut.
fn promoting_with(setup: impl FnOnce(&mut Fleet)) -> (Fleet, TipCheck, TipCheck) {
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
fn ship(fleet: &Fleet, verifier: &mut TipVerifier) {
    assert_eq!(round(fleet, verifier), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(CUT));
    assert_eq!(round(fleet, verifier), TipOutcome::Recovered);
    fleet.complete();
}

fn round(fleet: &Fleet, verifier: &mut TipVerifier) -> TipOutcome {
    verifier.round(&fleet.linux, 0).unwrap().unwrap().1
}

/// The checks run at `at` since run `from`, in order.
fn ran_at(fleet: &Fleet, at: &str, from: usize) -> Vec<CheckName> {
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
        Some(Box::new(move |_| clock.advance(6. * 3600.)));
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
