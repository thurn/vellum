//! The original worker and the two verifiers share only the remote and hub.
use super::*;
use crate::tip::candidate::Selected;
use ignite_core::protocol::emergency::{EmergencyHeard, HeardFrom};
use ignite_core::protocol::tickets::Status;
use ignite_core::tipround::shared::train::{Append, BranchDisposition as Branch};
use ignite_core::traits::Rebase;
use ignite_store::hub::tickets;
use serde_json::json;

const FIX: &str = "eeee004";
const COPY: &str = "ffff005";
const LATER: &str = "cccc006";

pub(super) fn interrupted() -> (Fleet, Action) {
    let fleet = Fleet::new();
    fleet.broken(&commit(CUT));
    let observation = repair(&fleet);
    (fleet, observation)
}

/// Pushes the repair [`FIX`] onto the failed train's head. Returns the report of that push,
/// which is not sent yet.
pub(super) fn repair(fleet: &Fleet) -> Action {
    let pin = fleet.active().pin;
    let head = pin.head.clone();
    let (ticket, target) = {
        let mut db = fleet.db.lock().unwrap();
        ignite_hub::upkeep::Upkeep::new(None)
            .unwrap()
            .pass(&mut db, NOW)
            .unwrap();
        let (id, _) = journal::repairs::owners(&db, pin.train)
            .unwrap()
            .into_iter()
            .find(|(_, r)| r.cause == journal::repairs::Cause::Unattributed)
            .unwrap();
        db.execute("UPDATE tickets SET status='in_progress',machine='m-1',session='cli-codex-01234567',tree='tree-01' WHERE id=?1", [id.as_str()]).unwrap();
        let journal::repairs::Target::Active(target) = journal::repairs::target(&db, &id).unwrap()
        else {
            panic!()
        };
        (id, target)
    };
    let repair = Append {
        ticket,
        target,
        session: "cli-codex-01234567".parse().unwrap(),
        tree: "tree-01".parse().unwrap(),
        reference: REF.into(),
        work: LandedWork {
            commits: vec![commit("dddd003"), commit(FIX)],
            files: vec!["src/a".into()],
            emergency_heard: Some(EmergencyHeard {
                at: NOW,
                from: HeardFrom::Hub,
                emergency: None,
            }),
            ..Default::default()
        },
        touched_families: None,
    };
    let (_, grant) = train::send(&fleet.linux, Action::Append(Box::new(repair))).unwrap();
    assert!(grant.push_authorized);
    fleet.world.git.set_tip(REF, commit(FIX));
    fleet.world.git.set_changed(&head, &commit(FIX), &["src/a"]);
    Action::Observed {
        lease: grant.lease.unwrap(),
        effect: grant.effect.unwrap().intent.id(),
        remote: Some(commit(FIX)),
    }
}

pub(super) fn queued() -> Fleet {
    let (fleet, observation) = interrupted();
    train::send(&fleet.linux, observation).unwrap();
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    fleet
}

pub(super) fn replay(fleet: &Fleet, base: &str, target: &str) {
    fleet.world.git.set_replay_selected(
        &commit(base),
        &[commit("dddd003"), commit(FIX)],
        Rebase::Clean {
            onto: commit(base),
            head: commit(target),
            landed_since: 0,
        },
    );
}

impl Fleet {
    /// The staging copy of the repair, which a machine takes once it has nothing to verify.
    fn copying(&self) -> Selected {
        Selected::train(self.active().pin, Some(Operation::Propagate(commit(FIX))))
    }

    /// Runs the staging copy on Linux as a machine with nothing to verify would.
    pub(super) fn copy(&self) -> TipOutcome {
        self.local()
            .verify_selected(&self.linux, &self.copying())
            .unwrap()
    }

    /// Runs the staging copy on Linux in a round whose commands can be stopped.
    /// Its verifier keeps its memory in the database at `memory`.
    pub(super) fn copy_in_a_round(&self, memory: &std::path::Path) -> TipOutcome {
        use crate::steps::{Kind, Steps, Work};
        let steps = Steps::new(self.world.clock.clone());
        let activity = steps.begin(Kind::Verb(ROUND_VERB.into()), Work::default());
        let _entered = activity.enter();
        let mut verifier = self
            .local()
            .with_memory(ignite_store::local::open(memory).unwrap());
        verifier.renew_every = std::time::Duration::from_millis(1);
        let outcome = verifier
            .verify_selected(&self.linux, &self.copying())
            .unwrap();
        assert!(!activity.stop_requested(), "the round answers for itself");
        outcome
    }

    /// Runs `event` while the next gate works, and holds that gate until its commands are
    /// stopped. The long timeout only ends a test whose gate nobody stops.
    pub(super) fn hold_the_gate_after(&self, event: impl FnOnce() + Send + 'static) {
        *self.world.work.during_gate.lock().unwrap() = Some(Box::new(move || {
            event();
            let gate = crate::steps::current().unwrap();
            assert!(
                gate.wait_stop_requested(std::time::Duration::from_secs(60)),
                "nothing ended the gate"
            );
        }));
    }
}

fn authorized(fleet: &Fleet) -> Mutation {
    let op = Operation::Propagate(commit(FIX));
    let (_, grant) = train::send(
        &fleet.linux,
        Action::Claim {
            pin: fleet.active().pin,
            operation: op.clone(),
        },
    )
    .unwrap();
    let mutation = Mutation {
        lease: grant.lease.unwrap(),
        operation: op,
        expected_ref: Some(commit(CUT)),
        target: commit(COPY),
    };
    assert!(train::send(&fleet.linux, Action::Intent(mutation.clone())).is_err());
    let action = Action::Forward {
        mutation: mutation.clone(),
        passes: vec![],
        displaced_catches: vec![name("unit:witness")],
    };
    assert!(
        train::send(&fleet.linux, action.clone())
            .unwrap()
            .1
            .push_authorized
    );
    assert!(!train::send(&fleet.linux, action).unwrap().1.push_authorized);
    mutation
}

/// A peer cannot take another host's staging replay, but the replay leaves the train ref alone,
/// so the peer verifies the train head meanwhile instead of waiting for the lease to expire.
#[test]
fn a_peer_verifies_the_head_while_another_host_replays_onto_staging() {
    let fleet = queued();
    let operation = Operation::Propagate(commit(FIX));
    let claim = Action::Claim {
        pin: fleet.active().pin,
        operation,
    };
    let (_, grant) = train::send(&fleet.linux, claim.clone()).unwrap();
    let lease = grant.lease.unwrap();
    let verify = fleet
        .peer()
        .next_candidate(&fleet.windows)
        .unwrap()
        .unwrap();
    assert_eq!(verify.commit, commit(FIX));
    assert_eq!(verify.pin, Some(fleet.active().pin));
    assert_eq!(verify.recovery, None);
    assert!(train::send(&fleet.windows, claim).is_err());
    // The replaying host has no verdict on the head either, so its next round verifies too.
    let retry = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(retry.verified_pin(), Some(&fleet.active().pin));

    fleet.world.clock.set(lease.expires_at);
    replay(&fleet, CUT, COPY);
    let outcome = fleet
        .peer()
        .verify_selected(&fleet.windows, &fleet.copying())
        .unwrap();
    assert_eq!(outcome, TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(COPY)));
}

#[test]
fn staging_moves_during_the_gate_and_only_the_fresh_replay_lands() {
    let fleet = queued();
    replay(&fleet, CUT, COPY);
    replay(&fleet, LATER, "aaaa007");
    let git = fleet.world.git.clone();
    *fleet.world.work.during_gate.lock().unwrap() =
        Some(Box::new(move || git.set_tip("staging", commit(LATER))));
    assert_eq!(fleet.copy(), TipOutcome::Recovered);
    assert_eq!(
        *fleet.world.work.gated.lock().unwrap(),
        [commit(COPY), commit("aaaa007")]
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit("aaaa007"));
    assert_eq!(
        fleet.decisions()[0].staging,
        Branch::Applied(commit("aaaa007"))
    );
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(FIX));
    assert_eq!(fleet.world.git.pushes().len(), 2);
}

/// On December 24 the copy of a repair of train 35 ran its whole gate again under the lease, and
/// no landing finished for 15 minutes.
#[test]
fn under_the_lease_a_copy_runs_only_the_checks_that_later_commits_affect() {
    let fleet = queued();
    replay(&fleet, CUT, COPY);
    replay(&fleet, LATER, "aaaa007");
    let (git, work) = (fleet.world.git.clone(), &fleet.world.work);
    let (a, b) = (check("a", 'c'), check("b", 'd'));
    for copy in [COPY, "aaaa007"] {
        work.set_checks(&commit(copy), vec![a.clone(), b.clone()]);
    }
    git.set_changed(&commit(CUT), &commit(COPY), &["src/a"]);
    git.set_changed(&commit(LATER), &commit("aaaa007"), &["src/a"]);
    git.set_changed(&commit(COPY), &commit("aaaa007"), &["src/b"]);
    *work.during_gate.lock().unwrap() =
        Some(Box::new(move || git.set_tip("staging", commit(LATER))));

    assert_eq!(fleet.copy(), TipOutcome::Recovered);

    assert_eq!(
        *work.copy_judged.lock().unwrap(),
        [vec![a.check, b.check.clone()], vec![b.check]]
    );
    assert_eq!(
        fleet.decisions()[0].staging,
        Branch::Applied(commit("aaaa007"))
    );
}

#[test]
fn a_lost_push_reply_and_duplicate_observation_record_one_receipt() {
    let fleet = queued();
    let m = authorized(&fleet);
    fleet
        .world
        .git
        .push_expected(&fleet.linux.repo, &m.target, "staging", &commit(CUT))
        .unwrap();
    fleet.land(LATER, false);
    fleet.world.clock.advance(3600.);
    let (_, result) = fleet.peer().round(&fleet.windows, 0).unwrap().unwrap();
    assert_eq!(result, TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(COPY)));
    assert!(
        train::send(
            &fleet.linux,
            Action::Observed {
                lease: m.lease.clone(),
                effect: m.id(),
                remote: Some(commit(COPY)),
            }
        )
        .is_err()
    );
    assert_eq!(fleet.world.git.pushes().len(), 2);
    assert!(fleet.world.work.gated.lock().unwrap().is_empty());
    let db = fleet.db.lock().unwrap();
    let catches: String = db
        .query_row(
            "SELECT displaced_catches FROM candidate_receipts WHERE commit_sha=?1",
            [COPY],
            |r| r.get(0),
        )
        .unwrap();
    assert!(catches.contains("unit:witness"));
}

#[test]
fn a_race_after_intent_fences_the_old_writer_and_requeues_the_range() {
    let fleet = queued();
    let old = authorized(&fleet);
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    fleet.land(LATER, false);
    fleet
        .world
        .git
        .set_not_ancestor(&commit(COPY), &commit(LATER));
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    replay(&fleet, LATER, "aaaa007");
    assert_eq!(fleet.copy(), TipOutcome::Recovered);
    let entry = journal::effect(&fleet.db.lock().unwrap(), &old.id())
        .unwrap()
        .unwrap();
    assert_eq!(entry.races[0].0, old);
    assert_eq!(entry.intent.target, commit("aaaa007"));
    assert_eq!(fleet.world.git.pushes().len(), 2);
}

#[test]
fn an_empty_replay_requires_fresh_covering_passes() {
    for passes in [true, false] {
        let fleet = queued();
        fleet.land(LATER, false);
        replay(&fleet, LATER, LATER);
        let mut broad = check("broad", 'b');
        broad.inputs = vec![".".into()].into();
        let check = check("a", 'c');
        fleet
            .world
            .work
            .set_checks(&commit(LATER), vec![broad.clone(), check.clone()]);
        if !passes {
            fleet
                .world
                .work
                .set_outcome(&commit(LATER), &check.check, Outcome::Fail);
        }
        assert_eq!(fleet.copy(), TipOutcome::Recovered);
        let d = fleet.decisions().remove(0);
        if passes {
            assert_eq!(d.staging, Branch::Equivalent(commit(LATER)));
            assert_eq!(d.evidence, [check.key, broad.key]);
        } else {
            assert!(matches!(d.staging, Branch::Adaptation(_)));
        }
        assert_eq!(fleet.world.git.pushes().len(), 1);
    }
}

/// Train 35's repair conflicted with another fix of the same tests that had landed on `staging`,
/// and a worker closed its adaptation with nothing changed.
#[test]
fn a_conflicting_repair_is_adapted_only_for_what_staging_lacks() {
    for (passes, has_file) in [(true, true), (false, true), (true, false)] {
        let fleet = queued();
        fleet.land(LATER, false);
        let git = &fleet.world.git;
        git.set_replay_selected(
            &commit(LATER),
            &[commit("dddd003"), commit(FIX)],
            Rebase::Conflict {
                files: vec!["src/a".into()],
            },
        );
        git.set_file(&commit(FIX), "src/a", "fixed");
        if has_file {
            git.set_file(&commit(LATER), "src/a", "fixed another way");
        }
        let check = check("a", 'c');
        let work = &fleet.world.work;
        work.set_checks(&commit(LATER), vec![check.clone()]);
        if !passes {
            work.set_outcome(&commit(LATER), &check.check, Outcome::Fail);
        }

        assert_eq!(fleet.copy(), TipOutcome::Recovered);

        let decision = fleet.decisions().remove(0);
        // Nothing was gated or pushed, so no landing waited for this.
        assert!(work.gated.lock().unwrap().is_empty());
        assert_eq!(git.pushes().len(), 1);
        if passes && has_file {
            assert_eq!(decision.staging, Branch::Equivalent(commit(LATER)));
            assert_eq!(decision.evidence, [check.key]);
            continue;
        }
        let Branch::Adaptation(owner) = decision.staging else {
            panic!("{:?}", decision.staging);
        };
        let db = fleet.db.lock().unwrap();
        let body = tickets::load(&db, owner.as_str()).unwrap().unwrap().body;
        let lacks = if has_file {
            format!("do not pass on staging at {LATER}: {}", check.check)
        } else {
            "Staging does not have src/a".to_owned()
        };
        assert!(body.contains(&lacks), "{body}");
    }
}

#[test]
fn conflict_or_gate_failure_gets_one_staging_owner_and_the_train_can_ship() {
    for conflict in [true, false] {
        let fleet = queued();
        if conflict {
            fleet.world.git.set_replay_selected(
                &commit(CUT),
                &[commit("dddd003"), commit(FIX)],
                Rebase::Conflict {
                    files: vec!["src/a".into()],
                },
            );
        } else {
            replay(&fleet, CUT, COPY);
            *fleet.world.work.gate_fails.lock().unwrap() = true;
        }
        let selected = fleet.copying();
        assert_eq!(fleet.copy(), TipOutcome::Recovered);
        assert!(
            fleet
                .local()
                .verify_selected(&fleet.linux, &selected)
                .is_err()
        );
        let Branch::Adaptation(owner) = fleet.decisions().remove(0).staging else {
            panic!()
        };
        {
            let db = fleet.db.lock().unwrap();
            let t = tickets::load(&db, owner.as_str()).unwrap().unwrap();
            assert_eq!(t.priority, 0);
            assert_eq!(t.status, Status::Open);
            // The adaptation's gate covers the conflicted files. After a failed gate there are
            // none to name, and the adaptation passes the ordinary gate.
            let conflicts = if conflict {
                json!(["src/a"])
            } else {
                json!(null)
            };
            assert_eq!(t.metadata["train_adaptation"]["conflicts"], conflicts);
            // The author's machine is a preference that dispatch weighs, never a pin.
            assert!(t.fallback && !t.labels.iter().any(|label| label.starts_with("machine:")));
            assert_eq!(t.allocation, Some(1000));
            assert_eq!(
                t.metadata["culprit_affinity"]["machine_label"],
                "machine:local"
            );
            assert_eq!(t.metadata["culprit_affinity"]["added_label"], false);
            assert_eq!(
                t.metadata["culprit_affinity"]["landing"]["provider"],
                "codex"
            );
            assert!(
                t.body.contains("cli-codex-01234567")
                    && t.body.contains(FIX)
                    && t.body.contains("src/a")
            );
            assert_eq!(
                journal::repairs::target(&db, &owner).unwrap(),
                journal::repairs::Target::Ordinary
            );
        }
        let mut fixed = check("a", 'f');
        fixed.kind = TipCheckKind::Build;
        fleet.world.work.set_checks(&commit(FIX), vec![fixed]);
        assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
        fleet.peer().verify(&fleet.windows, &commit(FIX)).unwrap();
        assert_eq!(fleet.active().phase, Phase::Promoting);
        assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
    }
}

#[test]
fn only_an_automatic_landings_freeze_admits_the_staging_copy() {
    use ignite_core::protocol::emergency::{Emergency, EmergencyScope};
    use ignite_store::hub::emergency;

    let fleet = queued();
    replay(&fleet, CUT, COPY);
    let mut stop = Emergency {
        ticket: ticket("TSTOP"),
        session: "local_a".parse().unwrap(),
        machine: fleet.linux.machine.clone(),
        declared_at: NOW,
        renewed_at: NOW,
        scope: EmergencyScope::Landings,
        allowed: vec![],
        until_master_holds: None,
    };
    emergency::impose(&fleet.db.lock().unwrap(), &stop).unwrap();
    assert!(
        fleet
            .local()
            .verify_selected(&fleet.linux, &fleet.copying())
            .is_err()
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);

    stop.until_master_holds = Some(NOW);
    emergency::impose(&fleet.db.lock().unwrap(), &stop).unwrap();
    assert_eq!(fleet.copy(), TipOutcome::Recovered);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(COPY));
    assert_eq!(
        emergency::in_force(&fleet.db.lock().unwrap(), NOW).unwrap(),
        Some(stop)
    );
}

#[test]
fn verification_finishing_before_propagation_waits_then_promotes() {
    #[derive(Clone, Copy)]
    enum OutcomeKind {
        Applied,
        Equivalent,
        Adaptation,
    }
    for kind in [
        OutcomeKind::Applied,
        OutcomeKind::Equivalent,
        OutcomeKind::Adaptation,
    ] {
        let fleet = queued();
        let mut fixed = check("a", 'f');
        fixed.kind = TipCheckKind::Build;
        fleet
            .world
            .work
            .set_checks(&commit(FIX), vec![fixed.clone()]);

        // One host holds the staging replay lease while the other verifies the train head,
        // and then both verifiers finish before the replay settles.
        let op = Operation::Propagate(commit(FIX));
        train::send(
            &fleet.windows,
            Action::Claim {
                pin: fleet.active().pin,
                operation: op.clone(),
            },
        )
        .unwrap();
        fleet.local().verify(&fleet.linux, &commit(FIX)).unwrap();
        fleet
            .db
            .lock()
            .unwrap()
            .execute("DELETE FROM train_leases", [])
            .unwrap();

        train::send(
            &fleet.linux,
            Action::Claim {
                pin: fleet.active().pin,
                operation: op,
            },
        )
        .unwrap();
        // The last verifier's evidence must be accepted (not refused with a staging-repair
        // conflict) while the train stays in Verifying until propagation settles.
        fleet.peer().verify(&fleet.windows, &commit(FIX)).unwrap();
        assert_eq!(fleet.active().phase, Phase::Verifying);
        assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
        fleet
            .db
            .lock()
            .unwrap()
            .execute("DELETE FROM train_leases", [])
            .unwrap();

        match kind {
            OutcomeKind::Applied => {
                replay(&fleet, CUT, COPY);
                assert_eq!(fleet.recover(), TipOutcome::Recovered);
                assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(COPY)));
            }
            OutcomeKind::Equivalent => {
                fleet.land(LATER, false);
                replay(&fleet, LATER, LATER);
                fleet.world.work.set_checks(&commit(LATER), vec![fixed]);
                assert_eq!(fleet.recover(), TipOutcome::Recovered);
                assert_eq!(
                    fleet.decisions()[0].staging,
                    Branch::Equivalent(commit(LATER))
                );
            }
            OutcomeKind::Adaptation => {
                fleet.world.git.set_replay_selected(
                    &commit(CUT),
                    &[commit("dddd003"), commit(FIX)],
                    Rebase::Conflict {
                        files: vec!["src/a".into()],
                    },
                );
                assert_eq!(fleet.recover(), TipOutcome::Recovered);
                assert!(matches!(
                    fleet.decisions()[0].staging,
                    Branch::Adaptation(_)
                ));
            }
        }
        // Settling the last pending propagation advances the already-verified train straight
        // to Promoting without re-verifying.
        assert_eq!(fleet.active().phase, Phase::Promoting);
    }
}

/// On December 23 train 32 got no verdict on its repaired head for 24 minutes, because its only
/// verifier gated the repair's copies for `staging` first.
#[test]
fn a_repaired_train_gets_its_verdicts_before_the_staging_copy_is_gated() {
    let fleet = queued();
    replay(&fleet, CUT, COPY);
    let mut fixed = check("a", 'f');
    fixed.kind = TipCheckKind::Build;
    fleet.world.work.set_checks(&commit(FIX), vec![fixed]);

    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(fleet.world.work.gated.lock().unwrap().is_empty());
    let pin = fleet.active().pin;
    let evidence = journal::evidence(&fleet.db.lock().unwrap(), &pin).unwrap();
    assert_eq!(evidence[0].passed.len(), 1);

    // With its own checks done, the machine gates the copy while its peer still verifies.
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, Branch::Applied(commit(COPY)));
    assert_eq!(fleet.active().phase, Phase::Verifying);
    fleet.world.work.add_landing("COPY", &[COPY], &["src/a"]);
    fleet.peer().verify(&fleet.windows, &commit(FIX)).unwrap();
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

#[test]
fn a_verified_train_does_not_ship_before_its_repairs_copy_is_settled() {
    let fleet = queued();
    replay(&fleet, CUT, COPY);
    let mut fixed = check("a", 'f');
    fixed.kind = TipCheckKind::Build;
    fleet.world.work.set_checks(&commit(FIX), vec![fixed]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet.peer().verify(&fleet.windows, &commit(FIX)).unwrap();
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

#[test]
fn the_copys_gate_ends_when_the_train_needs_the_machine() {
    let fleet = queued();
    replay(&fleet, CUT, COPY);
    // Linux has no verdict on the head yet, as when a new repair lands during the gate.
    fleet.hold_the_gate_after(|| {});
    let memory = ignite_core::test_files::temp_dir().join("copy-yields.db");
    assert_eq!(
        fleet.copy_in_a_round(&memory),
        TipOutcome::Superseded { by: commit(FIX) }
    );
    assert_eq!(fleet.decisions()[0].staging, Branch::Pending);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
    let next = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(next.verified_pin(), Some(&fleet.active().pin));
}
