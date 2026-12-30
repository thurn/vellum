//! On December 29, 2026 a train was held for 3 hours 37 minutes by a deferred landing whose
//! failure another landing in the same cut had fixed. A train whose exclusion conflicts first runs
//! the original failing checks at its head, and is held only when one of them does not pass.

use super::nomination::FIX;
use super::*;
use ignite_core::ids::InputHash;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::Status;
use ignite_core::tipround::shared::train::{Disposition, Remedy};
use ignite_core::traits::RevertOutcome;
use ignite_store::hub::tickets;
use ignite_store::hub::train::nomination::holding_owner;

/// `text`'s check for `os`, with the inputs it has at FIX.
fn on(text: &str, os: Os) -> TipCheck {
    let mut check = check(text, 'd');
    check.key.platform = Some(os);
    check
}

impl Fleet {
    /// Train 2 contains CUT, which train 1 deferred, and FIX, which changed the same lines.
    /// `edit` changes the decision that train 1 recorded.
    fn conflicting(edit: impl FnOnce(&mut Disposition)) -> Self {
        let fleet = Self::excluding_again(edit);
        fleet.world.git.script_revert(RevertOutcome::Conflict {
            files: vec!["src/a".into()],
        });
        fleet
    }

    /// As [`Self::conflicting`], before the revert that excludes CUT from train 2.
    fn excluding_again(edit: impl FnOnce(&mut Disposition)) -> Self {
        let fleet = Self::new();
        fleet.defer_and_ship(true);
        {
            let db = fleet.db.lock().unwrap();
            let mut decision = journal::exclusions(&db).unwrap().remove(0);
            edit(&mut decision);
            db.execute(
                "UPDATE train_dispositions SET disposition_json=?1 WHERE source=?2",
                [serde_json::to_string(&decision).unwrap(), CUT.to_owned()],
            )
            .unwrap();
        }
        fleet.later_cut(FIX, false);
        fleet
    }

    /// Excluding CUT from train 2 gives the commit [`EXCLUDED`], where the build check `lint` has
    /// the outcome `after`. It has the outcome `before` at the train's head.
    fn excluding_with_lint(before: Outcome, after: Outcome) -> (Self, TipCheck) {
        let fleet = Self::excluding_again(|_| {});
        fleet.clean(EXCLUDED);
        let mut lint = check("lint", 'f');
        lint.kind = TipCheckKind::Build;
        lint.inputs = check("a", 'a').inputs;
        let work = &fleet.world.work;
        work.set_checks(&commit(EXCLUDED), vec![lint.clone()]);
        work.set_outcome(&commit(FIX), &lint.check, before);
        work.set_outcome(&commit(EXCLUDED), &lint.check, after);
        (fleet, lint)
    }

    fn exclude(&self) {
        assert!(self.local().round(&self.linux, 0).is_err());
    }

    fn waits_for(&self) -> Vec<Os> {
        let active = self.active();
        let recheck = active.recheck().expect("a recheck");
        recheck.waiting.keys().copied().collect()
    }

    /// The comments on the owner's ticket that tell it to resolve the conflict.
    fn told(&self) -> Vec<String> {
        tickets::comments(&self.db.lock().unwrap(), "TK.1")
            .unwrap()
            .into_iter()
            .map(|comment| comment.text)
            .filter(|text| text.contains("ignite train nominate"))
            .collect()
    }

    fn held(&self) -> bool {
        holding_owner(&self.db.lock().unwrap()).unwrap().is_some()
    }

    fn rechecked(&self) -> Vec<(Commit, Vec<ResultKey>)> {
        let train = self.active().pin.train;
        let (_, entries) = journal::entries(&self.db.lock().unwrap(), train).unwrap();
        entries
            .into_iter()
            .map(|entry| match entry.remedy {
                Remedy::Rechecked { source, passed } => (source, passed),
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn peer_round(&self) -> TipOutcome {
        self.peer().round(&self.windows, 0).unwrap().unwrap().1
    }
}

/// The commit that excludes CUT from train 2.
const EXCLUDED: &str = "dddd003";

/// The original failure with its key on `os`.
fn failed_on(os: Os) -> ResultKey {
    let mut key = check("a", 'a').key;
    key.platform = Some(os);
    key
}

#[test]
fn a_train_goes_on_when_the_original_check_passes_on_every_platform_it_failed_on() {
    let fleet =
        Fleet::conflicting(|d| d.evidence = vec![failed_on(Os::Linux), failed_on(Os::Windows)]);
    fleet.exclude();
    let head = commit(FIX);
    assert_eq!(fleet.waits_for(), [Os::Windows, Os::Linux]);
    assert!(!fleet.held() && fleet.told().is_empty());

    let work = &fleet.world.work;
    let (linux, windows) = (on("a", Os::Linux), on("a", Os::Windows));
    work.set_checks(&head, vec![linux.clone()]);
    let before = work.runs().len();
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let runs = work.runs();
    assert_eq!(runs.len(), before + 1);
    let (_, at, checks, fresh) = &runs[before];
    assert_eq!(
        (at, checks.as_slice()),
        (&head, std::slice::from_ref(&linux.check))
    );
    assert!(*fresh, "a stored pass proves nothing about the head");

    // Linux alone does not decide.
    assert_eq!(fleet.waits_for(), [Os::Windows]);
    assert!(fleet.rechecked().is_empty());
    work.set_checks(&head, vec![windows.clone()]);
    assert_eq!(fleet.peer_round(), TipOutcome::Recovered);

    let record = fleet.active();
    assert_eq!((record.exclusion_conflict, record.blocked), (None, None));
    assert_eq!(record.pin.head, head);
    assert!(!fleet.held() && fleet.told().is_empty());
    assert_eq!(
        fleet.rechecked(),
        [(commit(CUT), vec![linux.key.clone(), windows.key.clone()])]
    );

    // The exclusion lifts with the train's own verdicts, and the landing ships as itself.
    work.set_checks(&head, vec![linux]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    assert_eq!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .len(),
        1
    );
    work.set_checks(&head, vec![windows]);
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    let decisions = fleet.decisions();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].verified_replacement, Some(commit(CUT)));
    fleet.ship();
    assert!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_check_that_still_fails_on_one_platform_holds_the_train_and_tells_the_owner() {
    let fleet =
        Fleet::conflicting(|d| d.evidence = vec![failed_on(Os::Linux), failed_on(Os::Windows)]);
    fleet.exclude();
    let head = commit(FIX);
    let work = &fleet.world.work;
    let (linux, windows) = (on("a", Os::Linux), on("a", Os::Windows));
    work.set_checks(&head, vec![linux]);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    work.set_checks(&head, vec![windows.clone()]);
    work.set_outcome(&head, &windows.check, Outcome::Fail);
    assert_eq!(fleet.peer_round(), TipOutcome::Recovered);

    let conflict = fleet.active().exclusion_conflict.unwrap();
    assert_eq!((conflict.source, conflict.recheck), (commit(CUT), None));
    assert!(fleet.held() && fleet.rechecked().is_empty());
    let told = fleet.told();
    assert_eq!(told.len(), 1);
    assert!(
        told[0].contains(&format!("{} still fails at {head}", windows.check)),
        "{told:?}"
    );
    let db = fleet.db.lock().unwrap();
    let owner = tickets::load(&db, "TK.1").unwrap().unwrap();
    assert_ne!(owner.status, Status::Closed);
}

#[test]
fn a_pass_for_other_inputs_or_a_missing_verdict_holds_the_train() {
    for outcome in [Outcome::Incomplete, Outcome::Pass] {
        let fleet = Fleet::conflicting(|_| {});
        fleet.exclude();
        let head = commit(FIX);
        let original = check("a", 'd');
        fleet.world.work.set_checks(&head, vec![original.clone()]);
        fleet
            .world
            .work
            .set_outcome(&head, &original.check, outcome);
        if outcome == Outcome::Pass {
            // The pass of a verifier whose lease the hub has given to a later claim is refused.
            let pin = fleet.active().pin;
            let claim = || {
                let operation = Operation::Recheck(Os::Linux);
                let pin = pin.clone();
                train::send(&fleet.linux, Action::Claim { pin, operation })
                    .unwrap()
                    .1
                    .lease
                    .unwrap()
            };
            let (stale, current) = (claim(), claim());
            let answer = |lease, passed| {
                let problems = vec![];
                train::send(
                    &fleet.linux,
                    Action::Rechecked {
                        lease,
                        passed,
                        problems,
                    },
                )
            };
            assert!(answer(stale, vec![original.key.clone()]).is_err());
            // A pass on another platform is not a pass of the portable check.
            answer(current, vec![on("a", Os::Windows).key]).unwrap();
        } else {
            assert_eq!(fleet.recover(), TipOutcome::Recovered);
        }
        assert!(fleet.held() && fleet.rechecked().is_empty(), "{outcome:?}");
        assert_eq!(fleet.told().len(), 1);
    }
}

#[test]
fn a_platform_that_never_answers_holds_the_train_after_the_wait() {
    let fleet = Fleet::conflicting(|d| d.evidence = vec![failed_on(Os::Windows)]);
    fleet.exclude();
    let quiet = || fleet.local().round(&fleet.linux, 0).unwrap();
    quiet();
    assert!(!fleet.held());
    fleet.world.clock.advance(31.0 * 60.0);
    quiet();
    assert!(fleet.held());
    assert!(fleet.told()[0].contains("windows verifier did not run"));
}

#[test]
fn a_dependent_landing_follows_the_landing_it_depends_on() {
    for fixed in [true, false] {
        let other = ResultKey {
            hash: InputHash::new("b".repeat(64)).unwrap(),
            ..check("second", 'b').key
        };
        let fleet = Fleet::conflicting(|d| d.evidence.push(other.clone()));
        // Train 1 undid a landing only because it depends on CUT, so its decision names the one
        // failure that led to the undo.
        let dependent = commit("bbbb0d1");
        fleet.world.git.set_commit_paths(&dependent, &["src/a"]);
        {
            let db = fleet.db.lock().unwrap();
            let mut decision = journal::exclusions(&db).unwrap().remove(0);
            decision.source = dependent.clone();
            decision.evidence.truncate(1);
            db.execute(
                "INSERT INTO train_dispositions(train,source,excluded,disposition_json)
                 VALUES (1,?1,1,?2)",
                [
                    dependent.to_string(),
                    serde_json::to_string(&decision).unwrap(),
                ],
            )
            .unwrap();
            db.execute(
                "INSERT INTO train_groups(train,position,receipt,group_json)
                 SELECT train,position+100,?1,json_set(group_json,'$.receipt',?1,'$.commits',json_array(?1))
                 FROM train_groups WHERE train=1 AND receipt=?2",
                [dependent.as_str(), CUT],
            )
            .unwrap();
        }
        fleet.exclude();
        let head = commit(FIX);
        let work = &fleet.world.work;
        work.set_checks(&head, vec![check("a", 'd'), check("second", 'e')]);
        if !fixed {
            work.set_outcome(&head, &other.check, Outcome::Fail);
        }
        assert_eq!(fleet.recover(), TipOutcome::Recovered);
        assert_eq!(fleet.held(), !fixed);
        let returned: Vec<_> = fleet
            .rechecked()
            .into_iter()
            .map(|(source, _)| source)
            .collect();
        // The dependent's own failure is gone in both cases, and it still waits for CUT.
        let expected = if fixed {
            vec![commit(CUT), dependent]
        } else {
            vec![]
        };
        assert_eq!(returned, expected);
    }
}

#[test]
fn an_operator_cannot_report_a_recheck() {
    let fleet = Fleet::conflicting(|_| {});
    fleet.exclude();
    let action = Action::Remedy {
        pin: fleet.active().pin,
        remedy: Remedy::Rechecked {
            source: commit(CUT),
            passed: vec![check("a", 'd').key],
        },
        reason: "it passes for me".into(),
    };
    assert!(train::send(&fleet.linux, action).is_err());
    assert_eq!(fleet.waits_for(), [Os::Linux]);
}

/// On December 29, 2026 a lint failure in the cut of release train 65 blocked every attempt at an
/// exclusion, so the train verified nothing and nobody was given the repair.
#[test]
fn a_failure_already_at_the_head_does_not_block_an_exclusion() {
    let (mut fleet, lint) = Fleet::excluding_with_lint(Outcome::Fail, Outcome::Fail);
    // This check needs what the broken build makes, so it has no verdict at either commit.
    let corpus = name("validator:corpus");
    fleet.linux.config.revert.preflight_checks = vec![corpus.clone()];
    let (head, excluded) = (commit(FIX), commit(EXCLUDED));
    let work = &fleet.world.work;
    work.set_outcome(&head, &corpus, Outcome::Incomplete);
    work.set_outcome(&excluded, &corpus, Outcome::Incomplete);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let record = fleet.active();
    assert_eq!(record.pin.head, excluded);
    assert_eq!((record.exclusion_conflict, record.blocked), (None, None));

    // The train's own verification reports the failure, and the train waits for its repair.
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Repairing);
    assert_eq!(record.broken_build, Some(lint.key));
}

#[test]
fn a_failure_that_the_exclusion_causes_is_tried_once_and_gets_an_owner() {
    let (fleet, lint) = Fleet::excluding_with_lint(Outcome::Pass, Outcome::Fail);
    fleet.exclude();
    let head = commit(FIX);
    assert_eq!(fleet.active().pin.head, head);
    assert_eq!(fleet.waits_for(), [Os::Linux]);

    // The original check still fails at the head, so the owner must resolve the conflict.
    let work = &fleet.world.work;
    let original = check("a", 'd');
    work.set_checks(&head, vec![original.clone()]);
    work.set_outcome(&head, &original.check, Outcome::Fail);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert!(fleet.held());
    let told = fleet.told();
    assert_eq!(told.len(), 1);
    assert!(told[0].contains(lint.check.as_str()), "{told:?}");

    // No later round builds the exclusion again.
    let attempts = |fleet: &Fleet| {
        let runs = fleet.world.work.runs();
        runs.iter().filter(|run| run.1 == commit(EXCLUDED)).count()
    };
    assert_eq!(attempts(&fleet), 1);
    fleet.clean(EXCLUDED);
    let _ = fleet.local().round(&fleet.linux, 0);
    assert_eq!(attempts(&fleet), 1);
    assert_eq!(fleet.told().len(), 1);
}

#[test]
fn a_failure_with_no_verdict_at_the_head_blocks_the_exclusion_until_a_retry() {
    let (fleet, lint) = Fleet::excluding_with_lint(Outcome::Incomplete, Outcome::Fail);
    fleet.exclude();
    let record = fleet.active();
    assert_eq!(record.pin.head, commit(FIX));
    assert_eq!(record.exclusion_conflict, None);
    assert!(record.blocked.unwrap().contains(lint.check.as_str()));
    // Nothing shows that the exclusion caused the failure, so the next round tries again.
    fleet.clean(EXCLUDED);
    let work = &fleet.world.work;
    work.set_outcome(&commit(FIX), &lint.check, Outcome::Fail);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.active().pin.head, commit(EXCLUDED));
}

#[test]
fn a_broken_build_at_the_head_does_not_hide_a_failure_that_the_exclusion_causes() {
    let (mut fleet, _) = Fleet::excluding_with_lint(Outcome::Fail, Outcome::Fail);
    let corpus = name("validator:corpus");
    fleet.linux.config.revert.preflight_checks = vec![corpus.clone()];
    let work = &fleet.world.work;
    work.set_outcome(&commit(EXCLUDED), &corpus, Outcome::Fail);
    fleet.exclude();
    let record = fleet.active();
    assert_eq!(record.pin.head, commit(FIX));
    let conflict = record.exclusion_conflict.unwrap();
    assert!(conflict.reason.contains("validator:corpus"));
    assert!(!conflict.reason.contains("lint"), "{}", conflict.reason);
}
