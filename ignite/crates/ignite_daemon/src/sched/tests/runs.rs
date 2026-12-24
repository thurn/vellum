//! `ignite run`: the cores a run may start on, and the class of a long one. The machine is the one
//! of `sched/runs.rs`: eight shared cores, at most five for one command and a `batch` floor of
//! four.

use std::sync::Arc;

use ignite_core::capacity::Floor;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::{FakeHost, T0, ask, at};
use crate::sched::{
    Adoption, Follow, GrantRequest, LONG_RUN_SECONDS, Ledger, Limits, RunGrant, Scheduler, Urgency,
};

fn limits() -> Limits {
    Limits {
        cores: 8,
        floor: Floor { batch: 4, tip: 2 },
        ..super::limits()
    }
}

/// A run that asks for every core, as `ignite run` does without `--cores`.
fn run(class: Class) -> GrantRequest {
    GrantRequest {
        run: true,
        cores_file: Some("/runs/a/cores".into()),
        ..ask(class, 12)
    }
}

/// The class and cores of every grant held, in the order they were made.
fn held(ledger: &Ledger) -> Vec<(Class, u32)> {
    let holders = ledger.holders();
    holders.iter().map(|&(c, cores, _)| (c, cores)).collect()
}

#[test]
fn a_run_that_cannot_give_cores_back_holds_at_most_the_batch_floor() {
    let urgent = GrantRequest {
        urgency: Some(Urgency::Emergency),
        ..run(Class::Agent)
    };
    for request in [run(Class::Agent), run(Class::Batch), urgent] {
        let class = request.class;
        let mut ledger = Ledger::new(limits());
        ledger.enqueue(request, T0);
        assert_eq!(ledger.step(T0).granted[0].cores, 4);
        // Four cores stay free, and the run's threads could not use them.
        ledger.step(at(5.0));
        assert_eq!(held(&ledger), [(class, 4)]);
    }

    let mut ledger = Ledger::new(limits());
    let grows = GrantRequest {
        grows: true,
        ..run(Class::Agent)
    };
    ledger.enqueue(grows, T0);
    assert_eq!(ledger.step(T0).granted[0].cores, 5, "it can give them back");

    // Where one command may hold less than the floor, that is the limit.
    let mut ledger = Ledger::new(Limits {
        cores: 4,
        ..limits()
    });
    ledger.enqueue(run(Class::Agent), T0);
    assert_eq!(ledger.step(T0).granted[0].cores, 2);
}

/// Two cores are free, a landing wants four, and a second long run waits too.
#[test]
fn a_second_long_run_waits_while_a_landing_waits() {
    for (seconds, second_starts) in [(LONG_RUN_SECONDS - 1.0, true), (LONG_RUN_SECONDS, false)] {
        let mut ledger = Ledger::new(limits());
        ledger.enqueue(
            GrantRequest {
                urgency: Some(Urgency::Emergency),
                ..run(Class::Agent)
            },
            T0,
        );
        ledger.enqueue(ask(Class::Land, 2), T0);
        assert_eq!(ledger.step(T0).granted.len(), 2);

        let second = ledger.enqueue(run(Class::Batch), at(seconds));
        let landing = ledger.enqueue(ask(Class::Land, 4), at(seconds));
        let step = ledger.step(at(seconds));
        let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
        // Until the first run counts as `batch`, the floor's cores are free for the second.
        let expected = if second_starts { second } else { landing };
        assert_eq!(granted, [(expected, 2)], "after {seconds} s");
    }
}

#[test]
fn a_run_that_became_batch_gives_back_what_it_grew_by_and_no_floor_is_kept_for_it() {
    let mut ledger = Ledger::new(limits());
    let blocker = ledger.enqueue(ask(Class::Land, 5), T0);
    let other = ledger.enqueue(ask(Class::Land, 2), T0);
    let grows = GrantRequest {
        grows: true,
        ..run(Class::Agent)
    };
    ledger.enqueue(grows, T0);
    ledger.step(T0);
    ledger.release(other);
    ledger.step(at(1.0));
    let (agent, land) = (Class::Agent, Class::Land);
    assert_eq!(held(&ledger), [(land, 5), (agent, 3)]);

    // It is under the floor of four, and gives its growth back all the same.
    let landing = ledger.enqueue(ask(Class::Land, 2), at(LONG_RUN_SECONDS));
    ledger.step(at(LONG_RUN_SECONDS));
    ledger.step(at(LONG_RUN_SECONDS + 1.0));
    ledger.step(at(LONG_RUN_SECONDS + 2.0));
    assert!(ledger.holds(landing));
    assert_eq!(held(&ledger)[1], (Class::Batch, 1));
    ledger.release(blocker);
    ledger.enqueue(ask(Class::Land, 5), at(LONG_RUN_SECONDS + 3.0));
    let step = ledger.step(at(LONG_RUN_SECONDS + 3.0));
    assert_eq!(step.granted[0].cores, 5, "no core is kept for the run");
}

/// A daemon restarted while a run went on counted it as the class it started in, and took the
/// size it had grown to for the size it started at.
#[test]
fn a_restarted_daemon_holds_a_run_to_the_same_rules() {
    let clock = Arc::new(FakeClock::new(at(LONG_RUN_SECONDS - 10.0)));
    let scheduler = Scheduler::new(limits(), clock.clone(), Arc::new(FakeHost::default()));
    let adopted = |cores, first, limit, since: Timestamp| Adoption {
        class: Class::Agent,
        cores,
        resources: Vec::new(),
        memory_mb: None,
        follow: Some(Follow {
            cores_file: ignite_core::test_files::temp_dir().join("ignite-no-such-run/cores"),
            asked: 12,
            shrinks: false,
        }),
        reserve: None,
        priority_ticket: None,
        urgency: Some(Urgency::Emergency),
        run: Some(RunGrant {
            since,
            first,
            limit,
        }),
    };
    scheduler.adopt_all(vec![adopted(4, 4, 4, T0)]);
    let cores = |class: Class| {
        let classes = scheduler.status().classes;
        classes.iter().find(|c| c.class == class).unwrap().cores
    };
    assert_eq!(cores(Class::Agent), 4, "it does not grow past its limit");
    let _landing = scheduler.try_acquire(&ask(Class::Land, 4)).unwrap();

    clock.advance(10.0);
    scheduler.sample();
    assert_eq!((cores(Class::Agent), cores(Class::Batch)), (0, 4));
    assert!(scheduler.try_acquire(&run(Class::Batch)).is_none());

    // A run adopted at five cores that started on two gives three back to a landing.
    let mut ledger = Ledger::new(limits());
    let id = ledger.adopt(Class::Agent, 5, Vec::new(), None, Some(5), false);
    ledger.adopt_run(
        id,
        RunGrant {
            since: T0,
            first: 2,
            limit: 5,
        },
    );
    ledger.enqueue(ask(Class::Land, 3), at(LONG_RUN_SECONDS));
    ledger.enqueue(ask(Class::Land, 5), at(LONG_RUN_SECONDS));
    for second in 0..4 {
        ledger.step(at(LONG_RUN_SECONDS + f64::from(second)));
    }
    assert_eq!(held(&ledger)[0], (Class::Batch, 2));
}
