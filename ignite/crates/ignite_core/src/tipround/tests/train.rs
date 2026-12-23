use super::*;
use crate::config::Train;
use crate::fakes::FakeClock;
use crate::traits::Clock;

fn at(utc: &str) -> Timestamp {
    utc.parse().unwrap()
}

fn landing(sha: &str, accepted_at: &str) -> AcceptedLanding {
    AcceptedLanding {
        commit: Commit::new(sha).unwrap(),
        accepted_at: at(accepted_at),
    }
}

fn window(pending: &[AcceptedLanding]) -> TrainWindow<'_> {
    TrainWindow {
        pending,
        last_handled_boundary: None,
        reconciled_at: None,
        busy: false,
        activate: false,
        authorized_urgent: false,
    }
}

fn enabled() -> Train {
    Train {
        enabled: true,
        ..Train::default()
    }
}

#[test]
fn cuts_at_each_pacific_boundary_and_records_a_stable_id() {
    // Winter midnight, 6 AM, noon and 6 PM, with the last slot on the next UTC date.
    let slots = [
        "2026-12-15T08:00:00Z",
        "2026-12-15T14:00:00Z",
        "2026-12-15T20:00:00Z",
        "2026-12-16T02:00:00Z",
        "2026-12-16T08:00:00Z",
    ];
    let clock = FakeClock::new(at(slots[0]));
    for pair in slots.windows(2) {
        let previous = at(pair[0]);
        let boundary = at(pair[1]);
        let pending = [landing("aaaa", pair[1])];
        let mut input = window(&pending);
        input.last_handled_boundary = Some(previous);
        clock.set(boundary.plus_seconds(-0.001));
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), input),
            TrainDecision::Wait { boundary: previous }
        );
        let cut = TrainDecision::Cut {
            boundary,
            cutoff: boundary,
            through: pending[0].commit.clone(),
        };
        clock.advance(0.001);
        assert_eq!(should_cut_train(&enabled(), clock.now(), input), cut);
        clock.advance(60.0);
        assert_eq!(should_cut_train(&enabled(), clock.now(), input), cut);

        input.last_handled_boundary = Some(boundary);
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), input),
            TrainDecision::Wait { boundary }
        );
    }
}

#[test]
fn uses_the_offset_at_the_pacific_boundary_on_both_clock_changes() {
    let clock = FakeClock::new(Timestamp::EPOCH);
    for (now, boundary) in [
        ("2026-03-08T10:00:00Z", "2026-03-08T08:00:00Z"),
        ("2026-03-08T12:59:59Z", "2026-03-08T08:00:00Z"),
        ("2026-03-08T13:00:00Z", "2026-03-08T13:00:00Z"),
        ("2026-11-01T09:00:00Z", "2026-11-01T07:00:00Z"),
        ("2026-11-01T13:59:59Z", "2026-11-01T07:00:00Z"),
        ("2026-11-01T14:00:00Z", "2026-11-01T14:00:00Z"),
    ] {
        clock.set(at(now));
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), window(&[])),
            TrainDecision::Wait {
                boundary: at(boundary)
            }
        );
    }

    for (hours, now, boundary) in [
        (2, "2026-03-08T10:00:00Z", "2026-03-08T08:00:00Z"),
        (2, "2026-03-08T11:00:00Z", "2026-03-08T11:00:00Z"),
        (1, "2026-11-01T08:00:00Z", "2026-11-01T08:00:00Z"),
        (1, "2026-11-01T09:00:00Z", "2026-11-01T08:00:00Z"),
        (1, "2026-11-01T10:00:00Z", "2026-11-01T10:00:00Z"),
    ] {
        let policy = Train {
            interval_hours: hours,
            ..enabled()
        };
        clock.set(at(now));
        assert_eq!(
            should_cut_train(&policy, clock.now(), window(&[])),
            TrainDecision::Wait {
                boundary: at(boundary)
            }
        );
    }
}

#[test]
fn cuts_the_eligible_prefix_using_the_first_acceptance_of_each_landing() {
    let clock = FakeClock::new(at("2026-12-15T14:10:00Z"));
    let boundary = at("2026-12-15T14:00:00Z");
    let pending = [
        landing("aaaa", "2026-12-15T14:09:00Z"),
        landing("bbbb", "2026-12-15T14:00:00Z"),
        landing("cccc", "2026-12-15T14:00:00.001Z"),
        landing("dddd", "2026-12-15T13:59:00Z"),
        landing("aaaa", "2026-12-15T13:58:00Z"),
    ];
    assert_eq!(
        should_cut_train(&enabled(), clock.now(), window(&pending)),
        TrainDecision::Cut {
            boundary,
            cutoff: boundary,
            through: pending[1].commit.clone(),
        }
    );

    let mut next = window(&pending[2..4]);
    next.last_handled_boundary = Some(boundary);
    assert_eq!(
        should_cut_train(&enabled(), clock.now(), next),
        TrainDecision::Wait { boundary }
    );
    clock.set(at("2026-12-15T20:00:00Z"));
    assert_eq!(
        should_cut_train(&enabled(), clock.now(), next),
        TrainDecision::Cut {
            boundary: clock.now(),
            cutoff: clock.now(),
            through: pending[3].commit.clone(),
        }
    );
}

#[test]
fn skips_empty_slots_and_only_cuts_early_on_an_explicit_idle_event() {
    let boundary = at("2026-12-15T14:00:00Z");
    let clock = FakeClock::new(at("2026-12-15T16:00:00Z"));
    let pending = [landing("aaaa", "2026-12-15T15:00:00Z")];
    let mut input = window(&pending);
    let wait = TrainDecision::Wait { boundary };
    assert_eq!(should_cut_train(&enabled(), clock.now(), input), wait);
    for (activate, urgent) in [(true, false), (false, true)] {
        input.activate = activate;
        input.authorized_urgent = urgent;
        input.busy = true;
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), input),
            TrainDecision::Busy {
                pending_boundary: None
            }
        );
        input.busy = false;
        assert_eq!(
            should_cut_train(&Train::default(), clock.now(), input),
            TrainDecision::Disabled
        );
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), input),
            TrainDecision::Cut {
                boundary,
                cutoff: clock.now(),
                through: pending[0].commit.clone(),
            }
        );
        input.pending = &[];
        assert_eq!(should_cut_train(&enabled(), clock.now(), input), wait);
        input.pending = &pending;
    }
}

#[test]
fn replaces_missed_slots_while_busy_and_cuts_once_from_reconciled_staging() {
    let clock = FakeClock::new(at("2026-12-15T14:00:00Z"));
    let pending = [
        landing("aaaa", "2026-12-15T13:00:00Z"),
        landing("bbbb", "2026-12-16T03:00:00Z"),
        landing("cccc", "2026-12-16T05:00:00Z"),
    ];
    let mut input = window(&pending);
    input.last_handled_boundary = Some(at("2026-12-15T08:00:00Z"));
    input.busy = true;
    for boundary in [
        "2026-12-15T14:00:00Z",
        "2026-12-15T20:00:00Z",
        "2026-12-16T02:00:00Z",
    ] {
        clock.set(at(boundary));
        assert_eq!(
            should_cut_train(&enabled(), clock.now(), input),
            TrainDecision::Busy {
                pending_boundary: Some(clock.now()),
            }
        );
    }
    let boundary = clock.now();
    input.busy = false;
    input.reconciled_at = Some(at("2026-12-16T03:30:00Z"));
    clock.set(at("2026-12-16T04:00:00Z"));
    assert_eq!(
        should_cut_train(&enabled(), clock.now(), input),
        TrainDecision::Cut {
            boundary,
            cutoff: clock.now(),
            through: pending[1].commit.clone(),
        }
    );
    input.last_handled_boundary = Some(boundary);
    input.pending = &pending[2..];
    assert_eq!(
        should_cut_train(&enabled(), clock.now(), input),
        TrainDecision::Wait { boundary }
    );
}

/// Six-hour cuts left receipts waiting longer than the entire promotion target. Replay the
/// first four complete Pacific days of cuts after the long recovery of trains 1 through 8.
/// For each train from 9 through 24, spread its receipts evenly within each hour of arrival.
/// The last two columns are minutes from cut to promotion (including all repairs and repeated
/// verification) and from promotion to reconciliation, rounded up for reconciliation.
const TRAINS: [([u32; 6], u32, u32); 16] = [
    ([1, 12, 5, 10, 17, 5], 91, 1),
    ([2, 5, 9, 12, 4, 0], 170, 1),
    ([20, 18, 6, 5, 27, 15], 167, 2),
    ([4, 7, 8, 7, 6, 5], 155, 2),
    ([5, 9, 5, 10, 11, 4], 48, 1),
    ([2, 7, 7, 8, 3, 0], 117, 1),
    ([8, 14, 10, 6, 1, 6], 177, 2),
    ([4, 4, 9, 19, 7, 3], 182, 1),
    ([8, 14, 6, 5, 4, 12], 128, 1),
    ([3, 3, 5, 9, 2, 3], 146, 1),
    ([15, 8, 8, 3, 6, 11], 143, 2),
    ([8, 3, 6, 10, 4, 0], 82, 2),
    ([4, 6, 7, 6, 2, 3], 154, 67),
    ([3, 10, 7, 12, 8, 6], 147, 115),
    ([7, 10, 9, 8, 5, 10], 175, 16),
    ([5, 11, 3, 5, 12, 23], 189, 37),
];

fn promotion_p90_seconds(policy: &Train) -> f64 {
    let start = at("2026-12-18T02:00:00Z"); // December 17 at 6 PM Pacific.
    let mut hour = start;
    let mut receipts = Vec::new();
    let mut costs = BTreeMap::new();
    for (counts, verify, reconcile) in TRAINS {
        for count in counts {
            for i in 0..count {
                let offset = (f64::from(i) + 0.5) * 3600.0 / f64::from(count);
                receipts.push(AcceptedLanding {
                    commit: Commit::new(format!("{:04x}", receipts.len() + 1)).unwrap(),
                    accepted_at: hour.plus_seconds(offset),
                });
            }
            hour = hour.plus_seconds(3600.0);
        }
        costs.insert(receipts.last().unwrap().commit.clone(), (verify, reconcile));
    }

    // Train 8 reconciled at 10:45 PM Pacific. No later cut can start before that.
    let clock = FakeClock::new(at("2026-12-18T06:45:00Z"));
    let mut last = start;
    let mut reconciled = clock.now();
    let mut lags = Vec::new();
    while lags.len() < receipts.len() {
        assert!(
            clock.now() < hour.plus_seconds(86400.0),
            "receipts still waiting a day after the last arrival"
        );
        let arrived = receipts.partition_point(|r| r.accepted_at <= clock.now());
        let pending = &receipts[lags.len()..arrived];
        let mut input = window(pending);
        input.last_handled_boundary = Some(last);
        input.reconciled_at = Some(reconciled);
        match should_cut_train(policy, clock.now(), input) {
            TrainDecision::Wait { boundary } => {
                last = boundary;
                clock.set(crate::time::next_pacific_boundary(
                    clock.now(),
                    policy.interval_hours,
                ));
            }
            TrainDecision::Cut {
                boundary, through, ..
            } => {
                last = boundary;
                let end = pending.iter().position(|r| r.commit == through).unwrap();
                let members = &pending[..=end];
                // Charge each original train in full where its last receipt ships. Each
                // extra cut pays for a fresh clean run like train 13, including its builds.
                let mut original = members.iter().filter_map(|r| costs.remove(&r.commit));
                let (verify, reconcile) = original.next().unwrap_or((48, 1));
                assert!(original.next().is_none());
                clock.advance(f64::from(verify) * 60.0);
                lags.extend(
                    members
                        .iter()
                        .map(|r| clock.now().seconds_since(r.accepted_at)),
                );
                clock.advance(f64::from(reconcile) * 60.0);
                reconciled = clock.now();
            }
            other => panic!("expected an idle train decision, got {other:?}"),
        }
    }
    assert!(costs.is_empty());
    lags.sort_by(f64::total_cmp);
    lags[(lags.len() * 9).div_ceil(10) - 1]
}

#[test]
fn four_hour_cuts_promote_sooner_than_six_hour_cuts_with_the_same_required_evidence() {
    let text = crate::test_files::read_to_string("ignite.toml").unwrap();
    let mut config = crate::config::Config::parse("ignite.toml", &text).unwrap();
    let live = shared::Policy::from_config(&config);
    let current = promotion_p90_seconds(config.effective_train().unwrap());
    config.train.interval_hours = 6;
    let previous = promotion_p90_seconds(&config.train);
    // A train takes about three hours, so four-hour cuts give up the 3.5-hour target that hourly
    // cuts met in order to leave the machines time between trains.
    assert!(
        current + 3600.0 < previous,
        "promotion p90 was {current} seconds, against {previous} with six-hour cuts"
    );
    assert!(live.same_train_evidence(&shared::Policy::from_config(&config)));
}
