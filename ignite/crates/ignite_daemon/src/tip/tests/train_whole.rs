//! A canonical verifier's sweeps of `master` list a family whose whole listing is costly once in
//! 12 hours. Its other sweeps, a helper's and a train's rounds list only edited files. `zeta` stands for the game's recordings, whose listing
//! plays every card.

use std::collections::BTreeSet;

use super::deferred::{promoting, ran_at, ship};
use super::*;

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

/// The costly families that the rounds of a second train, which edits `new` and is cut
/// `after_h` hours after the whole listing, listed in part.
fn train_lists(after_h: f64) -> BTreeSet<String> {
    let (fleet, mut verifier) = swept();
    let cut = commit("cccc011");
    let work = &fleet.world.work;
    work.add_landing("TK.3", &["cccc011"], &["src/new"]);
    work.set_checks(&cut, vec![card("new", '2')]);
    fleet.world.land(&cut);
    candidate_round::accept(&fleet.db.lock().unwrap(), &cut, NOW, false).unwrap();
    fleet.world.clock.advance(after_h * HOUR);
    let before = work.listed_partly.lock().unwrap().len();
    verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert_eq!(fleet.active().cut, cut);
    assert!(!ran_at(&fleet, "cccc011", 0).is_empty());
    let listings = work.listed_partly.lock().unwrap();
    listings[before..].iter().flatten().cloned().collect()
}

#[test]
fn a_trains_round_lists_what_it_edits_until_the_whole_listing_is_18_hours_old() {
    assert_eq!(train_lists(17.0), ["zeta".to_owned()].into());
    assert!(train_lists(18.0).is_empty());
}
