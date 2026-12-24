//! A train generation requires its forced checks and the best-valued others that fit in
//! `[train] verify_minutes`, and defers the rest, which the hub records but never waits for.

use super::*;
use crate::checks::Scoring;
use ignite_core::budget::DEFAULT_TIP_RATE;
use ignite_core::gate::{GateCheck, History};
use ignite_core::score::shares::Share;
use ignite_core::score::{BILLIONS_PER_CPU_SECOND, Cost};

/// A record for `check` with the given value, costing `seconds` CPU seconds.
pub(in crate::tip::tests) fn scored(check: &TipCheck, value: f64, seconds: f64) -> GateCheck {
    GateCheck {
        check: check.check.clone(),
        always: false,
        edited: false,
        inputs_changed: false,
        digest_changed: false,
        rule_changed: false,
        cached: false,
        history: Some(History {
            areas: std::collections::BTreeMap::new(),
            median_cost: Cost::Billions(seconds * BILLIONS_PER_CPU_SECOND),
        }),
        family_rate: 0.01,
        family_median_cost: Cost::Billions(100.0),
        family_startup: Cost::Billions(0.0),
        share: Some(Share {
            value,
            seconds,
            limit: seconds,
        }),
        needs: Vec::new(),
        group: None,
        regression: None,
        held: false,
        last_result: None,
    }
}

/// A fleet whose train is verified on Linux alone, selecting within `minutes`, with three
/// checks: a cheap one of high value, an expensive one of low value, and an expensive one
/// whose own file the train edits.
pub(in crate::tip::tests) fn fleet(minutes: u32) -> (Fleet, [TipCheck; 3]) {
    let mut fleet = Fleet::new();
    fleet.linux.config.candidate.budget_cpu_minutes = 180;
    fleet.linux.config.train.verify_minutes = minutes;
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    let checks = [
        check("cheap", 'a'),
        check("expensive", 'b'),
        check("edited", 'c'),
    ];
    // One minute at the default rate is 2,370 billion: the cheap check (17 billion) fits, and
    // either expensive one (3,400 billion) would pass it.
    const { assert!(60.0 * DEFAULT_TIP_RATE < 200.0 * BILLIONS_PER_CPU_SECOND) };
    let mut edited = scored(&checks[2], 0.0, 200.0);
    edited.edited = true;
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            scored(&checks[0], 5.0, 1.0),
            scored(&checks[1], 0.1, 200.0),
            edited,
        ],
    });
    (fleet, checks)
}

fn evidence(fleet: &Fleet) -> ignite_core::tipround::shared::train::Evidence {
    let pin = fleet.active().pin;
    journal::evidence_with_deferred(&fleet.db.lock().unwrap(), &pin)
        .unwrap()
        .into_iter()
        .find(|e| e.platform == Os::Linux)
        .unwrap()
}

/// Runs one train round on Linux, and returns its exit code. A round that records a failed
/// check still succeeds.
pub(in crate::tip::tests) fn verify(fleet: &Fleet) -> Exit {
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    verb.run(&fleet.linux, &request).exit
}

fn ran(fleet: &Fleet) -> Vec<CheckName> {
    let mut names: Vec<_> = fleet
        .world
        .work
        .runs()
        .into_iter()
        .flat_map(|run| run.2)
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn a_train_promotes_on_its_forced_and_top_valued_checks_and_records_the_rest_as_deferred() {
    let (fleet, [cheap, expensive, edited]) = fleet(1);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), expensive.clone(), edited.clone()]);
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert_eq!(ran(&fleet), [cheap.check.clone(), edited.check.clone()]);
    let evidence = evidence(&fleet);
    let mut required = evidence.required.clone();
    required.sort_by(|a, b| a.check.cmp(&b.check));
    assert_eq!(required, [cheap.key, edited.key]);
    assert_eq!(evidence.deferred, [expensive.key]);
    assert_eq!(*fleet.world.work.record_reads.lock().unwrap(), 1);
    let report = journal::report(&fleet.db.lock().unwrap(), None, NOW)
        .unwrap()
        .unwrap();
    let progress = &report.progress[0];
    assert_eq!(
        (progress.required, progress.passed, progress.deferred),
        (2, 2, 1)
    );
}

#[test]
fn without_a_verification_budget_every_listed_check_is_required() {
    let (fleet, checks) = fleet(0);
    fleet.world.work.set_checks(&commit(CUT), checks.to_vec());
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let evidence = evidence(&fleet);
    assert_eq!(evidence.required.len(), 3);
    assert!(evidence.deferred.is_empty());
}

/// The expensive check fails in generation 1, which a larger budget selected. Generation 2,
/// after the repair, has a budget that would drop it, but it stays an obligation and runs.
#[test]
fn a_check_that_failed_in_an_earlier_generation_stays_required() {
    let (mut fleet, [cheap, expensive, _]) = fleet(600);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), expensive.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &expensive.check, Outcome::Fail);
    verify(&fleet);
    assert_eq!(
        evidence(&fleet).failed,
        std::slice::from_ref(&expensive.key)
    );

    assert_eq!(fleet.active().phase, Phase::Repairing);
    let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, NOW);
    fleet.linux.config.train.verify_minutes = 1;
    let mut repaired = expensive.clone();
    repaired.key.hash = InputHash::new("d".repeat(64)).unwrap();
    fleet
        .world
        .work
        .set_checks(&head, vec![cheap.clone(), repaired.clone()]);
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    assert_eq!(evidence.pin.generation, 2);
    assert!(evidence.required.contains(&repaired.key), "{evidence:?}");
    assert!(evidence.deferred.is_empty());
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

/// Release train 27 (December 22) failed three checks. The repair of two of them moved the train
/// to generation 2, whose selection ran past the deadline, and the train shipped without running
/// the third, which train 28 then failed. Here `expensive` fails in generation 1 and the repair
/// does not touch it. Past the deadline generation 2 still runs it, and its failure holds the
/// train.
#[test]
fn past_the_deadline_a_failure_of_an_earlier_generation_still_holds_the_train() {
    let (mut fleet, [cheap, expensive, edited]) = fleet(600);
    fleet.linux.config.train.deadline_minutes = 30;
    republish(&fleet);
    let cut = commit(CUT);
    let checks = vec![cheap.clone(), expensive.clone(), edited.clone()];
    fleet.world.work.set_checks(&cut, checks.clone());
    fleet
        .world
        .work
        .set_outcome(&cut, &expensive.check, Outcome::Fail);
    verify(&fleet);
    assert_eq!(fleet.active().phase, Phase::Repairing);

    fleet.world.clock.advance(31.0 * 60.0);
    let now = ignite_core::traits::Clock::now(&*fleet.world.clock);
    let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, now);
    fleet.world.work.set_checks(&head, checks);
    fleet
        .world
        .work
        .set_outcome(&head, &expensive.check, Outcome::Fail);
    verify(&fleet);
    assert_ne!(fleet.active().phase, Phase::Promoting);
    let evidence = evidence(&fleet);
    assert_eq!(evidence.pin.generation, 2);
    assert_eq!(evidence.failed, [expensive.key], "{evidence:?}");
    assert_eq!(evidence.passed, [edited.key]);
    assert_eq!(evidence.deferred, [cheap.key]);
}

/// A check of `family` named `family:text`.
fn in_family(family: &str, text: &str, hash: char) -> TipCheck {
    let mut check = check(text, hash);
    check.family = family.to_owned();
    check.check = CheckName::new(format!("{family}:{text}")).unwrap();
    check.key.check = check.check.clone();
    check
}

/// A family of slow checks that never fail is listed first by name, yet the family of cheap
/// checks that often fail runs before it: the train runs batches in descending order of the
/// chance of catching a product defect per second.
#[test]
fn a_train_runs_the_family_that_catches_most_per_second_first() {
    let (fleet, _) = fleet(0);
    let slow = [in_family("aslow", "x", 'a'), in_family("aslow", "y", 'b')];
    let cheap = [in_family("zcheap", "x", 'c'), in_family("zcheap", "y", 'd')];
    let mut records: Vec<_> = slow.iter().map(|c| scored(c, 0.0, 200.0)).collect();
    records.extend(cheap.iter().map(|c| scored(c, 5.0, 1.0)));
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: records,
    });
    fleet
        .world
        .work
        .set_checks(&commit(CUT), slow.iter().chain(&cheap).cloned().collect());
    assert_eq!(verify(&fleet), Exit::Success);
    let order: Vec<String> = fleet
        .world
        .work
        .runs()
        .into_iter()
        .flat_map(|run| run.2)
        .map(|check| check.family().to_owned())
        .collect();
    assert_eq!(
        order.first().map(String::as_str),
        Some("zcheap"),
        "{order:?}"
    );
    assert_eq!(order.last().map(String::as_str), Some("aslow"), "{order:?}");
}

/// Train 5's macOS rounds each spent the whole budget again on top of the checks earlier rounds
/// had selected, because those were kept as forced at no cost: its forced count grew from 25,373
/// to 187,826 to 302,569 until every listed check was required. Here the first round selects
/// `mid` within the budget and leaves the forced `edited` check without a verdict. The second
/// round on the same head keeps `mid` and charges it to the budget, so `later`, which fits only
/// in a fresh budget, stays deferred.
#[test]
fn a_later_round_charges_the_checks_it_keeps_to_the_budget() {
    let (fleet, [cheap, _, edited]) = fleet(1);
    let mid = check("mid", 'd');
    let later = check("later", 'e');
    // The budget in CPU seconds: `mid` and `later` each take six tenths of it, so one fits
    // beside `cheap` and two do not.
    let budget = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 0.6 * budget));
    scoring.checks.push(scored(&later, 0.5, 0.6 * budget));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    let listed = vec![cheap.clone(), mid.clone(), later.clone(), edited.clone()];
    fleet.world.work.set_checks(&cut, listed);
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Incomplete);
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Verifying);
    assert_eq!(evidence(&fleet).deferred, std::slice::from_ref(&later.key));

    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Pass);
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    let mut required = evidence.required.clone();
    required.sort_by(|a, b| a.check.cmp(&b.check));
    assert_eq!(required, [cheap.key, edited.key, mid.key]);
    assert_eq!(evidence.deferred, [later.key]);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert!(!ran(&fleet).contains(&later.check));
}

/// Calls `act` once, when the Linux verifier starts the batches of `unit` in its next round.
fn during_the_next_round(fleet: &Fleet, act: impl Fn() + Send + Sync + 'static) {
    let once = std::sync::atomic::AtomicBool::new(false);
    let hook: fake::BeforeBatches = Arc::new(move || {
        if !once.swap(true, std::sync::atomic::Ordering::SeqCst) {
            act();
        }
    });
    fleet
        .world
        .work
        .before_batches
        .lock()
        .unwrap()
        .insert("unit".into(), hook);
}

/// [`verify`], with the verifier's memory kept in `memory` between rounds, as the daemon keeps
/// it.
fn verify_remembering(fleet: &Fleet, memory: &std::path::Path) -> Exit {
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    let verb = TipRoundVerb::new(
        fleet.world.work.clone(),
        "test",
        "local",
        Some(memory.to_owned()),
    );
    verb.run(&fleet.linux, &request).exit
}

/// Publishes the Linux verifier's train settings again, after a test changed them.
fn republish(fleet: &Fleet) {
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
}

/// The first round leaves `mid`, which it selected by value, and the forced `edited` without a
/// verdict, and the train then passes its deadline. Past the deadline the second round forces
/// only the mandatory set: `edited`, whose own file the train edits, runs again, `cheap` keeps
/// the verdict it has, and `mid` is deferred instead of kept, so the train ships what it has
/// proved.
#[test]
fn a_round_past_the_deadline_forces_only_the_mandatory_set() {
    let (mut fleet, [cheap, _, edited]) = fleet(60);
    fleet.linux.config.train.deadline_minutes = 30;
    republish(&fleet);
    let mid = check("mid", 'd');
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 1.0));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), mid.clone(), edited.clone()]);
    for unfinished in [&mid, &edited] {
        fleet
            .world
            .work
            .set_outcome(&cut, &unfinished.check, Outcome::Incomplete);
    }
    assert_eq!(verify(&fleet), Exit::Success);
    let first = evidence(&fleet);
    assert!(first.required.contains(&mid.key), "{first:?}");
    assert!(first.deferred.is_empty(), "{first:?}");

    fleet.world.clock.advance(31.0 * 60.0);
    fleet.world.work.runs.lock().unwrap().clear();
    for check in [&mid, &edited] {
        fleet
            .world
            .work
            .set_outcome(&cut, &check.check, Outcome::Pass);
    }
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    let mut required = evidence.required.clone();
    required.sort_by(|a, b| a.check.cmp(&b.check));
    assert_eq!(required, [cheap.key, edited.key]);
    assert_eq!(evidence.deferred, [mid.key]);
    assert_eq!(ran(&fleet), [edited.check]);
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

/// Release train 31's second generation (December 23) began past the deadline, required 133
/// checks and deferred 384,756. It scored every listed check first, which read the record of each
/// family from the hub and took 19.4 minutes. Here the train passes its deadline before its first
/// round, which requires only `edited`. No scoring names the `ui` family, whose one check is
/// deferred, so its record is never read. A protected check that is no longer listed brings the
/// family into the listing. The round still estimates the check it runs, which
/// takes four times that estimate, and measures that ratio for the rounds after it.
#[test]
fn a_round_past_the_deadline_scores_only_the_checks_it_runs() {
    let (mut fleet, [cheap, _, edited]) = fleet(60);
    fleet.linux.config.train.deadline_minutes = 30;
    fleet.linux.config.rules.protected = vec!["ui:gone".to_owned()];
    republish(&fleet);
    let memory =
        ignite_core::test_files::temp_dir().join(format!("train-late-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&memory);
    let deferred = in_family("ui", "scene", 'd');
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&deferred, 9.0, 1.0));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    fleet.world.work.set_checks(
        &commit(CUT),
        vec![cheap.clone(), deferred.clone(), edited.clone()],
    );

    // The verifier's first look cuts the train, which starts its deadline.
    fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    fleet.world.clock.advance(31.0 * 60.0);
    let estimated = 200.0 * BILLIONS_PER_CPU_SECOND / DEFAULT_TIP_RATE;
    let clock = fleet.world.clock.clone();
    during_the_next_round(&fleet, move || clock.advance(4.0 * estimated));
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);

    let evidence = evidence(&fleet);
    assert_eq!(evidence.required, [edited.key]);
    assert_eq!(evidence.deferred, [cheap.key, deferred.key]);
    assert_eq!(ran(&fleet), [edited.check]);
    let scored = fleet.world.work.scored_families.lock().unwrap().clone();
    assert!(
        scored.iter().all(|families| !families.contains("ui")),
        "{scored:?}"
    );
    assert_eq!(*fleet.world.work.record_reads.lock().unwrap(), 0);
    let verb = TipRoundVerb::new(
        fleet.world.work.clone(),
        "test",
        "local",
        Some(memory.clone()),
    );
    let ratio = verb
        .verifier()
        .earlier_rounds(&evidence.pin, Os::Linux)
        .ratio;
    assert!((ratio - 4.0).abs() < 0.01, "{ratio}");
    let _ = std::fs::remove_file(&memory);
}

/// A round after the train's deadline whose obligations all have verdicts asks the result cache
/// nothing. It used to look up every listed key before choosing the obligations, so on release
/// train 7 (December 17) a macOS round with nothing to run looked up the 313,866 checks it then
/// deferred, and took 11 minutes. Here `mid` is deferred past the deadline, and `cheap` and
/// `edited` passed in the first round.
#[test]
fn a_round_with_every_obligation_settled_looks_up_no_key() {
    let (mut fleet, [cheap, _, edited]) = fleet(60);
    fleet.linux.config.train.deadline_minutes = 30;
    republish(&fleet);
    let mid = check("mid", 'd');
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 1.0));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), mid.clone(), edited.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &mid.check, Outcome::Incomplete);
    assert_eq!(verify(&fleet), Exit::Success);

    fleet.world.clock.advance(31.0 * 60.0);
    fleet.world.work.runs.lock().unwrap().clear();
    let before = fleet.world.hub.looked_up().len();
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    assert_eq!(evidence.deferred, [mid.key]);
    assert_eq!(fleet.world.hub.looked_up()[before..], []);
    assert_eq!(ran(&fleet), Vec::<CheckName>::new());
    assert_eq!(fleet.active().phase, Phase::Promoting);
}

/// The first round takes four times as long as its checks were estimated to. The second round
/// of the same generation lists `later`, which fits in what is left of the budget at its
/// estimated cost, but not at four times that, so it is deferred.
#[test]
fn estimates_are_scaled_by_the_wall_time_of_the_generations_earlier_rounds() {
    let (fleet, [cheap, _, edited]) = fleet(60);
    let memory =
        ignite_core::test_files::temp_dir().join(format!("train-spent-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&memory);
    // One roster minute, in CPU seconds.
    let minute = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    let (mid, later) = (check("mid", 'd'), check("later", 'e'));
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 0.5 * minute));
    scoring.checks.push(scored(&later, 0.5, 20.0 * minute));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), mid.clone(), edited.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Incomplete);
    // `cheap` takes one CPU second and `edited` 200; the round takes four times their estimate,
    // which stays within the verifier's lease.
    let estimated = (1.0 + 0.5 * minute + 200.0) * BILLIONS_PER_CPU_SECOND / DEFAULT_TIP_RATE;
    assert!(4.0 * estimated < 600.0);
    let clock = fleet.world.clock.clone();
    during_the_next_round(&fleet, move || clock.advance(4.0 * estimated));
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);
    assert!(evidence(&fleet).deferred.is_empty());

    // At its estimate `later` (20 minutes) would fit in the 52 minutes left after the first
    // round's eight; at four times its estimate it does not.
    fleet.world.work.set_checks(
        &cut,
        vec![cheap.clone(), mid.clone(), later.clone(), edited.clone()],
    );
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Pass);
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);
    assert_eq!(evidence(&fleet).deferred, [later.key]);
    let _ = std::fs::remove_file(&memory);
}

/// The first round of trains 5 and 6 scaled its estimates by 1 and selected about 188,000 macOS
/// checks "within 60 minutes", though their checks took three to eight times their estimates.
/// Here generation 1 takes four times its estimate and fails `edited`. The first round of the
/// repair generation, before it has measured anything, scales its estimates by that ratio, so
/// `later`, which fits in the budget at its estimate but not at four times that, is deferred.
#[test]
fn a_new_generation_starts_from_the_ratio_measured_before_it() {
    let (fleet, [cheap, _, edited]) = fleet(60);
    let memory =
        ignite_core::test_files::temp_dir().join(format!("train-prior-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&memory);
    let minute = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    let (mid, later) = (check("mid", 'd'), check("later", 'e'));
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 0.5 * minute));
    scoring.checks.push(scored(&later, 0.5, 20.0 * minute));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), mid.clone(), edited.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Fail);
    let estimated = (1.0 + 0.5 * minute + 200.0) * BILLIONS_PER_CPU_SECOND / DEFAULT_TIP_RATE;
    assert!(4.0 * estimated < 600.0);
    let clock = fleet.world.clock.clone();
    during_the_next_round(&fleet, move || clock.advance(4.0 * estimated));
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);
    assert_eq!(fleet.active().phase, Phase::Repairing);

    let now = ignite_core::traits::Clock::now(&*fleet.world.clock);
    let head = replace_pin(&fleet.db, &fleet.world.git, &fleet.linux, now);
    let mut repaired = edited.clone();
    repaired.key.hash = InputHash::new("f".repeat(64)).unwrap();
    fleet.world.work.set_checks(
        &head,
        vec![cheap.clone(), mid.clone(), later.clone(), repaired.clone()],
    );
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);
    let evidence = evidence(&fleet);
    assert_eq!(evidence.pin.generation, 2);
    assert_eq!(evidence.deferred, [later.key]);
    let _ = std::fs::remove_file(&memory);
}

/// Train 7's shape: a family of many cheap, high-valued checks whose commands cost far more to
/// start than any one check adds. Its 400 checks at 0.25 CPU seconds each, 100 in all, fit the
/// one-minute budget (about 139 CPU seconds) when only their own costs count. But tip
/// verification runs them in batches of 30 CPU seconds, each paying the 30-second start-up
/// again, so they take 200 CPU seconds. The selection charges each check its part of a batch's
/// start-up, takes the 278 that fit, and defers the rest.
#[test]
fn a_family_of_cheap_checks_pays_the_start_up_of_each_batch_it_needs() {
    let (fleet, _) = fleet(1);
    let checks: Vec<TipCheck> = (0..400)
        .map(|i| {
            let hash = char::from_digit(i % 16, 16).unwrap();
            let mut check = in_family("ui", &format!("scene-{i:03}"), hash);
            check.key.hash = InputHash::new(format!("{i:064x}")).unwrap();
            check
        })
        .collect();
    let records = checks
        .iter()
        .map(|check| GateCheck {
            family_startup: Cost::CpuSeconds(30.0),
            ..scored(check, 5.0, 0.25)
        })
        .collect();
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: records,
    });
    fleet.world.work.set_checks(&commit(CUT), checks.clone());
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    let budget = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    // Each check costs 0.25 + 30 x 0.25 / 30 = 0.5 CPU seconds with its part of the start-up.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fits = (budget / 0.5) as usize;
    assert_eq!(evidence.required.len(), fits, "{budget}");
    assert_eq!(evidence.deferred.len(), checks.len() - fits);
}

/// Train 7's shape at a smaller scale. `[rules] protected` names the `oracle` family, which does
/// not force its checks: at 100 CPU seconds each and no catches, they are deferred. `rust` and
/// `script` (severity 10) have catches. A large interface family (severity 1, cheap
/// checks, a higher failure rate) has its catches in its two narrow windows, and the four large
/// windows never caught a defect. Within a one-minute budget (about 139 CPU seconds) the train
/// takes every correctness check first, then every narrow-window check, and fills the rest with
/// large-window checks until the budget runs out.
#[test]
fn a_train_selects_correctness_checks_first_and_then_the_windows_that_catch_most() {
    use ignite_core::score::shares;
    let (mut fleet, _) = fleet(1);
    fleet.linux.config.rules.protected.push("oracle".to_owned());
    let windows = [
        "375x647",
        "667x375@2",
        "1920x1080",
        "2560x1080",
        "1440x900",
        "5120x1440",
    ];
    let mut listed = Vec::new();
    let mut add = |family: &str, text: String| {
        let i = listed.len();
        let mut check = in_family(family, &text, 'a');
        check.key.hash = InputHash::new(format!("{i:064x}")).unwrap();
        listed.push(check);
    };
    for i in 0..5 {
        add("oracle", format!("case-{i}"));
    }
    for family in ["rust", "script"] {
        for i in 0..10 {
            add(family, format!("test-{i}"));
        }
    }
    for s in 0..40 {
        for w in windows {
            add("ui", format!("story/s{s:02}/m/one/{w}"));
        }
    }
    let caught: Vec<CheckName> = [
        "rust:test-0",
        "rust:test-1",
        "script:test-0",
        "ui:story/s00/m/one/375x647",
        "ui:story/s01/m/one/667x375@2",
        "ui:story/s02/m/one/375x647",
        "ui:story/s03/m/one/667x375@2",
    ]
    .into_iter()
    .map(|text| CheckName::new(text).unwrap())
    .collect();
    let counts = caught.iter().map(|c| (c, 1)).collect();
    // (family, CPU seconds per check, failure rate, severity)
    let shape = [
        ("oracle", 100.0, 0.01, 1.0),
        ("rust", 1.0, 0.02, 10.0),
        ("script", 1.0, 0.02, 10.0),
        ("ui", 0.8, 0.05, 1.0),
    ];
    let mut records: Vec<GateCheck> = Vec::new();
    for (family, seconds, rate, severity) in shape {
        let mut scored: Vec<GateCheck> = listed
            .iter()
            .filter(|c| c.family == family)
            .map(|c| GateCheck {
                family_rate: rate,
                ..scored(c, 0.0, seconds)
            })
            .collect();
        let mut refs: Vec<&mut GateCheck> = scored.iter_mut().collect();
        shares::rank(&mut refs, seconds, Some(0.0), &counts, severity);
        records.extend(scored);
    }
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: records,
    });
    fleet.world.work.set_checks(&commit(CUT), listed.clone());
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    let required: std::collections::HashSet<&str> =
        evidence.required.iter().map(|k| k.check.as_str()).collect();
    let narrow = |name: &str| name.ends_with("/375x647") || name.ends_with("/667x375@2");
    for check in &listed {
        let name = check.check.as_str();
        if check.family == "oracle" {
            assert!(!required.contains(name), "{name} was required");
        } else if check.family != "ui" || narrow(name) {
            assert!(required.contains(name), "{name} was deferred");
        }
    }
    let wide = required
        .iter()
        .filter(|n| n.starts_with("ui:") && !narrow(n));
    // 20 CPU seconds of correctness checks and 64 of narrow windows leave about 55, or 69 of
    // the 160 large-window checks at 0.8 seconds each.
    let budget = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fits = ((budget - 20.0 - 64.0) / 0.8) as usize;
    assert_eq!(wide.count(), fits, "{budget}");
    assert_eq!(evidence.deferred.len(), 160 - fits + 5);
}

/// The hub starts the train's next generation on the same head between two rounds. The new
/// generation is no nearer its deadline for having restarted, so its first round is charged the
/// first round's wall time (about 8 minutes, four times its estimate). At four times its
/// 13.5-minute estimate, `later` and `mid` (54 and 2 minutes) would fit a fresh 60-minute budget
/// but do not fit the 52 minutes left, so `later` is deferred. Release train 7's generation 2
/// began on an unchanged head after 74 minutes of verification, and its first round selected as
/// if no time had passed ("0 used by earlier rounds").
#[test]
fn a_new_generation_on_the_same_head_is_charged_the_earlier_rounds() {
    let (fleet, [cheap, _, edited]) = fleet(60);
    let memory = ignite_core::test_files::temp_dir()
        .join(format!("train-spent-recut-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&memory);
    let minute = 60.0 * DEFAULT_TIP_RATE / BILLIONS_PER_CPU_SECOND;
    let (mid, later) = (check("mid", 'd'), check("later", 'e'));
    let mut scoring = fleet.world.work.scoring.lock().unwrap().clone().unwrap();
    scoring.checks.push(scored(&mid, 1.0, 0.5 * minute));
    scoring.checks.push(scored(&later, 0.5, 13.5 * minute));
    *fleet.world.work.scoring.lock().unwrap() = Some(scoring);
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![cheap.clone(), mid.clone(), edited.clone()]);
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Incomplete);
    let estimated = (1.0 + 0.5 * minute + 200.0) * BILLIONS_PER_CPU_SECOND / DEFAULT_TIP_RATE;
    let clock = fleet.world.clock.clone();
    during_the_next_round(&fleet, move || clock.advance(4.0 * estimated));
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);

    let pin = fleet.active().pin;
    {
        let mut conn = fleet.db.lock().unwrap();
        let tx = conn.transaction().unwrap();
        ignite_store::hub::train::switch_offs::recut(
            &tx,
            &pin,
            &fleet.linux.machine,
            "a recut",
            ignite_core::traits::Clock::now(fleet.world.clock.as_ref()),
        )
        .unwrap();
        tx.commit().unwrap();
    }
    assert_eq!(fleet.active().pin.generation, pin.generation + 1);
    assert_eq!(fleet.active().pin.head, pin.head);

    fleet.world.work.set_checks(
        &cut,
        vec![cheap.clone(), mid.clone(), later.clone(), edited.clone()],
    );
    fleet
        .world
        .work
        .set_outcome(&cut, &edited.check, Outcome::Pass);
    assert_eq!(verify_remembering(&fleet, &memory), Exit::Success);
    assert_eq!(evidence(&fleet).deferred, [later.key]);
    let _ = std::fs::remove_file(&memory);
}

/// On release train 8, `[rules] protected` named the `oracle` family, and every one of its
/// 25,088 checks was forced, outside the budget. A family entry no longer forces the family:
/// only a check the train edits, or one the list names itself, is forced, and the family's
/// other checks compete for the budget by value.
#[test]
fn a_whole_family_is_not_forced_by_one_edited_or_protected_check() {
    let (mut fleet, _) = fleet(1);
    fleet.linux.config.rules.protected = vec!["fam".into(), "fam:named".into()];
    let edited = in_family("fam", "edited", 'a');
    let named = in_family("fam", "named", 'b');
    let other = in_family("fam", "other", 'c');
    let mut edited_record = scored(&edited, 0.0, 200.0);
    edited_record.edited = true;
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            edited_record,
            scored(&named, 0.0, 200.0),
            scored(&other, 0.1, 200.0),
        ],
    });
    fleet.world.work.set_checks(
        &commit(CUT),
        vec![edited.clone(), named.clone(), other.clone()],
    );
    assert_eq!(verify(&fleet), Exit::Success);
    let evidence = evidence(&fleet);
    let mut required = evidence.required.clone();
    required.sort_by(|a, b| a.check.cmp(&b.check));
    assert_eq!(required, [edited.key, named.key]);
    assert_eq!(evidence.deferred, [other.key]);
    assert_eq!(fleet.active().phase, Phase::Promoting);
}
