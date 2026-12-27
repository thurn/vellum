//! A canonical verifier's sweeps of `master` list a family whose whole listing is costly once in
//! 12 hours. Its other sweeps, a helper's and a budgeted train's rounds list only edited files. `zeta`
//! stands for the game's recordings, whose listing plays every card.

use std::collections::BTreeSet;

use super::deferred::{promoting, ran_at, round, ship};
use super::*;
use ignite_core::traits::Clock;

const HOUR: f64 = 3600.0;

/// A check of `zeta` that reads `src/<text>`, at a hash of its own.
fn card(text: &str, hash: char) -> TipCheck {
    let mut check = check(text, hash);
    check.check = name(&format!("zeta:{text}"));
    check.key.check = check.check.clone();
    check.family = "zeta".to_owned();
    check
}

/// Ships a train and sweeps its `master`, which lists the costly `zeta` whole.
fn swept() -> (Fleet, TipVerifier) {
    let (fleet, _, _) = promoting();
    let zeta: BTreeSet<String> = ["zeta".to_owned()].into();
    *fleet.world.work.costly.lock().unwrap() = zeta;
    *fleet.world.work.exact_landing_ranges.lock().unwrap() = true;
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    assert_eq!(sweep(&fleet, &mut verifier), (2, vec![]));
    assert!(partly(&fleet).is_empty());
    (fleet, verifier)
}

/// Promotes the verified train at `sha`.
fn ship_at(fleet: &Fleet, verifier: &mut TipVerifier, sha: &str) {
    assert_eq!(round(fleet, verifier), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), commit(sha));
    assert_eq!(round(fleet, verifier), TipOutcome::Recovered);
}

/// Moves `master` to `sha`, whose landing edits `src/<card>` and at which `checks` are listed.
fn advance(fleet: &Fleet, sha: &str, card: &str, checks: Vec<TipCheck>) {
    let path = format!("src/{card}");
    fleet.world.work.add_landing("TK.3", &[sha], &[&path]);
    fleet.world.work.set_checks(&commit(sha), checks);
    for branch in ["staging", "master"] {
        fleet.world.git.set_tip(branch, commit(sha));
    }
}

/// Whether a sweep of the shipped `master` is due.
fn due(fleet: &Fleet, verifier: &TipVerifier) -> bool {
    let master = fleet.world.master();
    verifier.sweep_target(&fleet.linux, &master).is_some()
}

/// Sweeps the shipped `master`, as the round that finds no train does.
fn sweep(fleet: &Fleet, verifier: &mut TipVerifier) -> (u32, Vec<CheckName>) {
    assert!(due(fleet, verifier));
    sweep_on(fleet, &fleet.linux, verifier)
}

fn sweep_on(fleet: &Fleet, ctx: &Context, verifier: &mut TipVerifier) -> (u32, Vec<CheckName>) {
    let mut tally = crate::tip::meter::Tally::default();
    let master = fleet.world.master();
    match verifier.metered_sweep(ctx, &master, &mut tally) {
        Ok(TipOutcome::Swept { ran, failed }) => (ran, failed),
        other => panic!("not a sweep: {other:?}"),
    }
}

/// The families the last listing held in part.
fn partly(fleet: &Fleet) -> BTreeSet<String> {
    let listings = fleet.world.work.listed_partly.lock().unwrap();
    listings.last().unwrap().clone()
}

#[test]
fn a_sweep_lists_only_the_edited_cards_until_the_whole_listing_is_12_hours_old() {
    let (fleet, mut verifier) = swept();
    let cards = vec![card("old", '1'), card("new", '2')];
    fleet.world.clock.advance(HOUR);
    let before = fleet.world.work.runs().len();
    advance(&fleet, "cccc011", "new", cards);
    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    assert_eq!(partly(&fleet), ["zeta".to_owned()].into());
    assert_eq!(ran_at(&fleet, "cccc011", before), [name("zeta:new")]);
    // Nothing is due at this `master` until the family is to be listed whole again.
    fleet.world.clock.advance(10.0 * HOUR);
    assert!(!due(&fleet, &verifier));

    fleet.world.clock.advance(HOUR);
    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    assert!(partly(&fleet).is_empty());
    let ran = ran_at(&fleet, "cccc011", before);
    assert_eq!(ran, [name("zeta:new"), name("zeta:old")]);
    assert!(!due(&fleet, &verifier));
}

/// The memory outlives the process that ran the sweep.
#[test]
fn a_restarted_verifier_remembers_the_whole_listing() {
    let (fleet, verifier) = swept();
    let path = ignite_core::test_files::temp_dir()
        .join(format!("ignite-whole-listing-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let open = || ignite_store::local::open(&path).unwrap();
    let mut verifier = verifier.with_memory(open());
    advance(
        &fleet,
        "cccc011",
        "new",
        vec![card("old", '1'), card("new", '2')],
    );
    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    let mut restarted = fleet.local().with_memory(open());
    assert!(!due(&fleet, &restarted));
    advance(
        &fleet,
        "cccc012",
        "new",
        vec![card("old", '1'), card("new", '3')],
    );
    assert_eq!(sweep(&fleet, &mut restarted), (1, vec![]));
    assert_eq!(partly(&fleet), ["zeta".to_owned()].into());
    let _ = std::fs::remove_file(&path);
}

/// `zeta:old` breaks at `cccc011`, whose sweep lists only `zeta:new`. The next whole listing
/// finds it at `cccc012`, and the search starts at the last `master` swept whole, not at
/// `cccc011`, where the check already failed.
#[test]
fn a_failure_a_whole_sweep_finds_is_traced_past_the_partial_sweeps() {
    let (fleet, mut verifier) = swept();
    let old = |hash| {
        let mut old = card("old", hash);
        old.inputs = vec!["src/rules".to_owned(), "src/old".to_owned()].into();
        old
    };
    advance(&fleet, "cccc011", "rules/a", vec![card("new", '2')]);
    // The edit to the rules reaches `old` without editing its card.
    assert_eq!(sweep(&fleet, &mut verifier), (0, vec![]));
    fleet.world.clock.advance(12.0 * HOUR);
    advance(&fleet, "cccc012", "new", vec![old('4'), card("new", '3')]);
    let broken = name("zeta:old");
    for sha in ["cccc011", "cccc012"] {
        let work = &fleet.world.work;
        work.set_outcome(&commit(sha), &broken, Outcome::Fail);
    }
    assert_eq!(sweep(&fleet, &mut verifier), (2, vec![broken.clone()]));
    // The failure is filed at once, and again with what the search found.
    let filed = fleet.world.hub.regressions();
    assert!(filed.iter().all(|r| r.check == broken), "{filed:?}");
    let found = filed.last().unwrap();
    assert_eq!(found.first_bad, commit("cccc011"));
    assert_eq!(found.search, Some(CulpritSearch::Bisected { runs: 3 }));
}

/// Two sweeps in a row list each edited card once, not every card edited since the whole listing.
#[test]
fn a_sweep_leaves_out_the_cards_an_earlier_sweep_listed() {
    let (fleet, mut verifier) = swept();
    advance(&fleet, "cccc011", "new", vec![card("new", '2')]);
    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    // `new` has another hash here, but no card file of its was edited since `cccc011`.
    let cards = vec![card("new", '3'), card("next", '4')];
    advance(&fleet, "cccc012", "next", cards);
    let before = fleet.world.work.runs().len();
    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    assert_eq!(ran_at(&fleet, "cccc012", before), [name("zeta:next")]);
}

/// The whole listings of a helper repeated the canonical verifier's, and ran into the hang limit.
#[test]
fn a_helper_never_lists_a_costly_family_whole() {
    let (fleet, helper) = super::helpers::fleet(true);
    *fleet.world.work.costly.lock().unwrap() = ["zeta".to_owned()].into();
    let master = fleet.world.master();
    fleet.world.work.set_checks(&master, vec![card("old", '1')]);
    let work = fleet.world.work.clone();
    let mut verifier = TipVerifier::new(work, "test").with_host(super::helpers::HELPER);
    assert_eq!(sweep_on(&fleet, &helper, &mut verifier), (0, vec![]));
    assert_eq!(partly(&fleet), ["zeta".to_owned()].into());
    fleet.world.clock.advance(48.0 * HOUR);
    assert!(verifier.sweep_target(&helper, &master).is_none());
}

/// Cuts a train at `sha`, whose landing edits `src/<card>` and at which `checks` are listed.
fn cut(fleet: &Fleet, sha: &str, card: &str, checks: Vec<TipCheck>) {
    let tip = commit(sha);
    let path = format!("src/{card}");
    fleet.world.work.add_landing("TK.3", &[sha], &[&path]);
    fleet.world.work.set_checks(&tip, checks);
    fleet.world.land(&tip);
    candidate_round::accept(&fleet.db.lock().unwrap(), &tip, NOW, false).unwrap();
}

/// The costly families that `verifier`'s next round, which must be the train's, lists in part,
/// and how it ended.
fn round_lists(fleet: &Fleet, verifier: &mut TipVerifier) -> (BTreeSet<String>, TipOutcome) {
    let work = &fleet.world.work;
    let before = work.listed_partly.lock().unwrap().len();
    let (tip, outcome) = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert_eq!(tip, fleet.active().pin.head);
    let listings = work.listed_partly.lock().unwrap();
    let partly = listings[before..].iter().flatten().cloned().collect();
    (partly, outcome)
}

/// The costly families that the rounds of a second train, which edits `new` and is cut
/// `after_h` hours after the whole listing, listed in part.
fn train_lists(after_h: f64) -> BTreeSet<String> {
    let (fleet, mut verifier) = swept();
    cut(&fleet, "cccc011", "new", vec![card("new", '2')]);
    fleet.world.clock.advance(after_h * HOUR);
    let (partly, _) = round_lists(&fleet, &mut verifier);
    assert_eq!(fleet.active().cut, commit("cccc011"));
    assert!(!ran_at(&fleet, "cccc011", 0).is_empty());
    partly
}

#[test]
fn a_trains_round_lists_what_it_edits_until_the_whole_listing_is_18_hours_old() {
    assert_eq!(train_lists(17.0), ["zeta".to_owned()].into());
    assert!(train_lists(18.0).is_empty());
}

/// Generation 1 lists every card and finds `old` broken, which the train does not edit. The
/// daemon then restarts and generation 2 begins. It lists the edited cards and `old`, whose
/// failure still holds the train, and not every card again.
#[test]
fn a_later_generation_reuses_the_trains_whole_listing_and_still_runs_what_failed() {
    let (mut fleet, mut verifier) = swept();
    fleet.linux.config.train.verify_minutes = 600;
    fleet.world.clock.advance(18.0 * HOUR);
    let cards = |hash| vec![card("new", hash), card("old", hash), card("rest", hash)];
    cut(&fleet, "cccc011", "new", cards('2'));
    let broken = name("zeta:old");
    let work = fleet.world.work.clone();
    work.set_outcome(&commit("cccc011"), &broken, Outcome::Fail);
    let (partly, outcome) = round_lists(&fleet, &mut verifier);
    assert!(partly.is_empty());
    assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");

    let now = fleet.world.clock.now();
    let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, now);
    work.add_landing("TK.4", &[head.as_str()], &["src/next"]);
    work.set_checks(&head, cards('3'));
    let (partly, outcome) = round_lists(&fleet, &mut fleet.local());
    assert_eq!(fleet.active().pin.generation, 2);
    assert_eq!(partly, ["zeta".to_owned()].into());
    assert_eq!(outcome, TipOutcome::TrainChecked);
    let mut ran = ran_at(&fleet, head.as_str(), 0);
    ran.sort();
    assert_eq!(ran, [name("zeta:new"), broken]);
}

/// With no sweep for 18 hours, a train lists every card. The next train, 2.5 hours later,
/// lists only the card it edits, at that card's new inputs. The sweep after it still lists every
/// card and runs `old`, whose inputs changed too, 20.5 hours after the last sweep.
#[test]
fn the_next_train_reuses_a_trains_whole_listing_and_the_sweep_after_it_does_not() {
    let (mut fleet, mut verifier) = swept();
    fleet.linux.config.train.verify_minutes = 600;
    fleet.world.clock.advance(18.0 * HOUR);
    cut(
        &fleet,
        "cccc011",
        "new",
        vec![card("new", '2'), card("old", '1')],
    );
    assert!(round_lists(&fleet, &mut verifier).0.is_empty());
    ship_at(&fleet, &mut verifier, "cccc011");

    fleet.world.clock.advance(2.5 * HOUR);
    let cards = vec![card("new", '3'), card("old", '4')];
    cut(&fleet, "cccc012", "new", cards);
    let mut verifier = fleet.local();
    let (partly, outcome) = round_lists(&fleet, &mut verifier);
    assert_eq!(partly, ["zeta".to_owned()].into());
    assert_eq!(outcome, TipOutcome::TrainChecked);
    assert_eq!(ran_at(&fleet, "cccc012", 0), [name("zeta:new")]);
    ship_at(&fleet, &mut verifier, "cccc012");

    assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
    assert!(self::partly(&fleet).is_empty());
    let ran = ran_at(&fleet, "cccc012", 0);
    assert_eq!(ran, [name("zeta:new"), name("zeta:old")]);
}

/// Trains that leave no time for a sweep list every card again after 3 hours, before the 24-hour
/// verdict bound.
#[test]
fn a_trains_whole_listing_serves_the_trains_after_it_for_3_hours() {
    for (after_h, whole) in [(2.9, false), (3.0, true)] {
        let (fleet, mut verifier) = swept();
        fleet.world.clock.advance(18.0 * HOUR);
        cut(&fleet, "cccc011", "new", vec![card("new", '2')]);
        assert!(round_lists(&fleet, &mut verifier).0.is_empty());
        ship_at(&fleet, &mut verifier, "cccc011");
        fleet.world.clock.advance(after_h * HOUR);
        cut(&fleet, "cccc012", "new", vec![card("new", '3')]);
        let (partly, _) = round_lists(&fleet, &mut verifier);
        assert_eq!(partly.is_empty(), whole, "after {after_h} hours");
    }
}

/// A change to shared code can break an unedited card even right after a successful sweep.
#[test]
fn full_validation_blocks_promotion_when_an_unedited_card_fails() {
    let (mut fleet, mut verifier) = swept();
    let master = fleet.world.master();
    fleet.linux.config.train.verify_minutes = 0;
    fleet.linux.config.train.deadline_minutes = 0;
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    // Reach the next cut while the previous whole listing is still recent.
    fleet.world.clock.advance(6.0 * HOUR);
    let broken = name("zeta:old");
    cut(
        &fleet,
        "cccc011",
        "new",
        vec![card("new", '2'), card("old", '3')],
    );
    fleet
        .world
        .work
        .set_outcome(&commit("cccc011"), &broken, Outcome::Fail);
    let (partly, outcome) = round_lists(&fleet, &mut verifier);
    assert!(partly.is_empty());
    assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");
    assert!(ran_at(&fleet, "cccc011", 0).contains(&broken));
    assert_eq!(fleet.world.master(), master);
}

/// The reviewed configuration asks for full validation while a train is running. The hub keeps
/// that train's budget, so its verifier must too, and the next train is the first under the
/// new one.
#[test]
fn full_validation_published_during_a_train_starts_with_the_next_cut() {
    let (mut fleet, mut verifier) = swept();
    let publish = |fleet: &Fleet| {
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    };
    fleet.linux.config.train.verify_minutes = 30;
    fleet.linux.config.train.deadline_minutes = 150;
    publish(&fleet);
    fleet.world.clock.advance(6.0 * HOUR);
    cut(&fleet, "cccc011", "new", vec![card("new", '2')]);
    verifier.next_candidate(&fleet.linux).unwrap();
    let pin = fleet.active().pin;

    fleet.linux.config.train.verify_minutes = 0;
    fleet.linux.config.train.deadline_minutes = 0;
    publish(&fleet);
    assert_eq!(fleet.active().pin, pin);
    let budget = |fleet: &Fleet| {
        let mut ctx = fleet.linux.clone();
        crate::manifests::keep_train_budget(&fleet.linux, &mut ctx.config);
        let train = ctx.config.train;
        (train.verify_minutes, train.deadline_minutes)
    };
    assert_eq!(budget(&fleet), (30, 150));

    assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
    ship_at(&fleet, &mut verifier, "cccc011");
    fleet.world.clock.advance(6.0 * HOUR);
    cut(&fleet, "cccc012", "new", vec![card("new", '3')]);
    verifier.next_candidate(&fleet.linux).unwrap();
    assert_ne!(fleet.active().pin.train, pin.train);
    assert_eq!(budget(&fleet), (0, 0));
    let stored = candidate_round::policy(&fleet.db.lock().unwrap()).unwrap();
    assert!(stored.unwrap().full_train);
}
