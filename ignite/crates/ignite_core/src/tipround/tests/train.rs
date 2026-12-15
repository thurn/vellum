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
