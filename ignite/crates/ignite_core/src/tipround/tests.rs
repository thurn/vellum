use super::*;

mod train;

fn names(count: usize) -> Vec<CheckName> {
    (0..count)
        .map(|i| CheckName::new(format!("unit:t{i:05}")).unwrap())
        .collect()
}

fn costing(names: &[CheckName], each: f64) -> TipCosts {
    TipCosts {
        claim_seconds: 60.0,
        costs: names.iter().map(|n| (n.to_string(), each)).collect(),
    }
}

fn sizes(batches: &[Vec<CheckName>]) -> Vec<usize> {
    batches.iter().map(Vec::len).collect()
}

/// A kernel change made tip verification launch the program behind 9,153 interface checks
/// 183 times, one launch per 50 checks, although one launch runs them all in seconds.
#[test]
fn nine_thousand_checks_of_ten_milliseconds_are_one_or_two_claims() {
    let names = names(9_000);
    let batches = cut(&names, &costing(&names, 0.01));
    assert!(batches.len() <= 2, "{:?}", sizes(&batches));
    assert_eq!(batches.concat(), names);
}

#[test]
fn checks_of_thirty_seconds_are_claimed_two_at_a_time() {
    let names = names(7);
    assert_eq!(sizes(&cut(&names, &costing(&names, 30.0))), [2, 2, 2, 1]);
}

#[test]
fn a_check_with_no_cost_counts_as_the_family_median() {
    let names = names(6);
    let mut costs = costing(&names[..3], 20.0);
    costs.costs.insert(names[1].to_string(), 10.0);
    // The median of 20, 10 and 20 is 20, so the three unmeasured checks cost 20 each.
    assert_eq!(sizes(&cut(&names, &costs)), [4, 2]);
}

#[test]
fn a_family_nobody_measured_starts_at_fifty_and_doubles() {
    let names = names(400);
    assert_eq!(
        sizes(&cut(&names, &TipCosts::unmeasured(60.0))),
        [50, 100, 200, 50]
    );
    assert!(cut(&[], &TipCosts::unmeasured(60.0)).is_empty());
}

fn round(wall_s: f64, listing_s: f64) -> TipRound {
    TipRound {
        commit: Commit::new("abcd").unwrap(),
        machine: MachineId::new("m-1").unwrap(),
        at: Timestamp::EPOCH,
        wall_s,
        ran: 10,
        cached: 5,
        checks_s: wall_s - listing_s,
        listing_s,
        listing_alone_s: None,
        sleep_s: None,
        tree_wait_s: None,
        building_s: 0.0,
        waiting_s: 0.0,
        budget: None,
        decisions: Vec::new(),
        spans: Vec::new(),
    }
}

/// A round at b363ee27d: 3.4 minutes of `list` commands in a 19.8-minute round whose parts, run
/// at once, added up to 26.2 minutes. Summed, listing was 13% and filed a ticket; what
/// counts is the listing nothing else ran beside.
#[test]
fn only_listing_with_nothing_else_running_files() {
    let observed = TipRound {
        checks_s: 612.0,
        listing_s: 204.0,
        building_s: 672.0,
        waiting_s: 84.0,
        ..round(1188.0, 0.0)
    };
    let mut overlapped = TipRound {
        listing_alone_s: Some(30.0),
        ..observed.clone()
    };
    assert_eq!(overlapped.overhead(), None);
    assert!(
        overlapped
            .summary()
            .contains("3.4 listing (0.5 with nothing else running)"),
        "{}",
        overlapped.summary()
    );
    overlapped.listing_alone_s = Some(180.0);
    let (part, share) = overlapped.overhead().unwrap();
    assert_eq!(part, Overhead::Listing);
    assert!((share - 180.0 / 1188.0).abs() < 1e-9, "{share}");
    // A record from a daemon that did not measure it keeps the summed rule.
    assert_eq!(observed.overhead().unwrap().0, Overhead::Listing);
}

#[test]
fn host_sleep_is_reported_separately_from_overhead() {
    let suspended = TipRound {
        wall_s: 3_600.0,
        sleep_s: Some(3_300.0),
        listing_alone_s: Some(0.0),
        ..round(300.0, 0.0)
    };

    assert!(suspended.other_s().abs() < f64::EPSILON);
    assert_eq!(suspended.overhead(), None);
    assert!(suspended.summary().contains("55.0 asleep, 60.0 in all"));
}

#[test]
fn a_round_with_much_overhead_names_its_largest_part() {
    let (part, share) = round(600.0, 180.0).overhead().unwrap();
    assert_eq!(part, Overhead::Listing);
    assert!((share - 0.3).abs() < 1e-9, "{share}");
    // Ten percent or less files nothing, nor does a short round.
    assert_eq!(round(600.0, 60.0).overhead(), None);
    assert_eq!(round(100.0, 90.0).overhead(), None);
}

/// A round at 08c542cb6 waited 26% of its time for cores while three landings held them
/// in the higher `land` class, and filed a ticket asking to cut that wait.
#[test]
fn waiting_for_cores_never_files_a_ticket() {
    let mut waited = round(600.0, 10.0);
    waited.waiting_s = 300.0;
    waited.checks_s = 290.0;
    assert_eq!(waited.overhead(), None);
    assert!(waited.summary().contains("5.0 waiting for cores"));
    // That round's own figures: its listing and Ignite's own work still come to 26%.
    let observed = TipRound {
        checks_s: 36.0,
        listing_s: 24.0,
        building_s: 42.0,
        waiting_s: 42.0,
        ..round(162.0, 0.0)
    };
    let (part, share) = observed.overhead().unwrap();
    assert_eq!(part, Overhead::Listing);
    assert!((share - 24.0 / 162.0).abs() < 1e-9, "{share}");
}

#[test]
fn a_culprit_search_says_how_it_ended() {
    assert_eq!(
        CulpritSearch::Bisected { runs: 1 }.words(),
        "found by running the check at earlier commits (1 run)"
    );
    let ended = CulpritSearch::EndedEarly {
        runs: 10,
        candidates: 40,
        why: "it reached its limit of 10 runs".to_owned(),
    };
    let json = serde_json::to_string(&ended).unwrap();
    assert!(json.contains(r#""kind":"ended_early""#), "{json}");
    assert_eq!(serde_json::from_str::<CulpritSearch>(&json).unwrap(), ended);
}

#[test]
fn the_summary_names_the_budget_and_when_master_moved() {
    let mut round = round(600.0, 60.0);
    assert!(!round.summary().contains("budget"));
    round.budget = Some(RoundBudget {
        seconds: 300.0,
        rate: 39.5,
        forced: 1,
        forced_billions: 2.0,
        within: 40,
        within_billions: 9_000.0,
        after: 1_200,
        after_billions: 200_000.0,
        master_s: Some(270.0),
        ..RoundBudget::default()
    });
    let summary = round.summary();
    assert!(
        summary.ends_with(
            "budget 300 s at 39.5 billion/s = 11,850 billion: 40 checks within (9,000 \
             billion), 1 forced (2 billion), 1200 after (200,000 billion); master moved \
             after 4.5 minutes"
        ),
        "{summary}"
    );
    // A record from before the budget still reads.
    let old: TipRound = serde_json::from_str(
        r#"{"commit":"abcd","machine":"m-1","at":"1970-01-01T00:00:00Z","wall_s":1.0,
            "ran":0,"cached":0,"checks_s":0.0,"listing_s":0.0,"building_s":0.0,
            "waiting_s":0.0}"#,
    )
    .unwrap();
    assert_eq!(old.budget, None);
}

fn span(family: &str, phase: SpanPhase, start_s: f64, end_s: f64) -> FamilySpan {
    FamilySpan {
        family: family.to_owned(),
        phase,
        start_s,
        end_s,
    }
}

/// Overlapping batches and gaps under a second merge within one family and phase; a gap of a
/// second, another phase or another family stays apart.
#[test]
fn close_spans_of_one_family_and_phase_merge() {
    use SpanPhase::{ChecksBefore, Waiting};
    let merged = merge_spans(vec![
        span("unit", ChecksBefore, 30.0, 40.0),
        span("lint", ChecksBefore, 10.5, 12.0),
        span("unit", ChecksBefore, 10.0, 20.0),
        span("unit", Waiting, 9.0, 10.0),
        span("unit", ChecksBefore, 15.0, 25.0),
        span("unit", ChecksBefore, 25.9, 29.0),
        span("unit", Waiting, 29.0, 30.0),
    ]);
    assert_eq!(
        merged,
        [
            span("lint", ChecksBefore, 10.5, 12.0),
            span("unit", Waiting, 9.0, 10.0),
            span("unit", ChecksBefore, 10.0, 29.0),
            span("unit", Waiting, 29.0, 30.0),
            span("unit", ChecksBefore, 30.0, 40.0),
        ]
    );
}

/// A family with more than 64 separate spans keeps 64, the last extended to the end of the
/// rest; another family keeps its own.
#[test]
fn a_family_keeps_at_most_sixty_four_spans() {
    let mut spans: Vec<FamilySpan> = (0..100)
        .map(|i| {
            let start = f64::from(i) * 10.0;
            span("unit", SpanPhase::ChecksBefore, start, start + 5.0)
        })
        .collect();
    spans.push(span("lint", SpanPhase::Listing, 0.0, 1.0));
    let merged = merge_spans(spans);
    let unit: Vec<_> = merged.iter().filter(|s| s.family == "unit").collect();
    assert_eq!(unit.len(), SPANS_PER_FAMILY);
    assert_eq!(
        unit[62],
        &span("unit", SpanPhase::ChecksBefore, 620.0, 625.0)
    );
    assert_eq!(
        unit[63],
        &span("unit", SpanPhase::ChecksBefore, 630.0, 995.0)
    );
    assert_eq!(merged.iter().filter(|s| s.family == "lint").count(), 1);
}

/// Phases go over the wire in lower case, and a round without spans sends none.
#[test]
fn spans_serialise_in_lower_case_and_are_left_out_when_empty() {
    let json = serde_json::to_value(span("unit", SpanPhase::ChecksBefore, 1.0, 2.0)).unwrap();
    assert_eq!(json["phase"], "checksbefore");
    assert_eq!(
        SpanPhase::parse("checksbefore"),
        Some(SpanPhase::ChecksBefore)
    );
    let round = serde_json::to_value(round(10.0, 0.0)).unwrap();
    assert!(round.get("spans").is_none(), "{round}");
}

/// `select` leaves out of `gate::plan` the checks that cannot be chosen; the split must be the
/// one the whole list gives, over budgets from none to more than every check costs.
#[test]
fn leaving_out_checks_that_cannot_be_chosen_keeps_the_split() {
    use crate::budget::Budget;
    use crate::gate::{GateCheck, History};
    use crate::score::{AreaRecord, Cost};
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |n: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    let start = Timestamp::parse("2026-12-10T12:00:00Z").unwrap();
    let areas = vec!["a".to_owned(), "b".to_owned()];
    for round in 0..40 {
        let count = 50 + next(300) as usize;
        let names: Vec<CheckName> = (0..count)
            .map(|i| CheckName::new(format!("f{}:c{i:04}", next(4))).unwrap())
            .collect();
        let scored: Vec<GateCheck> = names
            .iter()
            .map(|name| {
                let runs = next(60);
                let failures = next(runs + 1) / 3;
                let area = |runs: u64, failures: u64| AreaRecord {
                    runs: u32::try_from(runs).unwrap(),
                    failures: u32::try_from(failures).unwrap(),
                };
                let median = next(4) as f64 * next(200) as f64;
                let history = (next(5) > 0).then(|| History {
                    areas: [
                        ("a".to_owned(), area(runs, failures)),
                        ("c".to_owned(), area(9, 2)),
                    ]
                    .into_iter()
                    .collect(),
                    median_cost: Cost::Billions(median),
                });
                let ago = next(40_000);
                GateCheck {
                    check: name.clone(),
                    always: next(40) == 0,
                    edited: false,
                    inputs_changed: false,
                    digest_changed: false,
                    rule_changed: false,
                    cached: false,
                    history,
                    family_rate: 0.01 * next(5) as f64,
                    family_median_cost: Cost::Billions(30.0),
                    share: None,
                    family_startup: Cost::Billions(next(3) as f64 * 40.0),
                    needs: Vec::new(),
                    group: (next(30) == 0).then_some(format!("g{}", next(3))),
                    regression: None,
                    held: next(25) == 0,
                    last_result: (next(4) > 0).then_some(start.plus_seconds(-(ago as f64))),
                }
            })
            .collect();
        let to_run: Vec<ToRun<'_>> = names
            .iter()
            .map(|check| ToRun {
                check,
                portable: next(2) == 0,
                eligible: next(20) > 0,
                carried: next(50) == 0,
            })
            .collect();
        let recheck: Vec<&CheckName> = names.iter().take(next(3) as usize).collect();
        let budget = Budget {
            threshold: 0.0,
            seconds: f64::from(round) * 25.0,
            rate: 1.0,
        };
        let whole = select::select_with(
            &to_run, &recheck, &areas, &scored, &budget, start, STALE_S, false,
        );
        let narrow = select::select_with(
            &to_run, &recheck, &areas, &scored, &budget, start, STALE_S, true,
        );
        assert_eq!(narrow.after, whole.after, "round {round}");
        assert_eq!(narrow.budget.within, whole.budget.within);
        assert_eq!(narrow.budget.stale, whole.budget.stale);
        assert_eq!(narrow.budget.after, whole.budget.after);
        assert_eq!(narrow.budget.unrun, whole.budget.unrun);
        assert!((narrow.budget.after_billions - whole.budget.after_billions).abs() < 1e-6);
        assert!((narrow.portable_billions - whole.portable_billions).abs() < 1e-6);
    }
}

#[test]
fn a_candidate_cuts_on_the_twelfth_landing_or_ninety_minutes_after_hub_acceptance() {
    use crate::config::Candidate;
    use CandidateDecision::{Cut, Legacy, Wait};

    let master = Commit::new("0000").unwrap();
    let pending: Vec<_> = (1..=12)
        .map(|seq| AcceptedLanding {
            commit: Commit::new(format!("{seq:04x}")).unwrap(),
            accepted_at: Timestamp::EPOCH.plus_seconds(f64::from(seq)),
        })
        .collect();
    let now = Timestamp::EPOCH.plus_seconds(12.0);
    let mut window = CandidateWindow {
        master: &master,
        staging: &pending[11].commit,
        pending: &pending,
        round: CandidateRound::Idle,
        urgent: None,
    };
    let mut policy = Candidate::default();
    assert_eq!(should_cut_candidate(&policy, now, window), Legacy);
    policy.enabled = true;
    assert_eq!(
        should_cut_candidate(&policy, now.plus_seconds(-0.001), window),
        Wait
    );
    assert_eq!(
        should_cut_candidate(&policy, now, window),
        Cut(pending[11].commit.clone())
    );

    // The hub can receive the same batch twice. The second report neither counts
    // as a landing nor resets the oldest acceptance time.
    let mut retried = pending[..11].to_vec();
    retried.push(AcceptedLanding {
        commit: pending[0].commit.clone(),
        accepted_at: now,
    });
    retried.reverse();
    window.staging = &pending[10].commit;
    window.pending = &retried;
    let deadline = pending[0].accepted_at.plus_seconds(90.0 * 60.0);
    assert_eq!(
        should_cut_candidate(&policy, deadline.plus_seconds(-0.001), window),
        Wait
    );
    assert_eq!(
        should_cut_candidate(&policy, deadline, window),
        Cut(pending[10].commit.clone())
    );
    window.pending = &[];
    assert_eq!(should_cut_candidate(&policy, deadline, window), Wait);
}

#[test]
fn early_cuts_and_new_landings_never_displace_a_running_candidate() {
    use crate::config::Candidate;
    use CandidateDecision::{Busy, Cut, Join, Wait};

    let master = Commit::new("0000").unwrap();
    let pinned = Commit::new("aaaa").unwrap();
    let first = Commit::new("bbbb").unwrap();
    let newest = Commit::new("cccc").unwrap();
    let policy = Candidate {
        enabled: true,
        ..Candidate::default()
    };
    let now = Timestamp::EPOCH;
    for reason in [
        EarlyCut::Repair,
        EarlyCut::Revert,
        EarlyCut::BuildRestored,
        EarlyCut::Operator,
    ] {
        let mut window = CandidateWindow {
            master: &master,
            staging: &first,
            pending: &[],
            round: CandidateRound::Busy,
            urgent: Some(reason),
        };
        assert_eq!(should_cut_candidate(&policy, now, window), Busy);
        window.staging = &newest;
        window.round = CandidateRound::Pinned {
            commit: &pinned,
            work_due: false,
        };
        assert_eq!(should_cut_candidate(&policy, now, window), Busy);
        window.round = CandidateRound::Pinned {
            commit: &pinned,
            work_due: true,
        };
        assert_eq!(
            should_cut_candidate(&policy, now, window),
            Join(pinned.clone())
        );
        window.master = &pinned;
        assert_eq!(should_cut_candidate(&policy, now, window), Busy);
        window.round = CandidateRound::Idle;
        assert_eq!(
            should_cut_candidate(&policy, now, window),
            Cut(newest.clone())
        );
        window.master = &newest;
        assert_eq!(should_cut_candidate(&policy, now, window), Wait);
    }
}

#[test]
fn a_later_repair_cannot_prove_that_an_earlier_prefix_passed() {
    use std::collections::HashSet;
    let key = |check: &str, hash: &str, platform| ResultKey {
        check: CheckName::new(check).unwrap(),
        hash: hash.repeat(64).parse().unwrap(),
        platform,
    };
    // A breaks one check. B breaks another. C repairs only the first check.
    // A pass from C plus the second check's cached pass cannot promote A.
    let a = Commit::new("aaaa").unwrap();
    let c = Commit::new("cccc").unwrap();
    let first = key("unit:first", "a", None);
    let second = key("unit:second", "a", Some(Os::Linux));
    let repaired = key("unit:first", "c", None);
    let broken = key("unit:second", "b", Some(Os::Linux));
    let required_a = [first.clone(), second.clone()];
    let required_c = [repaired.clone(), broken];
    let mut passed = HashSet::from([repaired, second]);
    assert!(!prefix_has_exact_evidence(
        &a,
        &a,
        Some(&required_a),
        &passed
    ));
    assert!(!prefix_has_exact_evidence(
        &c,
        &c,
        Some(&required_c),
        &passed
    ));
    passed.insert(first);
    assert!(!prefix_has_exact_evidence(
        &a,
        &c,
        Some(&required_a),
        &passed
    ));
    assert!(!prefix_has_exact_evidence(&a, &a, None, &passed));
    assert!(!prefix_has_exact_evidence(&a, &a, Some(&[]), &passed));
    assert!(prefix_has_exact_evidence(
        &a,
        &a,
        Some(&required_a),
        &passed
    ));
    let other_platform = [key("unit:second", "a", Some(Os::Macos))];
    assert!(!prefix_has_exact_evidence(
        &a,
        &a,
        Some(&other_platform),
        &passed
    ));
}

#[test]
fn older_rounds_and_promotions_have_no_train_fields() {
    use crate::protocol::promotion::VerifiedPrefix;
    use serde_json::{from_value, json, to_value};
    use shared::{Command, Policy, Reply, Status};

    let poll = json!({"poll":{"master":"aaaa","staging":"bbbb","history":["bbbb"],
        "platform":"linux","revert":false}});
    assert_eq!(
        to_value(from_value::<Command>(poll.clone()).unwrap()).unwrap(),
        poll
    );
    let policy: Policy = from_value(json!({"auto_freeze": true})).unwrap();
    assert!(policy.train_version.is_none() && policy.train.is_none());
    let reply: Reply = from_value(json!({"selected":"bbbb","admitted":1})).unwrap();
    let status: Status = from_value(json!({"pinned":"bbbb"})).unwrap();
    assert_eq!(reply.selected, status.pinned);
    assert_eq!(reply.selected.as_ref().unwrap().as_str(), "bbbb");
    assert!(reply.train.is_none() && status.train.is_none());
    let report = json!({"commit":"bbbb","machine":"m-1","state":"verified"});
    let old = from_value::<VerifiedPrefix>(report.clone()).unwrap();
    assert!(old.train.is_none());
    assert_eq!(to_value(old).unwrap(), report);
    for value in [
        to_value(policy).unwrap(),
        to_value(status).unwrap(),
        to_value(reply).unwrap(),
    ] {
        assert!(value.get("train").is_none() && value.get("train_version").is_none());
    }
}

fn round_trip<T>(value: &T)
where
    T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).unwrap();
    assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value);
}

/// A repairing train whose earlier exclusion conflicted at its head.
fn conflicted_record(pin: &shared::train::Pin) -> shared::train::Record {
    use shared::train::*;
    Record {
        pin: pin.clone(),
        expected_master: Commit::new("aaaa").unwrap(),
        cutoff: Timestamp::EPOCH,
        cut: pin.head.clone(),
        started_at: Timestamp::EPOCH,
        phase: Phase::Repairing,
        blocked: Some("staging moved".into()),
        verification_blocks: BTreeMap::new(),
        broken_build: None,
        first_failure_at: Some(Timestamp::EPOCH),
        defer_at: Some(Timestamp::EPOCH.plus_seconds(7200.0)),
        escalate_at: Timestamp::EPOCH.plus_seconds(21600.0),
        exclusion_conflict: Some(ExclusionConflict {
            source: Commit::new("bbbb").unwrap(),
            head: pin.head.clone(),
            owner: "T1".parse().unwrap(),
            reason: "the inverse patch conflicts".into(),
            recheck: Some(Recheck {
                waiting: BTreeMap::from([(Os::Linux, vec![])]),
                passed: vec![],
                problems: vec!["unit:a still fails.".into()],
                until: Timestamp::EPOCH,
            }),
        }),
        owed: Vec::new(),
        retired: false,
    }
}

#[test]
fn a_train_effect_keeps_its_identity_across_claims_and_restart() {
    use shared::train::*;

    let pin = Pin {
        train: TrainId(17),
        head: Commit::new("bbbb").unwrap(),
        generation: 3,
    };
    let lease = Lease {
        pin: pin.clone(),
        writer: MachineId::new("m-1").unwrap(),
        serial: 1,
        expires_at: Timestamp::EPOCH.plus_seconds(60.0),
    };
    let mutation = Mutation {
        lease: lease.clone(),
        operation: Operation::Propagate(pin.head.clone()),
        expected_ref: Some(Commit::new("cccc").unwrap()),
        target: Commit::new("dddd").unwrap(),
    };
    let mut retry = mutation.clone();
    retry.lease.serial += 1;
    assert_eq!(retry.id(), mutation.id());
    retry.operation = Operation::Propagate(Commit::new("aaaa").unwrap());
    assert_ne!(retry.id(), mutation.id());
    retry.operation = mutation.operation.clone();
    retry.lease.pin.generation += 1;
    assert_ne!(retry.id(), mutation.id());

    let status = Status {
        active: Some(conflicted_record(&pin)),
        pending_boundary: Some(Timestamp::EPOCH.plus_seconds(21600.0)),
        rollback: Some(Rollback::Draining),
    };
    round_trip(&shared::Status {
        train: Some(Box::new(status.clone())),
        ..shared::Status::default()
    });
    let effect = Effect {
        races: vec![],
        removed_groups: vec![],
        displaced_catches: vec![],
        repair: None,
        intent: mutation.clone(),
        intended_at: Timestamp::EPOCH,
        observed: None,
        finalized_at: None,
    };
    round_trip(&effect);
    round_trip_propagation(mutation);
    round_trip(&shared::Reply {
        train: Some(Box::new(Response {
            version: VERSION,
            status,
            reference: "refs/builds/cut".into(),
            joined: None,
            policy_hash: None,
            push_authorized: false,
            train_commits: vec![],
            recovery: None,
            batch: None,
            lease: Some(lease),
            effect: Some(effect),
            forward: None,
            groups: vec![LandingGroup {
                receipt: Commit::new("bbbb").unwrap(),
                accepted_at: Timestamp::EPOCH,
                commits: vec![Commit::new("bbbb").unwrap()],
                tickets: vec![("T1".parse().unwrap(), Some("work".into()))],
                dependents: vec![],
            }],
            exclusions: vec![],
            rechecks: vec![],
            obligations: vec![],
            earlier_failures: vec![],
            switched_off: vec![],
            attributed: vec![],
            dispositions: vec![],
            evidence: vec![],
            evidence_counts: vec![],
            verifiers: [Os::Macos].into(),
            report: None,
            journal: vec![],
            remedies: vec![],
            evidence_parts: vec![],
            refused: vec![],
            generations: vec![],
            join_steps: vec![],
            portable: None,
        })),
        ..shared::Reply::default()
    });
}

fn round_trip_propagation(mutation: shared::train::Mutation) {
    use shared::train::*;
    for action in [
        Action::Claim {
            pin: mutation.lease.pin.clone(),
            operation: mutation.operation.clone(),
        },
        Action::Forward {
            mutation: mutation.clone(),
            passes: vec![],
            displaced_catches: vec![],
        },
        Action::ForwardFailed {
            lease: mutation.lease.clone(),
            base: mutation.expected_ref.clone().unwrap(),
            target: Some(mutation.target.clone()),
            remote: Commit::new("eeee").unwrap(),
            reason: "Staging advanced.".into(),
            conflicts: Some(vec!["src/a".into()]),
        },
        Action::Observed {
            lease: mutation.lease.clone(),
            effect: mutation.id(),
            remote: Some(mutation.target),
        },
    ] {
        round_trip(&shared::Command::Train(Box::new(Request {
            version: VERSION,
            action,
        })));
    }
}
