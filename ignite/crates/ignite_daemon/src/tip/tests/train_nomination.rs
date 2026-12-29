//! An earlier train excluded a landing that stayed on staging, and another ticket landed an
//! overlapping fix before the next cut, so the exclusion's inverse patch conflicts. The next
//! train must neither retry the exclusion forever nor credit the fix without the original check.

use super::*;
use ignite_core::tipround::shared::train::Remedy;
use ignite_core::traits::RevertOutcome;
use ignite_store::hub::tickets;

pub(super) const FIX: &str = "cccc002";

impl Fleet {
    /// Train 1 excludes the retained landing CUT, owned by TK.1. TK.2 lands FIX, which changes the
    /// same lines, and train 2's exclusion of CUT conflicts. The original check is not listed at
    /// FIX, so it cannot run again, and the train is held.
    pub(super) fn conflicted(&self) -> Record {
        self.defer_and_ship(true);
        self.later_cut(FIX, false);
        self.world.git.script_revert(RevertOutcome::Conflict {
            files: vec!["src/a".into()],
        });
        assert!(self.local().round(&self.linux, 0).is_err());
        assert_eq!(self.recover(), TipOutcome::Recovered);
        self.active()
    }

    fn nominate(&self, pin: &Pin, receipt: &str, owner: &str) -> ignite_core::traits::Result<()> {
        nominate(&self.linux, pin, receipt, owner)
    }
}

/// Asks the hub, from the machine of `ctx`, to nominate `receipt` as the fix of CUT.
pub(super) fn nominate(
    ctx: &Context,
    pin: &Pin,
    receipt: &str,
    owner: &str,
) -> ignite_core::traits::Result<()> {
    let action = Action::Remedy {
        pin: pin.clone(),
        remedy: Remedy::Nominate {
            source: commit(CUT),
            receipt: commit(receipt),
            owner: ticket(owner),
        },
        reason: "the later landing rewrote the failing function".into(),
    };
    train::send(ctx, action).map(|_| ())
}

#[test]
fn a_conflicting_exclusion_is_owned_once_and_not_retried_at_the_same_head() {
    let fleet = Fleet::new();
    let record = fleet.conflicted();
    let conflict = record.exclusion_conflict.clone().unwrap();
    assert_eq!(conflict.owner, ticket("TK.1"));
    assert_eq!(conflict.source, commit(CUT));
    assert_eq!(conflict.head, commit(FIX));
    assert!(record.blocked.as_deref().unwrap().contains("TK.1"));
    let owned = |db: &rusqlite::Connection| {
        let owner = tickets::load(db, "TK.1").unwrap().unwrap();
        assert_eq!(owner.priority, 0);
        assert_ne!(owner.status, ignite_core::protocol::tickets::Status::Closed);
        tickets::comments(db, "TK.1")
            .unwrap()
            .into_iter()
            .filter(|c| c.text.contains("ignite train nominate"))
            .count()
    };
    assert_eq!(owned(&fleet.db.lock().unwrap()), 1);

    // The hub hands out no exclusion at this head, and the verifier does not ask to verify a
    // held train, so a later round neither attempts the inverse patch nor fails.
    fleet.world.git.script_revert(RevertOutcome::Conflict {
        files: vec!["src/a".into()],
    });
    let second = fleet.local().round(&fleet.linux, 0).unwrap();
    assert!(
        !matches!(second, Some((_, TipOutcome::Recovered))),
        "{second:?}"
    );
    assert!(
        train::send(
            &fleet.linux,
            Action::Claim {
                pin: record.pin.clone(),
                operation: Operation::Exclude(commit(CUT)),
            },
        )
        .is_err()
    );
    let after = fleet.active();
    assert_eq!(after.pin, record.pin);
    assert_eq!(after.exclusion_conflict, record.exclusion_conflict);
    assert_eq!(owned(&fleet.db.lock().unwrap()), 1);
}

#[test]
fn only_the_owner_can_nominate_a_fix_in_the_cut_and_it_lifts_only_after_its_original_check() {
    let fleet = Fleet::new();
    let record = fleet.conflicted();
    let pin = &record.pin;
    let mut stale = pin.clone();
    stale.generation += 1;
    // Another ticket, a receipt outside the cut, the source itself and a stale pin are refused.
    assert!(fleet.nominate(pin, FIX, "TK.2").is_err());
    assert!(fleet.nominate(pin, "abcd999", "TK.1").is_err());
    assert!(fleet.nominate(pin, CUT, "TK.1").is_err());
    assert!(fleet.nominate(&stale, FIX, "TK.1").is_err());
    assert_eq!(fleet.active().exclusion_conflict, record.exclusion_conflict);

    fleet.nominate(pin, FIX, "TK.1").unwrap();
    assert!(fleet.nominate(pin, FIX, "TK.1").is_err());
    let nominated = fleet.active();
    assert_eq!(nominated.pin, *pin);
    assert_eq!(nominated.exclusion_conflict, None);
    assert_eq!(nominated.blocked, None);
    {
        let db = fleet.db.lock().unwrap();
        let (_, remedies) = journal::entries(&db, pin.train).unwrap();
        assert_eq!(remedies.len(), 1);
        assert!(matches!(remedies[0].remedy, Remedy::Nominate { .. }));
    }

    // The verifiers run the original failing check again at this head, and it passes.
    let head = commit(FIX);
    let original = check("a", 'd');
    fleet.world.store(&original.key, Outcome::Pass, "m-1");
    fleet
        .world
        .work
        .set_checks(&head, vec![original.clone(), check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(
        fleet
            .world
            .work
            .runs()
            .iter()
            .any(|(_, sha, checks, fresh)| *fresh
                && *sha == head
                && checks.contains(&original.check))
    );
    assert_eq!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .len(),
        1
    );
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    let decisions = fleet.decisions();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].verified_replacement.as_ref(), Some(&head));
    assert_eq!(decisions[0].owner, ticket("TK.1"));
    // A repeated nomination after the credit changes nothing.
    assert!(fleet.nominate(pin, FIX, "TK.1").is_err());
    fleet.ship();
    let db = fleet.db.lock().unwrap();
    assert!(journal::exclusions(&db).unwrap().is_empty());
    let history = journal::delivery_history(&db).unwrap();
    assert_eq!(
        history
            .shipments
            .iter()
            .map(|s| s.decisions.len())
            .collect::<Vec<_>>(),
        [1, 1]
    );
}

#[test]
fn a_replacement_still_needs_its_original_check_after_the_deadline() {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.train.deadline_minutes = 150;
    }
    let record = fleet.conflicted();
    fleet.linux.config.train.verify_minutes = 30;
    fleet.windows.config.train.verify_minutes = 30;
    fleet.nominate(&record.pin, FIX, "TK.1").unwrap();
    fleet.world.clock.advance(151.0 * 60.0);

    let head = commit(FIX);
    let original = check("a", 'd');
    let other = check("other", 'e');
    *fleet.world.work.scoring.lock().unwrap() = Some(crate::checks::Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            selection::scored(&original, 0.1, 1.0),
            selection::scored(&other, 5.0, 1.0),
        ],
    });
    fleet
        .world
        .work
        .set_checks(&head, vec![original.clone(), other.clone()]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    let evidence = journal::evidence_with_deferred(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    assert_eq!(evidence[0].passed, [original.key]);
    assert_eq!(evidence[0].deferred, [other.key]);
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    assert_eq!(
        fleet.decisions()[0].verified_replacement.as_ref(),
        Some(&head)
    );
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

#[test]
fn a_nominated_fix_that_fails_the_original_check_keeps_the_exclusion() {
    let fleet = Fleet::new();
    let record = fleet.conflicted();
    fleet.nominate(&record.pin, FIX, "TK.1").unwrap();
    let head = commit(FIX);
    fleet
        .world
        .work
        .set_checks(&head, vec![check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(fleet.peer().verify(&fleet.windows, &head).is_err());
    assert_eq!(fleet.active().phase, Phase::Verifying);
    let db = fleet.db.lock().unwrap();
    let left = journal::exclusions(&db).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].verified_replacement, None);
}
