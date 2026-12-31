//! A canonical verifier's sweeps of `master` list a family whose whole listing is costly once in
//! 12 hours. Its other sweeps, a helper's and a budgeted train's rounds list only edited files. A
//! train's first generation can list it whole after its verdicts are posted. `zeta` stands for the game's recordings, whose listing plays every card.

use std::collections::BTreeSet;
use std::sync::mpsc;
use std::time::Duration;

use super::deferred::{promoting, ran_at, round, ship};
use super::selection::scored;
use super::*;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VerdictAges};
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

/// A second train, which edits `new`, cut `after_h` hours after the whole listing. The `windows`
/// verifier has to pass it too, so it does not ship as soon as this machine has.
fn second_train(after_h: f64) -> (Fleet, TipVerifier) {
    let (mut fleet, verifier) = swept();
    fleet.linux.config.train.verify_minutes = 600;
    let policy = Policy::from_config(&fleet.linux.config);
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    fleet.world.clock.advance(after_h * HOUR);
    let cards = vec![card("new", '2'), card("old", '3')];
    cut(&fleet, "cccc011", "new", cards);
    (
        fleet,
        verifier.renewing_claims_every(Duration::from_millis(1)),
    )
}

/// How many whole listings of `zeta` a round of the train makes, and how the round ends.
fn wholes(fleet: &Fleet, verifier: &mut TipVerifier) -> (usize, TipOutcome) {
    let work = &fleet.world.work;
    let before = work.listed_partly.lock().unwrap().len();
    let (tip, outcome) = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert_eq!(tip, fleet.active().pin.head);
    let families = work.listed_families.lock().unwrap();
    let partly = work.listed_partly.lock().unwrap();
    let whole = families[before..]
        .iter()
        .zip(&partly[before..])
        .filter(|(listed, partly)| listed.contains("zeta") && !partly.contains("zeta"));
    (whole.count(), outcome)
}

/// Runs `round` in a thread and `during` once it lists a costly family whole. Only a stop ends
/// that listing.
fn while_it_lists_whole(
    fleet: &Fleet,
    verifier: &mut TipVerifier,
    during: impl FnOnce(),
) -> TipOutcome {
    let (began, listing) = mpsc::channel();
    let work = fleet.world.work.clone();
    let hooked = work.clone();
    *work.before_whole.lock().unwrap() = Some(Arc::new(move || {
        hooked.before_whole.lock().unwrap().take();
        began.send(()).unwrap();
        gives_way::wait_for_the_stop();
    }));
    let activity = gives_way::activity(fleet);
    let outcome = std::thread::scope(|threads| {
        let round = threads.spawn(|| {
            let _entered = activity.enter();
            round(fleet, verifier)
        });
        listing.recv_timeout(Duration::from_secs(60)).unwrap();
        during();
        fleet.world.clock.advance(120.0);
        round.join().unwrap()
    });
    assert!(!activity.stop_requested(), "the round answers for itself");
    outcome
}

#[test]
fn a_first_generation_lists_every_card_once_the_last_whole_listing_is_18_hours_old() {
    for (after_h, whole) in [(17.0, 0), (18.0, 1)] {
        let (fleet, mut verifier) = second_train(after_h);
        let round = wholes(&fleet, &mut verifier);
        assert_eq!(round, (whole, TipOutcome::TrainChecked), "{after_h} hours");
        // The whole listing gives the train nothing more to run.
        assert_eq!(ran_at(&fleet, "cccc011", 0), [name("zeta:new")]);
    }
}

/// Train 58 waited 37 minutes for a whole listing before it could run its 128 checks.
#[test]
fn a_round_posts_its_verdicts_before_a_due_whole_listing_ends() {
    let (fleet, mut verifier) = second_train(18.0);
    let pin = Arc::new(Mutex::new(None));
    let (db, posted) = (fleet.db.clone(), pin.clone());
    *fleet.world.work.before_whole.lock().unwrap() = Some(Arc::new(move || {
        let db = db.lock().unwrap();
        let active = journal::status(&db).unwrap().active.unwrap();
        let evidence = journal::evidence(&db, &active.pin).unwrap();
        *posted.lock().unwrap() = Some(evidence);
    }));
    assert_eq!(wholes(&fleet, &mut verifier).0, 1);
    let evidence = pin.lock().unwrap().take().expect("a whole listing");
    assert_eq!(evidence.len(), 1);
    assert_eq!(evidence[0].platform, Os::Linux);
    let passed: Vec<_> = evidence[0].passed.iter().map(|key| &key.check).collect();
    assert_eq!(passed, [&name("zeta:new")]);
}

#[test]
fn a_whole_listing_after_a_round_ends_when_the_train_needs_the_machine() {
    let (fleet, mut verifier) = second_train(18.0);
    let outcome = while_it_lists_whole(&fleet, &mut verifier, || {
        let mut peer = fleet.world.verifier().with_host("windows");
        peer.verify(&fleet.windows, &commit("cccc011")).unwrap();
        assert_eq!(fleet.active().phase, Phase::Promoting);
    });
    assert_eq!(outcome, TipOutcome::TrainChecked);
    ship_at(&fleet, &mut verifier, "cccc011");
}

/// The repair of train 58 began its third generation 18.4 hours after the last whole listing.
#[test]
fn a_repair_generation_never_lists_a_family_whole() {
    for after_h in [17.0, 18.0, 48.0] {
        let (mut fleet, mut verifier) = swept();
        fleet.linux.config.train.verify_minutes = 600;
        fleet.world.clock.advance(after_h * HOUR);
        let cards = vec![card("new", '2'), card("old", '3')];
        cut(&fleet, "cccc011", "new", cards);
        let broken = name("zeta:new");
        let work = fleet.world.work.clone();
        work.set_outcome(&commit("cccc011"), &broken, Outcome::Fail);
        let (whole, outcome) = wholes(&fleet, &mut verifier);
        assert_eq!(
            whole, 0,
            "a train that needs a repair does not ship this head"
        );
        assert!(matches!(outcome, TipOutcome::Failed { .. }), "{outcome:?}");

        let now = fleet.world.clock.now();
        let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, now);
        work.add_landing("TK.4", &[head.as_str()], &["src/next"]);
        work.set_checks(&head, vec![card("new", '4'), card("old", '4')]);
        let round = wholes(&fleet, &mut verifier);
        assert_eq!(fleet.active().pin.generation, 2);
        assert_eq!(round, (0, TipOutcome::TrainChecked), "{after_h} hours");
        assert_eq!(ran_at(&fleet, head.as_str(), 0), [name("zeta:new")]);
    }
}

/// Trains that leave no time for a sweep list every card again after 3 hours, before the 24-hour
/// verdict bound. A sweep does not count a train's listing: it lists every card itself, and runs
/// `old`, whose inputs changed and which no train ran.
#[test]
fn a_trains_whole_listing_serves_the_trains_after_it_for_3_hours_and_no_sweep() {
    for (after_h, whole) in [(2.9, 0), (3.0, 1)] {
        let (fleet, mut verifier) = second_train(18.0);
        let pass_elsewhere = |sha: &str| {
            let mut peer = fleet.world.verifier().with_host("windows");
            peer.verify(&fleet.windows, &commit(sha)).unwrap();
        };
        assert_eq!(wholes(&fleet, &mut verifier).0, 1);
        pass_elsewhere("cccc011");
        ship_at(&fleet, &mut verifier, "cccc011");
        fleet.world.clock.advance(after_h * HOUR);
        cut(
            &fleet,
            "cccc012",
            "new",
            vec![card("new", '5'), card("old", '3')],
        );
        // The machine's store of listings holds the time, so a restart does not lose it.
        let mut verifier = fleet.local();
        assert_eq!(wholes(&fleet, &mut verifier).0, whole, "{after_h} hours");
        pass_elsewhere("cccc012");
        ship_at(&fleet, &mut verifier, "cccc012");
        assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
        assert!(partly(&fleet).is_empty());
        let ran = ran_at(&fleet, "cccc012", 0);
        assert_eq!(ran, [name("zeta:new"), name("zeta:old")]);
    }
}

/// On December 28, 2026 trains stopped four whole listings, and the next sweep of a newer
/// `master` started again with the first card. A sweep now goes on at the `master` it began
/// with, for 12 hours, even in a new process.
///
/// On December 30 `client-autoplay` had waited longer than the costly family. The sweeps went back
/// to the earlier `master` and left the listing out there, round after round, while the shipped
/// `master` went unswept. The overdue families now run at the shipped `master` first.
#[test]
fn a_whole_listing_that_a_train_stops_is_finished_after_a_newer_master_arrives() {
    for (later_h, resumes, overdue) in [
        (0.0, true, false),
        (12.0, false, false),
        (0.0, true, true),
    ] {
        let (fleet, verifier) = swept();
        let path = ignite_core::test_files::temp_dir().join(format!(
            "ignite-unfinished-listing-{resumes}-{overdue}-{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let open = || ignite_store::local::open(&path).unwrap();
        let mut verifier = verifier
            .with_memory(open())
            .renewing_claims_every(Duration::from_millis(1));
        fleet.world.clock.advance(12.0 * HOUR);
        let earlier = commit("cccc010");
        cut(&fleet, "cccc010", "new", vec![card("new", '1')]);
        assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
        ship_at(&fleet, &mut verifier, "cccc010");
        let outcome = while_it_lists_whole(&fleet, &mut verifier, || {
            cut(&fleet, "cccc011", "new", vec![card("new", '2')]);
            // The next train is cut at the 6-hour boundary.
            fleet.world.clock.advance(6.0 * HOUR);
        });
        assert!(matches!(outcome, TipOutcome::Superseded { .. }));

        let mut verifier = fleet.local().with_memory(open());
        assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
        ship_at(&fleet, &mut verifier, "cccc011");
        fleet.world.clock.advance(later_h * HOUR);
        let next = |verifier: &mut TipVerifier| {
            let (tip, outcome) = verifier.round(&fleet.linux, 0).unwrap().unwrap();
            assert!(matches!(outcome, TipOutcome::Swept { .. }), "{outcome:?}");
            (tip, partly(&fleet).is_empty())
        };
        if overdue {
            measure(&fleet, &[("unit", 30.0), ("zeta", 2.0)]);
            assert_eq!(next(&mut verifier).0, commit("cccc011"));
        }
        if resumes {
            assert_eq!(next(&mut verifier), (earlier, true));
        }
        assert_eq!(next(&mut verifier), (commit("cccc011"), !resumes));
        assert!(!due(&fleet, &verifier));
        let _ = std::fs::remove_file(&path);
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

/// Stores the hub's measure of how many hours ago each family's oldest verdict was.
fn measure(fleet: &Fleet, hours: &[(&str, f64)]) {
    let measured_at = fleet.world.clock.now();
    let families = hours
        .iter()
        .map(|(family, hours)| FamilyVerdictAge {
            family: (*family).to_owned(),
            check: name(&format!("{family}:oldest")),
            newest: measured_at.plus_seconds(-hours * HOUR),
            checks: 1,
        })
        .collect();
    let ages = VerdictAges {
        measured_at,
        families,
    };
    let body = serde_json::to_string(&ages).unwrap();
    let sql = "INSERT OR REPLACE INTO meta(key, value) VALUES ('family_verdict_ages', ?1)";
    fleet.db.lock().unwrap().execute(sql, [body]).unwrap();
}

/// On December 30, 2026 the listing of `script` took 78 of the 86 minutes of a sweep that ran no
/// check, while `client-interface` went over 24 hours without a verdict.
#[test]
fn a_family_that_waited_longer_runs_before_a_costly_family_is_listed() {
    for (listed_h, unit_h, zeta_h, postponed) in [
        (12.0, 20.0, 14.0, true),
        (12.0, 14.0, 20.0, false),
        (12.0, 8.0, 2.0, false),
        // The hub dates `zeta` by the few checks a train listed. Its last whole listing is older.
        (12.0, 13.0, 2.0, true),
        (14.0, 13.0, 2.0, false),
    ] {
        let (fleet, mut verifier) = swept();
        fleet.world.clock.advance(listed_h * HOUR);
        let checks = vec![check("edited", '7'), card("old", '8')];
        let unit = checks[0].check.clone();
        advance(&fleet, "cccc011", "new", checks);
        measure(&fleet, &[("unit", unit_h), ("zeta", zeta_h)]);
        let before = fleet.world.work.runs().len();
        if postponed {
            assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
            assert_eq!(ran_at(&fleet, "cccc011", before), [unit]);
            // The hub has not measured the waits again, and the next round lists `zeta` anyway.
            assert_eq!(sweep(&fleet, &mut verifier), (1, vec![]));
        } else {
            assert_eq!(sweep(&fleet, &mut verifier), (2, vec![]));
        }
        assert!(partly(&fleet).is_empty());
        assert!(ran_at(&fleet, "cccc011", before).contains(&name("zeta:old")));
        assert!(!due(&fleet, &verifier));
    }
}

/// On December 30, 2026 the sweeps ran `oracle` and `client-interface`, over 500,000 checks, until
/// trains ended them. `rust` and two smaller families had waited an hour or two less, never ran
/// and went over 24 hours without a verdict.
#[test]
fn a_cheap_overdue_family_runs_before_an_expensive_one_that_waited_longer() {
    for (unit_seconds, unit_h, unit_first) in [
        (5.0, 14.0, true),
        // Over a tenth of the work, but under two CPU-hours: what `client-corpus-coverage` needed
        // beside `oracle` and `client-interface` that day.
        (3_720.0, 14.0, true),
        // Too much of the work to run ahead of the family that has waited longest.
        (10_000.0, 14.0, false),
        // Within half the bound, so nothing hurries it.
        (5.0, 8.0, false),
    ] {
        let (fleet, expensive, old) = promoting();
        let mut verifier = fleet.local();
        ship(&fleet, &mut verifier);
        {
            let mut scoring = fleet.world.work.scoring.lock().unwrap();
            for record in &mut scoring.as_mut().unwrap().checks {
                let (check, seconds) = if record.check == expensive.check {
                    (&expensive, unit_seconds)
                } else if record.check == old.check {
                    (&old, 31_440.0)
                } else {
                    continue;
                };
                *record = scored(check, 0.05, seconds);
                let long_ago = fleet.world.clock.now().plus_seconds(-30.0 * HOUR);
                record.last_result = Some(long_ago);
            }
        }
        measure(&fleet, &[("unit", unit_h), ("zeta", 20.0)]);
        let before = fleet.world.work.runs().len();
        round(&fleet, &mut verifier);
        let expected = if unit_first {
            [expensive.check, old.check]
        } else {
            [old.check, expensive.check]
        };
        assert_eq!(ran_at(&fleet, CUT, before), expected);
    }
}
