//! A train's join with staging waits 20 minutes for the staging adaptation of a repair it
//! shipped. After that the next train is cut without the adaptation, and owes it.

use super::*;
use ignite_core::tipround::shared::train::{
    BranchDisposition as Branch, Evidence, OwedState, Remedy, TrainId,
};
use ignite_core::traits::{Clock as _, Rebase};

const FIX: &str = "eeee004";
const JOIN: &str = "abcd007";
const LATER: &str = "cccc006";
/// The adaptation's landing on staging.
const ADAPTED: &str = "dada009";
/// The same change on the train that owes it.
const CARRIED: &str = "adad010";

impl Fleet {
    /// The disposition of the repair that the first train shipped.
    fn shipped_repair(&self) -> Branch {
        let db = self.db.lock().unwrap();
        journal::dispositions(&db, TrainId(1)).unwrap()[0]
            .staging
            .clone()
    }

    /// Lands the adaptation `owner` on staging as [`ADAPTED`], after `history`.
    fn adapt(&self, owner: &TicketId, history: &[&str]) {
        let tip = commit(ADAPTED);
        self.world
            .work
            .add_landing(owner.as_str(), &[ADAPTED], &["src/a"]);
        self.world.land(&tip);
        let mut all = history.to_vec();
        all.push(ADAPTED);
        self.history(FIX, ADAPTED, &all);
        let now = self.world.clock.now();
        let db = self.db.lock().unwrap();
        candidate_round::accept(&db, &tip, now, false).unwrap();
        db.execute(
            "UPDATE tickets SET status='closed',landed_at=?1,landed=?2 WHERE id=?3",
            rusqlite::params![
                now.to_string(),
                serde_json::json!({"commits":[ADAPTED],"files":["src/a"],"note":""}).to_string(),
                owner.as_str()
            ],
        )
        .unwrap();
    }

    fn poll(&self) -> Option<super::super::candidate::Selected> {
        self.local().next_candidate(&self.linux).unwrap()
    }

    fn replays_as(&self, outcome: Rebase) {
        self.world
            .git
            .set_replay_selected(&commit(LATER), &[commit(ADAPTED)], outcome);
    }

    fn owed(&self) -> OwedState {
        self.active().owed[0].state.clone()
    }

    fn evidence(&self) -> Vec<Evidence> {
        let pin = self.active().pin;
        journal::evidence(&self.db.lock().unwrap(), &pin).unwrap()
    }
}

/// The first train has joined staging without the adaptation `owner`, and nothing landed since.
fn joined() -> (Fleet, TicketId) {
    let (fleet, owner) = delivery::awaiting_adaptation();
    fleet.world.clock.advance(2. * 60.);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(JOIN));
    assert_eq!(fleet.shipped_repair(), Branch::Adaptation(owner.clone()));
    (fleet, owner)
}

/// The second train was cut at [`LATER`] on schedule, and owes the adaptation.
fn owing() -> (Fleet, TicketId) {
    let (fleet, owner) = joined();
    fleet.land(LATER, false);
    fleet.history(FIX, LATER, &[JOIN, LATER]);
    fleet.world.clock.advance(6. * 3600.);
    let selected = fleet.poll().unwrap();
    assert_eq!(selected.commit, commit(LATER));
    let record = fleet.active();
    assert_eq!(record.pin.train, TrainId(2));
    assert_eq!(record.cut, commit(LATER));
    let [owed] = record.owed.as_slice() else {
        panic!("{:?}", record.owed)
    };
    assert_eq!((&owed.ticket, &owed.source), (&owner, &commit(FIX)));
    assert_eq!(owed.checks[0].check, name("unit:a"));
    assert!(owed.is_open());
    (fleet, owner)
}

/// Verifies the train's head on both platforms with the check that the shipped repair fixed.
fn verify(fleet: &Fleet, head: &str) {
    let head = commit(head);
    fleet.world.work.set_checks(&head, vec![check("a", 'f')]);
    fleet.local().verify(&fleet.linux, &head).unwrap();
    fleet.peer().verify(&fleet.windows, &head).unwrap();
}

#[test]
fn a_verified_train_ships_while_the_staging_adaptation_remains_open() {
    let (fleet, owner) = owing();
    verify(&fleet, LATER);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(LATER));
    assert_eq!(fleet.shipped_repair(), Branch::Adaptation(owner.clone()));
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let third = "ffff011";
    fleet.land(third, false);
    fleet.history(LATER, third, &[third]);
    fleet.world.clock.advance(6. * 3600.);
    assert_eq!(fleet.poll().unwrap().commit, commit(third));
    assert_eq!(fleet.active().owed[0].ticket, owner);
    assert_eq!(fleet.active().owed[0].checks[0].check, name("unit:a"));
}

#[test]
fn an_early_staging_landing_can_still_supply_the_repair() {
    let (fleet, owner) = owing();
    fleet.adapt(&owner, &[JOIN, LATER]);
    fleet.replays_as(Rebase::Clean {
        onto: commit(LATER),
        head: commit(CARRIED),
        landed_since: 0,
    });
    fleet.history(LATER, CARRIED, &[CARRIED]);
    let operation = Operation::Repair(commit(ADAPTED));
    assert_eq!(fleet.poll().unwrap().recovery, Some(operation));
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(CARRIED));
    let record = fleet.active();
    assert_eq!(record.pin.head, commit(CARRIED));
    assert_eq!(record.phase, Phase::Verifying);
    assert_eq!(
        fleet.owed(),
        OwedState::Carried {
            receipt: commit(ADAPTED),
            head: commit(CARRIED)
        }
    );
    // The change came from staging, so no copy goes back there.
    assert_eq!(
        fleet.decisions()[0].staging,
        Branch::Applied(commit(ADAPTED))
    );
    // The first train's repair stays unsettled until master has it again.
    assert_eq!(fleet.shipped_repair(), Branch::Adaptation(owner));

    verify(&fleet, CARRIED);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    fleet.history(FIX, CARRIED, &[JOIN, LATER, CARRIED]);
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(CARRIED));
    assert_eq!(fleet.shipped_repair(), Branch::Applied(commit(ADAPTED)));
}

#[test]
fn an_adaptation_that_lands_before_the_cut_leaves_nothing_owed() {
    let (fleet, owner) = joined();
    fleet.adapt(&owner, &[JOIN]);
    fleet.world.clock.advance(6. * 3600.);
    assert_eq!(fleet.poll().unwrap().commit, commit(ADAPTED));
    assert_eq!(fleet.active().pin.train, TrainId(2));
    assert!(fleet.active().owed.is_empty());
    assert_eq!(fleet.shipped_repair(), Branch::Applied(commit(ADAPTED)));
}

/// The owed check is required on both platforms' rounds even once the train is past its
/// deadline, when verifiers defer whatever is slow and not an earlier failure of the train.
#[test]
fn the_checks_of_an_owed_repair_are_required_and_never_deferred() {
    let (fleet, _) = owing();
    let (_, claim) = train::send(
        &fleet.linux,
        Action::Claim {
            pin: fleet.active().pin,
            operation: Operation::Verify(Os::Linux),
        },
    )
    .unwrap();
    assert!(claim.obligations.contains(&name("unit:a")));
    assert!(claim.earlier_failures.contains(&name("unit:a")));
}

/// The adaptation is on the train, but Linux deferred the check that the repair fixed and
/// Windows does not list it. The train must not ship on that evidence.
#[test]
fn a_train_is_not_promoted_while_an_owed_check_is_deferred() {
    for deferred in [false, true] {
        let (fleet, owner) = owing();
        fleet.adapt(&owner, &[JOIN, LATER]);
        fleet.replays_as(Rebase::Clean {
            onto: commit(LATER),
            head: commit(CARRIED),
            landed_since: 0,
        });
        fleet.history(LATER, CARRIED, &[CARRIED]);
        assert_eq!(fleet.recover(), TipOutcome::Recovered);
        let head = commit(CARRIED);
        fleet.world.work.set_checks(&head, vec![check("a", 'f')]);
        fleet.local().verify(&fleet.linux, &head).unwrap();
        if deferred {
            let changed = fleet
                .db
                .lock()
                .unwrap()
                .execute(
                    "UPDATE train_evidence SET evidence_json=json_set(evidence_json,
                       '$.deferred',json_extract(evidence_json,'$.passed'),
                       '$.passed',json('[]'),'$.required',json('[]'))
                     WHERE platform='linux'",
                    [],
                )
                .unwrap();
            assert!(changed > 0);
        }
        fleet.world.work.set_checks(&head, vec![]);
        fleet.peer().verify(&fleet.windows, &head).unwrap();
        let phase = if deferred {
            Phase::Verifying
        } else {
            Phase::Promoting
        };
        assert_eq!(fleet.active().phase, phase);
    }
}

#[test]
fn a_hub_restart_keeps_what_is_owed() {
    let (fleet, owner) = owing();
    let path = ignite_core::test_files::temp_dir().join("owed-hub.db");
    fleet
        .db
        .lock()
        .unwrap()
        .execute("VACUUM INTO ?1", [path.to_str().unwrap()])
        .unwrap();
    let restarted = ignite_store::hub::open(&path).unwrap();
    let record = journal::status(&restarted).unwrap().active.unwrap();
    assert_eq!(record.owed, fleet.active().owed);
    assert_eq!(record.owed[0].ticket, owner);
    let shipped = journal::dispositions(&restarted, TrainId(1)).unwrap();
    assert_eq!(shipped[0].staging, Branch::Adaptation(owner));
}

/// A failure needs a repair on the cut. No landing of this cut caused the failure.
#[test]
fn an_inherited_failure_gets_a_direct_repair_even_while_staging_is_busy() {
    let (fleet, _) = owing();
    let head = commit(LATER);
    fleet.world.work.set_checks(&head, vec![check("a", 'f')]);
    fleet
        .world
        .work
        .set_outcome(&head, &name("unit:a"), Outcome::Fail);
    fleet.local().verify(&fleet.linux, &head).unwrap();
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    assert!(fleet.evidence().iter().any(|e| !e.failed.is_empty()));
    assert_eq!(fleet.active().phase, Phase::Repairing);
    assert!(fleet.poll().and_then(|s| s.recovery).is_none());
    let mut db = fleet.db.lock().unwrap();
    ignite_hub::upkeep::Upkeep::new(None)
        .unwrap()
        .pass(&mut db, fleet.world.clock.now())
        .unwrap();
    let repairs = journal::repairs::owners(&db, TrainId(2)).unwrap();
    assert!(repairs.iter().any(|(_, repair)| {
        repair.cause == journal::repairs::Cause::Unattributed
            && repair.evidence.iter().any(|seen| {
                seen.result
                    .as_ref()
                    .is_some_and(|key| key.check == name("unit:a"))
            })
    }));
    drop(db);
    let owner = fleet.active().owed[0].ticket.clone();
    fleet.adapt(&owner, &[JOIN, LATER]);
    assert!(fleet.poll().and_then(|s| s.recovery).is_none());
}

/// The train then needs a repair written for it, and ships once the owed check passes there.
#[test]
fn an_adaptation_that_conflicts_with_the_train_is_tried_once() {
    let (fleet, owner) = owing();
    fleet.adapt(&owner, &[JOIN, LATER]);
    fleet.replays_as(Rebase::Conflict {
        files: vec!["src/a".into()],
    });
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(
        fleet.owed(),
        OwedState::Conflicted {
            receipt: commit(ADAPTED),
            head: commit(LATER),
            files: vec!["src/a".into()]
        }
    );
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(LATER));
    let head = commit(LATER);
    fleet.world.work.set_checks(&head, vec![check("a", 'f')]);
    fleet
        .world
        .work
        .set_outcome(&head, &name("unit:a"), Outcome::Fail);
    fleet.local().verify(&fleet.linux, &head).unwrap();
    let mut db = fleet.db.lock().unwrap();
    ignite_hub::upkeep::Upkeep::new(None)
        .unwrap()
        .pass(&mut db, fleet.world.clock.now())
        .unwrap();
    let owners = journal::repairs::owners(&db, TrainId(2)).unwrap();
    let (repair, _) = owners
        .iter()
        .find(|(_, r)| r.cause == journal::repairs::Cause::Unattributed)
        .unwrap();
    let ticket = ignite_store::hub::tickets::load(&db, repair.as_str())
        .unwrap()
        .unwrap();
    let body = ticket.body;
    assert!(
        body.contains(&format!("{owner} landed it on staging")),
        "{body}"
    );
}

/// The staging copy of the join holds nothing the train lacks, so an empty replay is carried.
#[test]
fn an_adaptation_already_on_the_train_changes_nothing_there() {
    let (fleet, owner) = owing();
    fleet.adapt(&owner, &[JOIN, LATER]);
    fleet.replays_as(Rebase::Clean {
        onto: commit(LATER),
        head: commit(LATER),
        landed_since: 0,
    });
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().pin.head, commit(LATER));
    verify(&fleet, LATER);
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

/// The verifier's process ended after the hub recorded the push and before Git made it. No
/// worker holds the adaptation any more, so the same machine makes the recorded push.
#[test]
fn an_interrupted_push_of_an_adaptation_is_finished_by_its_own_machine() {
    let (fleet, owner) = owing();
    fleet.adapt(&owner, &[JOIN, LATER]);
    let pin = fleet.active().pin;
    let operation = Operation::Repair(commit(ADAPTED));
    let (_, claim) = train::send(
        &fleet.linux,
        Action::Claim {
            pin: pin.clone(),
            operation: operation.clone(),
        },
    )
    .unwrap();
    let mutation = Mutation {
        lease: claim.lease.unwrap(),
        operation,
        expected_ref: Some(pin.head),
        target: commit(CARRIED),
    };
    let commits = vec![commit(CARRIED)];
    let (_, grant) = train::send(&fleet.linux, Action::Adopt { mutation, commits }).unwrap();
    assert!(grant.push_authorized);
    assert!(fleet.poll().and_then(|s| s.recovery).is_none());
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(LATER));

    fleet.world.clock.advance(3600.);
    fleet.peer().next_candidate(&fleet.windows).unwrap();
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(LATER));
    fleet.poll();
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(CARRIED));
    assert_eq!(fleet.active().pin.head, commit(CARRIED));
}

/// A closed adaptation without a landing still needs the landing that replaced it, whether the
/// first train is still reconciling or the next one owes it.
#[test]
fn an_adaptation_closed_without_landing_waits_for_a_nomination() {
    let close = |fleet: &Fleet, owner: &TicketId| {
        fleet
            .db
            .lock()
            .unwrap()
            .execute(
                "UPDATE tickets SET status='closed' WHERE id=?1",
                [owner.as_str()],
            )
            .unwrap();
    };
    let (fleet, owner) = delivery::awaiting_adaptation();
    close(&fleet, &owner);
    fleet.world.clock.advance(3600.);
    assert!(fleet.poll().is_none());
    assert_eq!(fleet.active().phase, Phase::Reconciling);

    let (fleet, owner) = owing();
    close(&fleet, &owner);
    assert_eq!(fleet.poll().unwrap().recovery, None);
    // Another ticket landed the same change.
    fleet.adapt(&owner, &[JOIN, LATER]);
    fleet
        .db
        .lock()
        .unwrap()
        .execute_batch(&format!(
            "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,
               landed_at,landed)
             SELECT 'OTHER','Fix','closed',created_at,'a','b',1,landed_at,landed
             FROM tickets WHERE id='{owner}';
             UPDATE tickets SET landed_at=NULL,landed=NULL WHERE id='{owner}';"
        ))
        .unwrap();
    assert_eq!(fleet.poll().unwrap().recovery, None);
    train::send(
        &fleet.linux,
        Action::Remedy {
            pin: fleet.active().pin,
            remedy: Remedy::Nominate {
                source: commit(FIX),
                receipt: commit(ADAPTED),
                owner,
            },
            reason: "another ticket landed the same repair".into(),
        },
    )
    .unwrap();
    assert_eq!(
        fleet.poll().unwrap().recovery,
        Some(Operation::Repair(commit(ADAPTED)))
    );
}
