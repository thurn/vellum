//! Run the public verifier with the real hub journal. Each step can be
//! resumed by a different canonical host with no previous local state.

use super::*;
use ignite_core::tipround::shared::train::{BranchDisposition, JoinStep, JoinStepEntry, TrainId};
use ignite_core::traits::Clock as _;

const BASE: &str = "aaaa000";
const FIX: &str = "eeee004";
const COPY: &str = "ffff005";
const LATER: &str = "cccc006";
const JOIN: &str = "abcd007";
const FRESH: &str = "abcd008";

impl Fleet {
    pub(super) fn history(&self, from: &str, to: &str, commits: &[&str]) {
        self.world.work.histories.lock().unwrap().insert(
            (commit(from), commit(to)),
            commits.iter().map(|s| commit(s)).collect(),
        );
    }

    pub(super) fn seal(&self) {
        let target = self.world.git.tip(REF).unwrap_or_else(|_| commit(CUT));
        self.world.work.set_checks(&target, vec![check("a", 'e')]);
        assert_eq!(self.recover(), TipOutcome::TrainChecked);
        self.peer().verify(&self.windows, &target).unwrap();
        assert_eq!(self.active().phase, Phase::Promoting);
    }

    pub(super) fn merge(&self, staging: &str, target: &str) {
        let base = commit(staging);
        let head = self.world.master();
        self.world.git.set_not_ancestor(&head, &base);
        self.world
            .git
            .set_reconciliation(&base, &head, &base, commit(target));
    }

    pub(super) fn interrupted(&self, operation: Operation, base: &str, target: &str) -> Mutation {
        let (_, claim) = train::send(
            &self.linux,
            Action::Claim {
                pin: self.active().pin,
                operation: operation.clone(),
            },
        )
        .unwrap();
        let mutation = Mutation {
            lease: claim.lease.unwrap(),
            operation,
            expected_ref: Some(commit(base)),
            target: commit(target),
        };
        assert!(
            train::send(&self.linux, Action::Intent(mutation.clone()))
                .unwrap()
                .1
                .push_authorized
        );
        mutation
    }

    pub(super) fn complete(&self) {
        let db = self.db.lock().unwrap();
        assert!(journal::status(&db).unwrap().active.is_none());
        assert_eq!(journal::delivery_history(&db).unwrap().shipments.len(), 1);
    }
}

fn repaired() -> Fleet {
    let fleet = propagation::queued();
    propagation::replay(&fleet, CUT, COPY);
    assert_eq!(fleet.copy(), TipOutcome::Recovered);
    fleet.world.work.add_landing("COPY", &[COPY], &["src/a"]);
    fleet.history(BASE, FIX, &[CUT, "dddd003", FIX]);
    fleet.history(FIX, COPY, &[COPY]);
    fleet.seal();
    fleet
}

#[test]
fn a_clean_cut_ships_once_without_creating_an_unnecessary_merge() {
    let fleet = Fleet::new();
    fleet.seal();
    fleet.land(LATER, false);
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(CUT));
    assert!(
        fleet
            .local()
            .verify_selected(&fleet.linux, &selected)
            .is_err()
    );
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(LATER));
    assert_eq!(fleet.world.git.pushes().len(), 2);
    assert!(
        journal::delivery_history(&fleet.db.lock().unwrap())
            .unwrap()
            .reconciliations
            .is_empty()
    );
}

#[test]
fn the_expected_master_exact_passes_and_recorded_changes_are_all_required() {
    for fault in [
        "master",
        "missing",
        "wrong input",
        "extra commit",
        "disposition",
    ] {
        let fleet = repaired();
        let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
        match fault {
            "master" => fleet.world.git.set_tip("master", commit("cbca001")),
            "missing" => {
                fleet
                    .db
                    .lock()
                    .unwrap()
                    .execute("DELETE FROM train_evidence WHERE platform='linux'", [])
                    .unwrap();
            }
            "wrong input" => {
                fleet.db.lock().unwrap().execute("UPDATE train_evidence SET evidence_json=json_set(evidence_json,'$.passed[0].hash',?1) WHERE json_array_length(evidence_json,'$.passed')>0", ["f".repeat(64)]).unwrap();
            }
            "extra commit" => fleet.history(BASE, FIX, &[CUT, "aaaa999", "dddd003", FIX]),
            _ => {
                fleet
                    .db
                    .lock()
                    .unwrap()
                    .execute("DELETE FROM train_dispositions", [])
                    .unwrap();
            }
        }
        assert!(
            fleet
                .local()
                .verify_selected(&fleet.linux, &selected)
                .is_err(),
            "{fault}"
        );
        assert_eq!(fleet.active().phase, Phase::Promoting);
        assert_eq!(fleet.world.git.pushes().len(), 2);
    }
}

#[test]
fn a_new_verifier_recovers_both_publications_even_after_another_landing() {
    let fleet = repaired();
    let promote = fleet.interrupted(Operation::Promote, BASE, FIX);
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.world.git.pushes().len(), 2);
    fleet.world.git.set_tip("master", promote.target);
    fleet.merge(COPY, JOIN);
    fleet.world.clock.advance(3600.);
    assert_eq!(
        fleet.peer().round(&fleet.windows, 0).unwrap().unwrap().1,
        TipOutcome::Verified
    );
    assert_eq!(fleet.active().phase, Phase::Reconciling);
    fleet.interrupted(Operation::Reconcile, COPY, JOIN);
    fleet.land(LATER, false);
    fleet.history(FIX, LATER, &[COPY, JOIN, LATER]);
    fleet.history(COPY, LATER, &[JOIN, LATER]);
    fleet.world.clock.advance(3600.);
    assert_eq!(
        fleet.peer().round(&fleet.windows, 0).unwrap().unwrap().1,
        TipOutcome::Recovered
    );
    fleet.complete();
    assert_eq!(fleet.world.git.pushes().len(), 2);
    assert!(
        fleet
            .world
            .work
            .gated
            .lock()
            .unwrap()
            .iter()
            .all(|c| *c == commit(COPY))
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(LATER));
    fleet.world.clock.advance(6. * 3600.);
    fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let next = fleet.active();
    assert_eq!(next.cut, commit(LATER));
    let groups = journal::groups(&fleet.db.lock().unwrap(), next.pin.train).unwrap();
    assert_eq!(
        groups.iter().map(|g| g.receipt.clone()).collect::<Vec<_>>(),
        [commit(COPY), commit(LATER)]
    );
}

#[test]
fn a_moved_first_parent_requires_a_new_gate_and_fences_the_previous_writer() {
    let fleet = repaired();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    fleet.merge(COPY, JOIN);
    let old = fleet.interrupted(Operation::Reconcile, COPY, JOIN);
    fleet.land(LATER, false);
    fleet.history(FIX, LATER, &[COPY, LATER]);
    fleet.merge(LATER, FRESH);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().phase, Phase::Reconciling);
    assert!(
        train::send(
            &fleet.linux,
            Action::Observed {
                effect: old.id(),
                lease: old.lease.clone(),
                remote: Some(commit(JOIN))
            }
        )
        .is_err()
    );
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    let entry = journal::effect(&fleet.db.lock().unwrap(), &old.id())
        .unwrap()
        .unwrap();
    assert_eq!(entry.races[0].0, old);
    assert_eq!(entry.intent.expected_ref, Some(commit(LATER)));
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(FRESH));
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(FRESH)]
    );
}

#[test]
fn a_gate_conflict_keeps_master_and_assigns_one_owner_until_a_fresh_gate_passes() {
    let fleet = repaired();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    fleet.merge(COPY, JOIN);
    *fleet.world.work.gate_fails.lock().unwrap() = true;
    fleet.world.clock.advance(7. * 3600.);
    for _ in 0..2 {
        assert!(matches!(fleet.recover(), TipOutcome::Waiting { .. }));
        assert_eq!(fleet.active().phase, Phase::Reconciling);
        assert!(fleet.active().blocked.is_some());
        assert_eq!(fleet.world.master(), commit(FIX));
        assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(COPY));
    }
    let owners: i64 = fleet.db.lock().unwrap().query_row(
        "SELECT count(*) FROM tickets WHERE priority=0 AND status='open' AND title LIKE 'Repair staging%'", [], |r| r.get(0)).unwrap();
    assert_eq!(owners, 1);
    *fleet.world.work.gate_fails.lock().unwrap() = false;
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(JOIN));
}

/// On December 23 landings moved `staging` during every gate of train 32's join, which began
/// again each time.
#[test]
fn a_join_that_loses_its_race_ends_its_gate_and_finishes_while_it_holds_the_lease() {
    use crate::steps::{Kind, Steps, Work};
    let fleet = repaired();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    fleet.merge(COPY, JOIN);
    fleet.merge(LATER, FRESH);
    fleet.history(FIX, LATER, &[COPY, LATER]);
    let git = fleet.world.git.clone();
    fleet.hold_the_gate_after(move || git.set_tip("staging", commit(LATER)));
    let steps = Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(Kind::Verb(ROUND_VERB.into()), Work::default());
    let _entered = activity.enter();
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert!(!activity.stop_requested());
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(FRESH));
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit(JOIN), commit(FRESH)]
    );
}

#[test]
fn a_join_waits_ahead_of_the_landings_queued_for_the_staging_lease() {
    use ignite_core::protocol::tickets::{LeaseOp, LeaseReply};
    use ignite_core::traits::Clock as _;
    use ignite_store::hub::leases;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mut fleet = repaired();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    fleet.merge(COPY, JOIN);
    let ask = |db: &std::sync::Mutex<rusqlite::Connection>, holder: &str, now| {
        let op = LeaseOp::Acquire {
            holder: holder.into(),
            ttl_s: 30,
            payload: None,
            no_queue: false,
            lost: Some(5),
        };
        leases::apply(&mut db.lock().unwrap(), "staging", &op, "m-9", now).unwrap()
    };
    let now = fleet.world.clock.now();
    assert!(matches!(
        ask(&fleet.db, "landing", now),
        LeaseReply::Held(_)
    ));
    assert!(matches!(ask(&fleet.db, "queued", now), LeaseReply::Busy(_)));
    let (calls, clock, db) = (
        AtomicUsize::new(0),
        fleet.world.clock.clone(),
        fleet.db.clone(),
    );
    fleet.linux.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(fleet.linux.machine.clone())
            .refusing(move |method| {
                // The landing's lease ends before the join asks again, and the queued landing,
                // which has lost five passes, asks first.
                if method == "lease" && calls.fetch_add(1, Ordering::SeqCst) == 1 {
                    clock.advance(31.);
                    assert!(matches!(
                        ask(&db, "queued", clock.now()),
                        LeaseReply::Busy(_)
                    ));
                }
                None
            }),
    );
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(JOIN));
}

/// A train that has shipped its repair [`FIX`], while the ticket that adapts the repair to
/// staging is still open. Staging is not joined yet.
pub(super) fn awaiting_adaptation() -> (Fleet, TicketId) {
    let fleet = propagation::queued();
    fleet.history(BASE, FIX, &[CUT, "dddd003", FIX]);
    let owner = fleet.ship_without_adaptation();
    (fleet, owner)
}

impl Fleet {
    /// Ships the repair [`FIX`] after its staging copy failed the gate. Returns the ticket that
    /// adapts it.
    fn ship_without_adaptation(&self) -> TicketId {
        propagation::replay(self, CUT, COPY);
        *self.world.work.gate_fails.lock().unwrap() = true;
        assert_eq!(self.copy(), TipOutcome::Recovered);
        let repair = self
            .decisions()
            .into_iter()
            .find(|d| d.source == commit(FIX));
        let BranchDisposition::Adaptation(owner) = repair.unwrap().staging else {
            panic!()
        };
        *self.world.work.gate_fails.lock().unwrap() = false;
        self.seal();
        assert_eq!(self.recover(), TipOutcome::Verified);
        self.merge(CUT, JOIN);
        self.history(FIX, CUT, &[]);
        assert_eq!(self.active().phase, Phase::Reconciling);
        owner
    }

    fn join_steps(&self) -> Vec<JoinStepEntry> {
        let db = self.db.lock().unwrap();
        let record = journal::record(&db, TrainId(1)).unwrap().unwrap();
        journal::join_steps::entries(&db, &record).unwrap()
    }
}

/// Trains 54 and 56 (December 28, 2026) each removed a landing and shipped a repair whose
/// staging adaptation was open. Their joins waited 20 minutes for it, and no train could be cut.
#[test]
fn a_join_with_a_removed_landing_and_an_open_adaptation_starts_at_once_and_records_its_steps() {
    const UNDO: &str = "eeee009";
    const GATE: f64 = 90.;
    let fleet = Fleet::new();
    fleet.broken(&commit(CUT));
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
    assert_eq!(
        fleet.decisions()[0].train,
        BranchDisposition::Removed(commit(UNDO))
    );
    let failing = check("b", 'b');
    let head = commit(UNDO);
    fleet.world.work.set_checks(&head, vec![failing.clone()]);
    fleet
        .world
        .work
        .set_outcome(&head, &failing.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let observation = propagation::repair(&fleet);
    train::send(&fleet.linux, observation).unwrap();
    fleet.history(BASE, FIX, &[CUT, UNDO, "dddd003", FIX]);
    let owner = fleet.ship_without_adaptation();
    let shipped = fleet.world.clock.now();
    let clock = fleet.world.clock.clone();
    *fleet.world.work.during_gate.lock().unwrap() = Some(Box::new(move || clock.advance(GATE)));

    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(JOIN));
    // The next train still owes the adaptation, and the removed landing stays excluded.
    let decisions = {
        let db = fleet.db.lock().unwrap();
        journal::dispositions(&db, TrainId(1)).unwrap()
    };
    assert!(
        decisions
            .iter()
            .any(|d| d.staging == BranchDisposition::Adaptation(owner.clone()))
    );
    let steps = fleet.join_steps();
    assert_eq!(
        steps
            .iter()
            .map(|s| (s.step, s.ended_at.unwrap().seconds_since(s.at)))
            .collect::<Vec<_>>(),
        [
            (JoinStep::Tree, 0.),
            (JoinStep::Gate, GATE),
            (JoinStep::Lease, 0.),
            (JoinStep::Push, 0.),
        ]
    );
    assert_eq!(steps[0].at, shipped);
    let took = steps[3].ended_at.unwrap().seconds_since(shipped);
    assert!(took < 5. * 60., "{took}");
}

/// The hub polls many times while a closed adaptation has no landing, and records the wait once.
#[test]
fn a_join_held_by_a_closed_adaptation_says_so() {
    let (fleet, owner) = awaiting_adaptation();
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "UPDATE tickets SET status='closed' WHERE id=?1",
            [owner.as_str()],
        )
        .unwrap();
    for _ in 0..3 {
        let offered = fleet.local().next_candidate(&fleet.linux).unwrap();
        assert!(offered.is_none());
    }
    let [step] = fleet.join_steps()[..] else {
        panic!()
    };
    assert_eq!((step.step, step.ended_at), (JoinStep::Adaptation, None));
}

#[test]
fn an_adaptation_that_lands_before_the_join_is_part_of_it() {
    let (fleet, owner) = awaiting_adaptation();
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "UPDATE tickets SET status='closed' WHERE id=?1",
            [owner.as_str()],
        )
        .unwrap();
    assert!(
        fleet
            .local()
            .next_candidate(&fleet.linux)
            .unwrap()
            .is_none()
    );
    fleet.land(LATER, false);
    fleet.history(FIX, LATER, &[LATER]);
    fleet.merge(LATER, FRESH);
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "UPDATE tickets SET landed_at=?1,landed=?2 WHERE id=?3",
            rusqlite::params![
                NOW.to_string(),
                serde_json::json!({"commits":[LATER],"files":[],"note":""}).to_string(),
                owner.as_str()
            ],
        )
        .unwrap();
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(FRESH));
}

/// Another ticket landed a two-commit fix. The hub records the landing before
/// the verifier reports the receipt in the history since promotion.
fn other_landing(fleet: &Fleet) {
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,
           landed_at,landed) VALUES ('OTHER','Fix','closed','a','agent','b',1,?2,?1)",
            rusqlite::params![
                serde_json::json!({"commits":[COPY,LATER],"files":[],"note":""}).to_string(),
                NOW.to_string(),
            ],
        )
        .unwrap();
}

fn confirm_adaptation(fleet: &Fleet) {
    fleet.history(FIX, LATER, &[COPY, LATER]);
    fleet.merge(LATER, FRESH);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(FRESH));
}

#[test]
fn closing_an_adaptation_requires_a_staging_landing_and_reconciliation_checks_its_receipt() {
    use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit};
    use ignite_store::hub::batch;

    let (fleet, owner) = awaiting_adaptation();
    let close = || {
        batch::apply(
            &mut fleet.db.lock().unwrap(),
            &BatchRequest {
                ops: vec![Edit::Close {
                    id: owner.to_string(),
                    reason: "already on staging".into(),
                    include_ready: false,
                }],
                ..Default::default()
            },
            "agent",
            "m-1",
            NOW,
        )
    };
    let id = owner.as_str();
    assert!(close().is_err());
    let refusal = fleet.close(id, None).unwrap_err().to_string();
    assert!(refusal.contains("--replaced-by"), "{refusal}");
    assert!(fleet.close(id, Some("abcd999")).is_err());
    other_landing(&fleet);
    assert!(fleet.close(id, Some(COPY)).is_err());
    candidate_round::accept(&fleet.db.lock().unwrap(), &commit(LATER), NOW, false).unwrap();
    fleet.close(id, Some(&COPY[..6])).unwrap();
    assert!(matches!(close().unwrap(), batch::BatchOutcome::Applied(_)));
    assert!(
        fleet
            .local()
            .next_candidate(&fleet.linux)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        fleet.decisions()[0].staging,
        BranchDisposition::Adaptation(owner)
    );
    fleet.land(LATER, false);
    confirm_adaptation(&fleet);
}

#[test]
fn a_reconciling_train_can_recover_an_adaptation_closed_without_landing() {
    use ignite_core::tipround::shared::train::Remedy;

    let (fleet, owner) = awaiting_adaptation();
    other_landing(&fleet);
    fleet.land(LATER, false);
    let nominate = |source: &str, owner: &TicketId| {
        train::send(
            &fleet.linux,
            Action::Remedy {
                pin: fleet.active().pin,
                remedy: Remedy::Nominate {
                    source: commit(source),
                    receipt: commit(LATER),
                    owner: owner.clone(),
                },
                reason: "another ticket landed the same repair".into(),
            },
        )
    };
    assert!(nominate(FIX, &owner).is_err());
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "UPDATE tickets SET status='closed' WHERE id=?1",
            [owner.as_str()],
        )
        .unwrap();
    assert!(nominate(CUT, &owner).is_err());
    assert!(nominate(FIX, &ticket("OTHER")).is_err());
    nominate(FIX, &owner).unwrap();
    confirm_adaptation(&fleet);
}

#[test]
fn an_expired_staging_lease_cannot_authorize_a_checked_merge() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mut fleet = repaired();
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    fleet.merge(COPY, JOIN);
    let calls = AtomicUsize::new(0);
    fleet.linux.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(fleet.linux.machine.clone())
            .refusing(move |method| {
                (method == "lease" && calls.fetch_add(1, Ordering::SeqCst) == 1)
                    .then(|| ignite_core::traits::Error::Conflict("expired".into()))
            }),
    );
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(COPY));
    assert_eq!(fleet.world.master(), commit(FIX));
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Reconciling);
    assert!(
        journal::unfinished(&fleet.db.lock().unwrap(), record.pin.train)
            .unwrap()
            .is_none()
    );
}

impl Fleet {
    fn disable(&self) -> Context {
        let mut restarted = self.linux.clone();
        let staging = self.world.git.tip("staging").unwrap();
        let text = CONFIG.replace("[machine.local]", "[machine.local]\nos = 'linux'");
        self.world.git.set_file(&staging, "ignite.toml", &text);
        let disabled = ignite_core::config::Config::parse("ignite.toml", &text).unwrap();
        candidate_round::publish(&self.db.lock().unwrap(), &Policy::from_config(&disabled))
            .unwrap();
        restarted.config = disabled;
        crate::manifests::refresh_verifier_policy(&mut restarted);
        restarted
    }
}

#[test]
fn rollback_recovers_a_shipment_before_the_legacy_verifier_can_start() {
    let fleet = repaired();
    let promote = fleet.interrupted(Operation::Promote, BASE, FIX);
    fleet.world.git.set_tip("master", promote.target);
    fleet.merge(COPY, JOIN);
    let ctx = fleet.disable();
    assert_eq!(ctx.config.repository.train.as_deref(), Some(REF));
    assert_eq!(
        fleet.local().round(&ctx, 0).unwrap().unwrap().1,
        TipOutcome::Verified
    );
    assert_eq!(fleet.active().phase, Phase::Reconciling);
    assert_eq!(
        fleet.local().round(&ctx, 0).unwrap().unwrap().1,
        TipOutcome::Recovered
    );
    fleet.complete();
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(JOIN));
    assert_eq!(fleet.world.master(), commit(FIX));
    assert_eq!(fleet.world.git.pushes().len(), 3);
    assert!(fleet.disable().config.effective_train().is_none());
    assert!(!candidate_round::train_enabled(&fleet.db.lock().unwrap()).unwrap());
    assert!(
        train::send(
            &ctx,
            Action::Claim {
                pin: promote.lease.pin,
                operation: Operation::Promote
            }
        )
        .is_err()
    );
}

#[test]
fn rollback_preserves_an_unshipped_repair_and_requires_its_staging_copy() {
    let (fleet, stale) = propagation::interrupted();
    let id = fleet.active().pin.train;
    let ctx = fleet.disable();
    assert!(train::send(&fleet.linux, stale).is_err());
    assert!(fleet.local().next_candidate(&ctx).unwrap().is_none());
    assert_eq!(fleet.active().pin.head, commit(FIX));
    assert_eq!(fleet.decisions()[0].staging, BranchDisposition::Pending);
    propagation::replay(&fleet, CUT, COPY);
    assert_eq!(
        fleet.local().round(&ctx, 0).unwrap().unwrap().1,
        TipOutcome::Recovered
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(COPY));
    assert_eq!(
        fleet.decisions()[0].staging,
        BranchDisposition::Applied(commit(COPY))
    );
    fleet.history(BASE, COPY, &[CUT]);
    assert!(fleet.local().next_candidate(&ctx).unwrap().is_none());
    assert_eq!(fleet.active().pin.train, id);
    fleet.history(BASE, COPY, &[CUT, COPY]);
    assert!(fleet.local().next_candidate(&ctx).unwrap().is_none());
    assert!(fleet.disable().config.effective_train().is_none());
    let db = fleet.db.lock().unwrap();
    assert!(journal::status(&db).unwrap().active.is_none());
    assert!(journal::delivery_history(&db).unwrap().shipments.is_empty());
    assert_eq!(
        journal::dispositions(&db, id).unwrap()[0].source,
        commit(FIX)
    );
    assert_eq!(fleet.world.master(), commit(BASE));
}

#[test]
fn a_continuous_verifier_cannot_push_while_a_train_owns_promotion() {
    let fleet = Fleet::new();
    let mut legacy = fleet.linux.clone();
    legacy.config.train.enabled = false;
    legacy.config.candidate.enabled = false;
    legacy.config.repository.train = None;
    let mut verifier = fleet.local();
    assert!(
        verifier
            .move_master(
                &legacy,
                &commit(CUT),
                vec![],
                promotion::Listings::default(),
                None,
                &[]
            )
            .is_err()
    );
    assert!(fleet.world.git.pushes().is_empty());
}
