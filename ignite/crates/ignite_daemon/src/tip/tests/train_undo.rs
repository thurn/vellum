//! Drive the real selection, attribution, leases and journal through separate
//! verifier processes. Only the remote, the clock and the check runs are fake.

use super::*;
use crate::tip::candidate::Selected;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};
use ignite_core::traits::RevertOutcome;

pub(super) const UNDO: &str = "eeee004";
const STAGED: &str = "ffff005";

impl Fleet {
    pub(super) fn receipts(&self) {
        let conn = self.db.lock().unwrap();
        for landing in self.world.work.landings.lock().unwrap().iter() {
            conn.execute(
                "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed,acceptance_id)
                 VALUES (?1,'test','closed',?2,'agent',?2,1,?2,?3,?1)",
                rusqlite::params![landing.ticket.as_ref().unwrap().as_str(), NOW.to_string(),
                    serde_json::json!({"commits":landing.commits,"files":[],"note":""}).to_string()]
            ).unwrap();
        }
    }

    pub(super) fn decisions(&self) -> Vec<Disposition> {
        let id = self.active().pin.train;
        journal::dispositions(&self.db.lock().unwrap(), id).unwrap()
    }

    pub(super) fn recover(&self) -> TipOutcome {
        self.local().round(&self.linux, 0).unwrap().unwrap().1
    }

    /// The staging revert of the culprit [`CUT`], which a machine takes once it has nothing to
    /// verify.
    pub(super) fn staging_undo(&self) -> Selected {
        let operation = Operation::RevertStaging(commit(CUT));
        Selected::train(self.active().pin, Some(operation))
    }

    /// Runs the staging revert on Linux as a machine with nothing to verify would.
    pub(super) fn undo_on_staging(&self) -> TipOutcome {
        self.local()
            .verify_selected(&self.linux, &self.staging_undo())
            .unwrap()
    }

    pub(super) fn clean(&self, target: &str) {
        self.world.git.script_revert(RevertOutcome::Clean {
            commit: commit(target),
        });
    }

    pub(super) fn broken(&self, tip: &Commit) -> TipCheck {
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
    assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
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
    assert_eq!(groups[0].tickets, [(ticket("TK.1"), Some("TK.1".into()))]);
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
        assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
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

/// Advance only the verifier while a probe runs. The hub keeps a valid
/// lease, as it would with the renewal thread running throughout the build.
fn slow_probe(fleet: &mut Fleet, at: Commit, seconds: f64) {
    let clock = Arc::new(FakeClock::new(
        fleet.linux.clock.now().plus_seconds(-seconds),
    ));
    fleet.linux.clock = clock.clone();
    fleet
        .world
        .work
        .on_run
        .lock()
        .unwrap()
        .insert(at, Arc::new(move || clock.advance(seconds)));
}

#[test]
fn a_train_can_revert_after_a_search_longer_than_fifteen_minutes() {
    let mut fleet = Fleet::new();
    fleet.receipts();
    let tip = commit(CUT);
    let failed = check("a", 'a');
    fleet.world.work.set_checks(&tip, vec![failed.clone()]);
    fleet
        .world
        .work
        .set_outcome(&tip, &failed.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &tip).unwrap();
    // `slow_probe` sets the verifier's clock back by the probe's length, and the search must
    // start after the window on that clock too, or the window's end would cancel it.
    fleet.world.clock.advance(7200. + 16. * 60.);
    let master = fleet.world.master();
    slow_probe(&mut fleet, master, 16. * 60.);
    fleet.clean(UNDO);

    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.source, tip);
    assert_eq!(decision.evidence, [failed.key]);
    assert_eq!(decision.train, BranchDisposition::Removed(commit(UNDO)));
}

impl Fleet {
    /// Counts the local host's train lease renewals. `refuse` can fail one before the hub sees it.
    pub(super) fn renewals(
        &mut self,
        refuse: impl Fn() -> Option<ignite_core::traits::Error> + Send + Sync + 'static,
    ) -> Arc<std::sync::atomic::AtomicUsize> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        self.linux.hub = Arc::new(
            SpyHub::new(self.world.hub.clone())
                .with_candidates(self.db.clone())
                .with_clock(self.world.clock.clone())
                .with_verifier(self.linux.machine.clone())
                .spying(move |method| {
                    if method == "train_renew" {
                        seen.fetch_add(1, Ordering::SeqCst);
                    }
                })
                .refusing(move |method| (method == "train_renew").then(&refuse).flatten()),
        );
        count
    }

    /// Fails the cut's check on both hosts and lets the deferral deadline pass, so the next
    /// round attributes the failure. Each probe at `slow` then takes ten minutes for everyone.
    pub(super) fn attributing(&self, slow: &[Commit]) -> TipCheck {
        self.receipts();
        let tip = commit(CUT);
        let failed = check("a", 'a');
        let work = &self.world.work;
        work.set_checks(&tip, vec![failed.clone()]);
        work.set_outcome(&tip, &failed.check, Outcome::Fail);
        assert!(matches!(self.recover(), TipOutcome::Failed { .. }));
        self.peer().verify(&self.windows, &tip).unwrap();
        self.world.clock.advance(7200.);
        for at in slow {
            let clock = self.world.clock.clone();
            work.on_run
                .lock()
                .unwrap()
                .insert(at.clone(), Arc::new(move || clock.advance(600.)));
        }
        self.clean(UNDO);
        failed
    }
}

#[test]
fn a_search_that_renews_its_lease_still_reverts_after_twenty_minutes() {
    let mut fleet = Fleet::new();
    let renewed = fleet.renewals(|| None);
    let master = fleet.world.master();
    let failed = fleet.attributing(&[master, commit(CUT)]);

    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert!(renewed.load(std::sync::atomic::Ordering::SeqCst) >= 2);
    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.evidence, [failed.key]);
    assert_eq!(decision.train, BranchDisposition::Removed(commit(UNDO)));
}

/// Train 1 moved to a repaired head at 9:51 PM Pacific on 2026-12-15 while a verifier was
/// attributing the old head's failure. Its renewal was refused, but its search went on probing
/// historical commits for the obsolete head for more than an hour.
#[test]
fn a_pin_replaced_during_a_slow_probe_ends_the_attribution_before_its_next_probe() {
    use ignite_core::traits::Clock;
    let mut fleet = Fleet::new();
    let later = commit("cccc002");
    fleet.land(later.as_str(), false);
    fleet.receipts();
    let failed = check("a", 'a');
    let work = fleet.world.work.clone();
    work.set_checks(&later, vec![failed.clone()]);
    work.set_outcome(&later, &failed.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &later).unwrap();
    fleet.world.clock.advance(7200.);
    let old = fleet.active().pin;
    let renewed = fleet.renewals(|| None);
    // Only the verifier's clock passes the renewal point. The hub would still honor the old
    // lease by time alone, so only the replaced pin can refuse the renewal.
    let clock = Arc::new(FakeClock::new(fleet.world.clock.now()));
    fleet.linux.clock = clock.clone();
    let (db, git, linux, hub) = (
        fleet.db.clone(),
        fleet.world.git.clone(),
        fleet.linux.clone(),
        fleet.world.clock.clone(),
    );
    // The search probes the middle of the cut first, then the commit before it.
    let first = commit(CUT);
    work.on_run.lock().unwrap().insert(
        first.clone(),
        Arc::new(move || {
            clock.advance(16. * 60.);
            replace_pin(&db, &git, &linux, hub.now());
        }),
    );
    let start = work.runs().len();
    let pushes = fleet.world.git.pushes().len();

    let replaced = commit("ffee003");
    assert_eq!(
        fleet.recover(),
        TipOutcome::Superseded {
            by: replaced.clone()
        }
    );
    let probed: Vec<_> = work.runs()[start..]
        .iter()
        .map(|(_, at, _, _)| at.clone())
        .collect();
    assert_eq!(probed, [first]);
    assert_eq!(renewed.load(std::sync::atomic::Ordering::SeqCst), 1);
    let owners = journal::repairs::owners(&fleet.db.lock().unwrap(), old.train).unwrap();
    assert!(
        owners
            .iter()
            .flat_map(|(_, repair)| &repair.evidence)
            .all(|s| s.attribution.is_none())
    );
    assert!(fleet.decisions().is_empty());
    assert_eq!(fleet.world.git.pushes().len(), pushes);
    let active = fleet.active();
    assert_eq!(active.pin.head, replaced);
    assert_eq!(active.pin.generation, old.generation + 1);
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(replaced)
    );
}

#[test]
fn a_train_reports_only_the_boundary_confirmed_at_the_three_hour_limit() {
    let mut fleet = Fleet::new();
    let tip = commit("cccc002");
    fleet.land(tip.as_str(), false);
    fleet.receipts();
    let a = check("a", 'a');
    let b = check("b", 'b');
    let work = fleet.world.work.clone();
    work.set_checks(&tip, vec![a.clone(), b.clone()]);
    for check in [&a, &b] {
        work.set_outcome(&tip, &check.check, Outcome::Fail);
    }
    // The first landing breaks a, the second breaks b. The fresh run
    // immediately after the passing predecessor completes a's boundary.
    work.set_outcome(&commit(CUT), &a.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &tip).unwrap();
    let master = fleet.world.master();
    let clock = Arc::new(FakeClock::new(NOW.plus_seconds(-3. * 3600.)));
    fleet.linux.clock = clock.clone();
    let probe = Arc::downgrade(&work);
    work.on_run.lock().unwrap().insert(
        master,
        Arc::new(move || {
            let clock = clock.clone();
            probe
                .upgrade()
                .unwrap()
                .on_run
                .lock()
                .unwrap()
                .insert(commit(CUT), Arc::new(move || clock.advance(3. * 3600.)));
        }),
    );
    let start = work.runs().len();
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));

    let pin = fleet.active().pin;
    let owners = journal::repairs::owners(&fleet.db.lock().unwrap(), pin.train).unwrap();
    let reports: Vec<_> = owners
        .iter()
        .flat_map(|(_, repair)| &repair.evidence)
        .filter_map(|s| s.attribution.as_ref())
        .collect();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].check, a.check);
    assert_eq!(reports[0].first_bad, commit(CUT));
    assert_eq!(reports[0].caused_by, Some(ticket("TK.1")));
    assert!(
        !work.runs()[start..]
            .iter()
            .any(|(_, _, names, fresh)| *fresh && names.contains(&b.check))
    );
    assert_eq!(fleet.local().next_target(&fleet.linux).unwrap(), Some(tip));
}

#[test]
fn a_conflict_adds_only_the_dependent_group_that_restores_the_build() {
    let fleet = Fleet::new();
    fleet.land("cccc002", false);
    let tip = commit("dddd003");
    fleet
        .world
        .work
        .add_landing("TK.3", &[tip.as_str()], &["src/c"]);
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
    assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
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

impl Fleet {
    /// After a release-only revert the merge keeps the staging tree,
    /// including any deliberately retained work. The next cut sees this
    /// merge on its first-parent line and the revert only on its second.
    pub(super) fn ship(&self) {
        let record = self.active();
        let head = &record.pin.head;
        let staging = self.world.git.tip("staging").unwrap();
        let work = &self.world.work;
        if head != &record.cut {
            let mut history = work
                .candidate_history(&self.linux, &record.expected_master, &record.cut)
                .unwrap();
            history.push(head.clone());
            let mut ranges = work.histories.lock().unwrap();
            ranges.insert((record.expected_master.clone(), head.clone()), history);
            ranges.insert(
                (head.clone(), staging.clone()),
                if staging == record.cut {
                    vec![]
                } else {
                    vec![staging.clone()]
                },
            );
        }
        assert_eq!(self.recover(), TipOutcome::Verified);
        assert_eq!(self.world.master(), *head);
        if head == &staging {
            assert_eq!(self.recover(), TipOutcome::Recovered);
            work.landings.lock().unwrap().clear();
        } else {
            let merge = commit(&format!("abba00{}", record.pin.train.0));
            self.world.git.set_not_ancestor(head, &staging);
            self.world
                .git
                .set_reconciliation(&staging, head, &staging, merge.clone());
            assert_eq!(self.recover(), TipOutcome::Recovered);
            assert_eq!(self.world.git.tip("staging").unwrap(), merge);
            work.landings
                .lock()
                .unwrap()
                .retain(|g| g.last() == Some(&commit(STAGED)));
            work.add_landing("join", &[merge.as_str()], &[]);
        }
        assert!(
            journal::status(&self.db.lock().unwrap())
                .unwrap()
                .active
                .is_none()
        );
    }

    pub(super) fn later_cut(&self, sha: &str, replacement: bool) {
        let at = self.linux.clock.now().plus_seconds(1.);
        let receipt = commit(sha);
        let mut db = self.db.lock().unwrap();
        let tx = db.transaction().unwrap();
        let owner = if replacement { "TK.1" } else { "TK.2" };
        if replacement {
            journal::restoration::landed(&tx, &ticket(owner), &commit(CUT), &receipt, at).unwrap();
            tx.execute(
                "UPDATE tickets SET landed=?1,landed_at=?2,status='closed' WHERE id=?3",
                rusqlite::params![
                    serde_json::json!({"commits":[receipt],"files":[],"note":""}).to_string(),
                    at.to_string(),
                    owner
                ],
            )
            .unwrap();
        }
        candidate_round::accept(&tx, &receipt, at, replacement).unwrap();
        tx.commit().unwrap();
        self.world.work.add_landing(owner, &[sha], &["src/a"]);
        self.world.land(&receipt);
        self.world.clock.advance(6. * 3600.);
    }

    pub(super) fn defer_and_ship(&self, retained: bool) {
        let tip = commit(CUT);
        self.broken(&tip);
        self.clean(UNDO);
        assert_eq!(self.recover(), TipOutcome::Recovered);
        if retained {
            self.world.git.script_revert(RevertOutcome::Conflict {
                files: vec!["src/a".into()],
            });
        } else {
            self.clean(STAGED);
        }
        assert_eq!(self.undo_on_staging(), TipOutcome::Recovered);
        if !retained {
            self.world.work.add_landing("undo", &[STAGED], &["src/a"]);
        }
        let decision = self.decisions().remove(0);
        assert_eq!(decision.owner, ticket("TK.1"));
        assert_eq!(decision.staging == BranchDisposition::Retained, retained);
        {
            let mut db = self.db.lock().unwrap();
            let ticket = ignite_store::hub::tickets::load(&db, "TK.1")
                .unwrap()
                .unwrap();
            assert_eq!(ticket.priority, 0);
            assert_eq!(ticket.status, ignite_core::protocol::tickets::Status::Open);
            let saved = &ticket.metadata["reverted"];
            assert_eq!(saved["group"]["commits"], serde_json::json!([CUT]));
            assert_eq!(saved["group"]["tickets"][0][1], "TK.1");
            assert_eq!(saved["retained"], retained);
            let mut tx = db.transaction().unwrap();
            ignite_hub::upkeep::reverted::handoff(&mut tx, NOW).unwrap();
            tx.commit().unwrap();
            assert_eq!(
                ignite_store::hub::tickets::load(&db, "TK.1")
                    .unwrap()
                    .unwrap(),
                ticket
            );
            let open: i64 = db
                .query_row(
                    "SELECT count(*) FROM tickets WHERE status='open' AND priority=0",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(open, 1);
        }
        self.world.git.set_commit_paths(&tip, &["src/a"]);
        let head = commit(UNDO);
        self.world.work.set_checks(&head, vec![check("a", 'b')]);
        assert_eq!(self.recover(), TipOutcome::TrainChecked);
        self.peer().verify(&self.windows, &head).unwrap();
        self.ship();
    }
}

#[test]
fn a_retained_landing_stays_out_twice_then_returns_once_after_the_full_repair_verdict() {
    let fleet = Fleet::new();
    fleet.defer_and_ship(true);
    fleet.later_cut("cccc002", false);
    let second = commit("dddd003");
    fleet.clean(second.as_str());
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().pin.head, second);
    assert_eq!(
        fleet.decisions()[0].train,
        BranchDisposition::Removed(second.clone())
    );
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit("cccc002"));
    fleet.world.work.set_checks(&second, vec![check("a", 'c')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet.peer().verify(&fleet.windows, &second).unwrap();
    fleet.ship();

    let replacement = commit("aaaa007");
    fleet.later_cut(replacement.as_str(), true);
    let original = check("a", 'd');
    fleet.world.store(&original.key, Outcome::Pass, "m-1");
    fleet
        .world
        .work
        .set_checks(&replacement, vec![original.clone(), check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(
        fleet
            .world
            .work
            .runs()
            .iter()
            .any(|(_, sha, checks, fresh)| *fresh
                && *sha == replacement
                && checks.contains(&original.check))
    );
    assert_eq!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .len(),
        1
    );
    fleet.peer().verify(&fleet.windows, &replacement).unwrap();
    assert_eq!(
        fleet.decisions()[0].verified_replacement.as_ref(),
        Some(&replacement)
    );
    fleet.ship();
    let db = fleet.db.lock().unwrap();
    assert!(journal::exclusions(&db).unwrap().is_empty());
    let history = journal::delivery_history(&db).unwrap();
    assert_eq!(
        history
            .shipments
            .iter()
            .map(|s| s.decisions[0].excluded)
            .collect::<Vec<_>>(),
        [true, true, false]
    );
    assert_eq!(
        history.groups.values().next().unwrap().1[0].commits,
        [commit(CUT)]
    );
}

#[test]
fn a_conflicting_exclusion_keeps_both_hosts_from_verifying_the_cut() {
    let fleet = Fleet::new();
    fleet.defer_and_ship(true);
    fleet.later_cut("cccc002", false);
    fleet.world.git.script_revert(RevertOutcome::Conflict {
        files: vec!["src/a".into()],
    });
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    let record = fleet.active();
    assert!(record.blocked.unwrap().contains(CUT));
    assert_eq!(record.pin.head, commit("cccc002"));
    assert!(
        train::send(
            &fleet.windows,
            Action::Claim {
                pin: record.pin.clone(),
                operation: Operation::Verify(Os::Windows)
            }
        )
        .is_err()
    );
    assert!(
        journal::evidence(&fleet.db.lock().unwrap(), &record.pin)
            .unwrap()
            .is_empty()
    );
    assert_eq!(fleet.world.master(), commit(UNDO));
}

#[test]
fn a_removed_landing_needs_its_original_check_even_if_the_rest_pass() {
    let fleet = Fleet::new();
    fleet.defer_and_ship(false);
    fleet.later_cut("cccc002", true);
    let receipt = commit("cccc002");
    fleet
        .world
        .work
        .set_checks(&receipt, vec![check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert!(fleet.peer().verify(&fleet.windows, &receipt).is_err());
    assert_eq!(fleet.active().phase, Phase::Verifying);
    let db = fleet.db.lock().unwrap();
    let left = journal::exclusions(&db).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].staging, BranchDisposition::Removed(commit(STAGED)));
}

#[test]
fn rollback_keeps_a_deferred_landing_and_its_owner_until_a_replacement_passes() {
    use ignite_core::tipround::shared::train::Rollback;
    let fleet = Fleet::new();
    fleet.defer_and_ship(true);
    let db = fleet.db.lock().unwrap();
    let enabled = candidate_round::policy(&db).unwrap().unwrap();
    let mut disabled = enabled.clone();
    disabled.train = None;
    let deferred = journal::exclusions(&db).unwrap();
    for _ in 0..2 {
        candidate_round::publish(&db, &disabled).unwrap();
        assert!(candidate_round::train_enabled(&db).unwrap());
        assert!(matches!(journal::status(&db).unwrap().rollback,
            Some(Rollback::Blocked(reason)) if reason.contains(CUT) && reason.contains("TK.1")));
        assert_eq!(journal::exclusions(&db).unwrap(), deferred);
    }
    candidate_round::publish(&db, &enabled).unwrap();
    assert!(journal::status(&db).unwrap().rollback.is_none());
    assert_eq!(journal::exclusions(&db).unwrap(), deferred);
}
