//! Drive the real selection, attribution, leases and journal through separate
//! verifier processes. Only the remote, the clock and the check runs are fake.

use super::*;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};
use ignite_core::traits::RevertOutcome;

const UNDO: &str = "eeee004";
const STAGED: &str = "ffff005";

impl Fleet {
    fn receipts(&self) {
        let conn = self.db.lock().unwrap();
        for landing in self.world.work.landings.lock().unwrap().iter() {
            conn.execute(
                "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed,acceptance_id)
                 VALUES (?1,'test','closed',?2,'agent',?2,1,?2,?3,?1)",
                rusqlite::params![landing.ticket.as_ref().unwrap().as_str(), NOW.to_string(),
                    serde_json::json!({"commits":landing.commits}).to_string()]
            ).unwrap();
        }
    }

    fn decisions(&self) -> Vec<Disposition> {
        let id = self.active().pin.train;
        journal::dispositions(&self.db.lock().unwrap(), id).unwrap()
    }

    fn recover(&self) -> TipOutcome {
        self.local().round(&self.linux, 0).unwrap().unwrap().1
    }

    fn clean(&self, target: &str) {
        self.world.git.script_revert(RevertOutcome::Clean {
            commit: commit(target),
        });
    }

    fn broken(&self, tip: &Commit) -> TipCheck {
        self.receipts();
        let mut policy = Policy::from_config(&self.linux.config);
        policy.builds.insert("unit".into());
        candidate_round::publish(&self.db.lock().unwrap(), &policy).unwrap();
        let mut build = check("a", 'a');
        build.kind = TipCheckKind::Build;
        let dependent = check("tests", 'b');
        let work = &self.world.work;
        work.set_checks(tip, vec![build.clone(), dependent.clone()]);
        work.set_outcome(tip, &dependent.check, Outcome::Incomplete);
        work.set_outcome(tip, &build.check, Outcome::Fail);
        assert!(matches!(self.recover(), TipOutcome::Failed { .. }));
        assert_eq!(self.active().phase, Phase::Repairing);
        assert_eq!(self.active().broken_build.as_ref(), Some(&build.key));
        build
    }
}

#[test]
fn a_broken_build_defers_immediately_and_staging_conflict_does_not_hold_reverification() {
    let fleet = Fleet::new();
    let build = fleet.broken(&commit(CUT));
    let before = fleet.active();
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let after = fleet.active();
    assert_eq!(after.pin.head, commit(UNDO));
    assert_eq!(after.pin.generation, before.pin.generation + 1);
    assert_eq!(after.defer_at, before.defer_at);
    assert_eq!(after.phase, Phase::Verifying);
    assert!(
        journal::evidence(&fleet.db.lock().unwrap(), &after.pin)
            .unwrap()
            .is_empty()
    );
    fleet.land("cccc002", false);
    let later = commit("cccc002");
    fleet.world.work.set_checks(&later, vec![build.clone()]);
    fleet
        .world
        .work
        .set_outcome(&later, &build.check, Outcome::Fail);
    fleet.world.git.script_revert(RevertOutcome::Conflict {
        files: vec!["src/a".into()],
    });
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), later);
    let decisions = fleet.decisions();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].train, BranchDisposition::Removed(commit(UNDO)));
    assert_eq!(decisions[0].staging, BranchDisposition::Retained);
    assert_eq!(decisions[0].evidence, [build.key]);
    assert_eq!(
        journal::exclusions(&fleet.db.lock().unwrap()).unwrap(),
        decisions
    );
    let groups = journal::groups(&fleet.db.lock().unwrap(), before.pin.train).unwrap();
    assert_eq!(groups[0].commits, [commit(CUT)]);
    assert_eq!(groups[0].tickets, [(ticket("tk.1"), Some("tk.1".into()))]);
    let mut fixed = check("a", 'f');
    fixed.kind = TipCheckKind::Build;
    fleet.world.work.set_checks(&after.pin.head, vec![fixed]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet
        .peer()
        .verify(&fleet.windows, &after.pin.head)
        .unwrap();
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert_eq!(fleet.world.git.pushes().len(), 2);
}

#[test]
fn attribution_and_retries_keep_the_first_deadline_and_stage_only_a_gated_undo() {
    for reject in [true, false] {
        let fleet = Fleet::new();
        fleet.receipts();
        let check = check("a", 'a');
        let tip = commit(CUT);
        let work = &fleet.world.work;
        work.set_checks(&tip, vec![check.clone()]);
        work.set_outcome(&tip, &check.check, Outcome::Fail);
        assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
        fleet.peer().verify(&fleet.windows, &tip).unwrap();
        let deadline = NOW.plus_seconds(7200.);
        assert_eq!(fleet.active().defer_at, Some(deadline));
        assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
        fleet.world.clock.advance(7199.);
        assert!(fleet.local().next_target(&fleet.linux).unwrap().is_none());
        assert_eq!(fleet.world.git.tip(REF).unwrap(), tip);
        fleet.world.clock.advance(1.);
        fleet.clean(UNDO);
        assert_eq!(fleet.recover(), TipOutcome::Recovered);
        assert_eq!(fleet.active().defer_at, Some(deadline));
        *work.gate_fails.lock().unwrap() = reject;
        fleet.clean(STAGED);
        assert_eq!(fleet.recover(), TipOutcome::Recovered);
        assert_eq!(*work.gated.lock().unwrap(), [commit(STAGED)]);
        let decision = fleet.decisions().remove(0);
        if reject {
            assert_eq!(decision.staging, BranchDisposition::Retained);
            assert_eq!(fleet.world.git.tip("staging").unwrap(), tip);
        } else {
            assert_eq!(decision.staging, BranchDisposition::Removed(commit(STAGED)));
            assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(STAGED));
        }
        assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(UNDO));
        assert_eq!(
            journal::repairs::owners(&fleet.db.lock().unwrap(), decision.pin.train)
                .unwrap()
                .len(),
            1
        );
    }
}

#[test]
fn a_conflict_adds_only_the_dependent_group_that_restores_the_build() {
    let fleet = Fleet::new();
    fleet.land("cccc002", false);
    let tip = commit("dddd003");
    fleet
        .world
        .work
        .add_landing("tk.3", &[tip.as_str()], &["src/c"]);
    fleet.world.land(&tip);
    candidate_round::accept(&fleet.db.lock().unwrap(), &tip, NOW, false).unwrap();
    fleet
        .world
        .git
        .set_line_changes(&[commit(CUT)], &["fn new_value()"], &[]);
    fleet
        .world
        .git
        .set_line_changes(&[commit("cccc002")], &["new_value()"], &[]);
    let build = fleet.broken(&tip);
    fleet
        .world
        .work
        .set_outcome(&commit(CUT), &build.check, Outcome::Fail);
    fleet.world.git.script_revert(RevertOutcome::Conflict {
        files: vec!["src/a".into()],
    });
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let decisions = fleet.decisions();
    assert_eq!(
        decisions.iter().map(|d| &d.source).collect::<Vec<_>>(),
        [&commit(CUT), &commit("cccc002")]
    );
    assert!(
        decisions
            .iter()
            .all(|d| d.train == BranchDisposition::Removed(commit(UNDO)))
    );
}

#[test]
fn infrastructure_and_an_incomplete_preflight_cannot_authorize_an_undo() {
    let fleet = Fleet::new();
    let tip = commit(CUT);
    let mut build = check("a", 'a');
    build.kind = TipCheckKind::Build;
    let work = &fleet.world.work;
    work.set_checks(&tip, vec![build.clone()]);
    work.set_outcome(&tip, &build.check, Outcome::Incomplete);
    assert!(matches!(fleet.recover(), TipOutcome::Waiting { .. }));
    assert_eq!(fleet.active().defer_at, None);
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert!(fleet.decisions().is_empty());

    let mut fleet = Fleet::new();
    let validator = name("catalog:all");
    fleet.linux.config.revert.preflight_checks = vec![validator.clone()];
    fleet.broken(&tip);
    fleet.clean(UNDO);
    fleet
        .world
        .work
        .set_outcome(&commit(UNDO), &validator, Outcome::Incomplete);
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.world.git.tip(REF).unwrap(), tip);
    assert!(fleet.decisions().is_empty());
}

#[test]
fn a_lost_train_push_reply_can_only_be_recovered_by_observation() {
    let fleet = Fleet::new();
    fleet.broken(&commit(CUT));
    fleet.clean(UNDO);
    fleet.world.git.reject_pushes(Some("remote unavailable"));
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.decisions()[0].train, BranchDisposition::Pending);
    fleet.world.git.reject_pushes(None);
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(CUT));
    fleet.world.git.set_tip(REF, commit(UNDO));
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().pin.head, commit(UNDO));
    assert_eq!(
        fleet.decisions()[0].train,
        BranchDisposition::Removed(commit(UNDO))
    );
    assert_eq!(fleet.world.git.pushes().len(), 1);
}

#[test]
fn a_rejected_staging_push_does_not_leave_an_open_intent() {
    let fleet = Fleet::new();
    fleet.broken(&commit(CUT));
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.clean(STAGED);
    fleet.world.git.reject_pushes(Some("stale lease"));
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.decisions()[0].staging, BranchDisposition::Retained);
    let id = fleet.active().pin.train;
    assert!(
        journal::unfinished(&fleet.db.lock().unwrap(), id)
            .unwrap()
            .is_none()
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit(CUT));
    assert_eq!(fleet.active().pin.head, commit(UNDO));
}
