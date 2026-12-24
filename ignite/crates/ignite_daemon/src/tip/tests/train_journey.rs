//! Three consecutive trains over one journal, one clock and one scripted remote. The first
//! train fails, so its landing is deferred and kept on staging, while a delayed host, extra
//! staging landings and a restarted promotion complicate it. The second train starts at a
//! missed boundary. The third ships only the repaired landing.

use super::*;
use ignite_core::config::Rules;
use ignite_core::tipround::shared::train::BranchDisposition;
use ignite_core::traits::Clock;
use ignite_hub::upkeep::freeze;

const BASE: &str = "aaaa000";
const UNDO: &str = "eeee004";
const SECOND_UNDO: &str = "ee0e004";
const HOUR: f64 = 3600.;

impl Fleet {
    fn frozen(&self) -> bool {
        let rules = Rules {
            freeze_after_hours: 12.0,
            ..Rules::default()
        };
        let mut db = self.db.lock().unwrap();
        let now = self.world.clock.now();
        freeze::pass(&mut db, &rules, now).unwrap();
        ignite_store::hub::emergency::in_force(&db, now)
            .unwrap()
            .is_some()
    }
}

// One scenario, read top to bottom; splitting it would hide the order that matters.
#[allow(clippy::too_many_lines)]
#[test]
fn a_failed_first_train_ships_alone_and_only_its_repair_returns() {
    let fleet = Fleet::new();
    fleet.receipts();
    let tip = commit(CUT);
    let failing = check("a", 'a');
    fleet.world.work.set_checks(&tip, vec![failing.clone()]);
    fleet
        .world
        .work
        .set_outcome(&tip, &failing.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    let first = fleet.active().pin.train;
    let deadline = NOW.plus_seconds(2. * HOUR);
    assert_eq!(fleet.active().defer_at, Some(deadline));
    assert!(!fleet.frozen());

    // Staging takes two more landings during the repair window. The train keeps its cut, and
    // the failing host's late report does not move the deadline.
    fleet.world.clock.advance(HOUR);
    fleet.land("cccc002", false);
    fleet.world.clock.advance(HOUR / 2.);
    fleet.land("dddd003", false);
    // The delayed Windows host reports its own failure only now, which cannot move the
    // deadline either.
    fleet.peer().verify(&fleet.windows, &tip).unwrap();
    assert_eq!(fleet.active().defer_at, Some(deadline));
    assert_eq!(fleet.active().pin.head, tip);
    assert_eq!(fleet.world.git.tip(REF).unwrap(), tip);
    assert_eq!(
        journal::groups(&fleet.db.lock().unwrap(), first)
            .unwrap()
            .len(),
        1
    );

    // At the deadline the failing group is undone on the train, and staging, which has moved
    // on, refuses the revert, so staging keeps the landing under a priority-zero owner.
    fleet.world.clock.advance(HOUR / 2.);
    fleet.clean(UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    assert_eq!(fleet.undo_on_staging(), TipOutcome::Recovered);
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit("dddd003"));
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(UNDO));
    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.owner, ticket("TK.1"));
    assert_eq!(decision.train, BranchDisposition::Removed(commit(UNDO)));
    assert_eq!(decision.staging, BranchDisposition::Retained);

    // The Windows host is late, so the train has a verdict from Linux alone. That cannot
    // promote, however long it waits.
    let head = commit(UNDO);
    fleet.world.work.set_checks(&head, vec![check("a", 'f')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet.world.clock.advance(HOUR);
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert_eq!(fleet.world.master(), commit(BASE));
    let pushes = fleet.world.git.pushes().len();
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert_eq!(fleet.world.git.pushes().len(), pushes);

    // The promoter dies after it recorded its intent, and the push itself lands. A fresh
    // verifier recovers by observing master and never pushes again.
    let promote = fleet.interrupted(Operation::Promote, BASE, UNDO);
    assert!(fleet.local().round(&fleet.linux, 0).is_err());
    assert_eq!(fleet.world.git.pushes().len(), pushes);
    fleet.world.git.set_tip("master", promote.target);
    let staging = "dddd003";
    fleet.history(BASE, UNDO, &[CUT, UNDO]);
    fleet.history(UNDO, staging, &["cccc002", staging]);
    fleet.merge(staging, "abba001");

    // The train is still open when two scheduled boundaries pass, so only the newest is kept.
    fleet.world.clock.advance(8. * HOUR);
    assert_eq!(
        fleet.peer().round(&fleet.windows, 0).unwrap().unwrap().1,
        TipOutcome::Verified
    );
    assert_eq!(fleet.active().phase, Phase::Reconciling);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    fleet.complete();
    assert_eq!(fleet.world.master(), commit(UNDO));
    assert_eq!(fleet.world.git.tip("staging").unwrap(), commit("abba001"));
    assert_eq!(fleet.world.git.pushes().len(), pushes + 1);
    // The retained landing stays excluded until a verified replacement arrives.
    assert_eq!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .len(),
        1
    );

    // Neither landing that waited has shipped. The oldest waited eleven hours, so staging is
    // open, and an hour later the automatic freeze begins.
    assert!(!fleet.frozen());
    fleet.world.clock.advance(HOUR);
    assert!(fleet.frozen());
    {
        let mut landings = fleet.world.work.landings.lock().unwrap();
        landings.clear();
    }
    fleet
        .world
        .work
        .add_landing("TK.2", &["cccc002"], &["src/b"]);
    fleet
        .world
        .work
        .add_landing("TK.2", &["dddd003"], &["src/b"]);
    fleet.world.work.add_landing("join", &["abba001"], &[]);

    // The cut at the missed boundary takes the reconciled staging as of now, and takes both
    // waiting landings. It leaves out the original landing, whose exclusion applies again.
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let second = fleet.active();
    assert_ne!(second.pin.train, first);
    assert_eq!(second.cutoff, fleet.world.clock.now());
    assert_eq!(second.cut, commit("abba001"));
    let _ = selected;
    assert!(fleet.frozen(), "the second train does not lift the freeze");
    let groups = journal::groups(&fleet.db.lock().unwrap(), second.pin.train).unwrap();
    assert_eq!(
        groups.iter().map(|g| g.receipt.clone()).collect::<Vec<_>>(),
        [commit("cccc002"), commit("dddd003")]
    );

    // The exclusion is applied again, on the train only, because staging still holds the
    // landing. The train ships the two waiting landings without it, and reconciliation then
    // completes the frozen cohort, which lifts the freeze.
    fleet.world.git.set_commit_paths(&tip, &["src/a"]);
    fleet.clean(SECOND_UNDO);
    assert_eq!(fleet.recover(), TipOutcome::Recovered);
    let head = commit(SECOND_UNDO);
    assert_eq!(fleet.active().pin.head, head);
    fleet.world.work.set_checks(&head, vec![check("a", 'c')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet.peer().verify(&fleet.windows, &head).unwrap();
    fleet.ship();
    assert_eq!(fleet.world.master(), head);
    let joined = fleet.world.git.tip("staging").unwrap();
    assert!(!fleet.frozen());
    // The ledger gives no credit for the deferred acceptance and still lists it as waiting.
    let ledger = progress(&fleet);
    assert_eq!(ledger["data"]["accepted"], 0);
    assert_eq!(ledger["data"]["pending_acceptances"], 1);
    let train = &ledger["data"]["train"];
    assert_eq!(train["latest"]["phase"], "complete");
    assert_eq!(train["dispositions"][0]["excluded"], true);
    assert_eq!(train["dispositions"][0]["staging"], "retained");
    assert_eq!(train["dispositions"][0]["owner"], "TK.1");

    // The repaired landing arrives as a new receipt from the owner. Only it returns, and only
    // after the original failing check passes on it.
    let replacement = commit("aaaa007");
    fleet.later_cut(replacement.as_str(), true);
    let original = check("a", 'd');
    fleet.world.store(&original.key, Outcome::Pass, "m-1");
    fleet
        .world
        .work
        .set_checks(&replacement, vec![original.clone(), check("other", 'e')]);
    assert_eq!(fleet.recover(), TipOutcome::TrainChecked);
    fleet.peer().verify(&fleet.windows, &replacement).unwrap();
    fleet.ship();
    assert_eq!(fleet.world.master(), replacement);
    assert_ne!(joined, fleet.world.git.tip("staging").unwrap());
    assert!(
        journal::exclusions(&fleet.db.lock().unwrap())
            .unwrap()
            .is_empty()
    );
    // Credit arrives once, when the verified replacement reaches master.
    let ledger = progress(&fleet);
    assert_eq!(ledger["data"]["accepted"], 1);
    assert_eq!(ledger["data"]["pending_acceptances"], 0);
    let decision = &ledger["data"]["train"]["dispositions"][0];
    assert_eq!(decision["excluded"], false);
    assert_eq!(decision["verified_replacement"], replacement.as_str());

    // Every push went to master, staging or the train's own ref, never to a new branch.
    for (_, _, name) in fleet.world.git.pushes() {
        assert!(
            ["master", "staging", REF].contains(&name.as_str()),
            "{name}"
        );
    }
}

/// The ledger's `progress` part, as the hub serves it at the fleet's current time.
fn progress(fleet: &Fleet) -> serde_json::Value {
    let db = fleet.db.lock().unwrap();
    let ledger = ignite_hub::routes::ledger::ledger(&db, 72., None, fleet.world.clock.now());
    ledger["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["name"] == "progress")
        .unwrap()
        .clone()
}
