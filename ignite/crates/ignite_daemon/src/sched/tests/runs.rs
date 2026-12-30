//! `ignite run`: the cores a run may start on, and the class of a long one. The machine is the one
//! of `sched/runs.rs`: eight shared cores, at most five for one command and a `batch` floor of
//! four.

use std::sync::Arc;

use ignite_core::capacity::Floor;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::Reserve;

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
            test: false,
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
            test: false,
        },
    );
    ledger.enqueue(ask(Class::Land, 3), at(LONG_RUN_SECONDS));
    ledger.enqueue(ask(Class::Land, 5), at(LONG_RUN_SECONDS));
    for second in 0..4 {
        ledger.step(at(LONG_RUN_SECONDS + f64::from(second)));
    }
    assert_eq!(held(&ledger)[0], (Class::Batch, 2));
}

/// A justiciar ticket's `ignite test` that asked for every core at `T0` and got all eight.
fn justiciars_test(grows: bool) -> (Ledger, u64) {
    let mut ledger = Ledger::new(limits());
    let request = GrantRequest {
        run: false,
        grows,
        urgency: Some(Urgency::Emergency),
        ..run(Class::Agent)
    };
    let id = ledger.enqueue(request, T0);
    let cores = ledger.step(T0).granted[0].cores;
    assert_eq!(cores, 8);
    let first = if grows { 1 } else { cores };
    ledger.adopt_run(id, tests_record(first));
    (ledger, id)
}

fn tests_record(first: u32) -> RunGrant {
    RunGrant {
        since: T0,
        first,
        limit: 8,
        test: true,
    }
}

/// Takes ten steps, a second apart, from `seconds` on.
fn ten_steps(ledger: &mut Ledger, seconds: f64) {
    for second in 0..10 {
        ledger.step(at(seconds + f64::from(second)));
    }
}

/// On December 24, 2026 such a test held five of one machine's shared cores for two and a half
/// hours while landings waited.
#[test]
fn a_justiciars_long_test_gives_cores_back_to_the_batch_floor_while_others_wait() {
    for waiting in [Class::Land, Class::Agent] {
        let (mut ledger, _) = justiciars_test(true);
        let other = ledger.enqueue(ask(waiting, 5), at(LONG_RUN_SECONDS - 20.0));
        ten_steps(&mut ledger, LONG_RUN_SECONDS - 20.0);
        assert_eq!(held(&ledger), [(Class::Agent, 8)], "it is still urgent");
        ledger.release(other);

        let other = ledger.enqueue(ask(waiting, 5), at(LONG_RUN_SECONDS));
        ten_steps(&mut ledger, LONG_RUN_SECONDS);
        assert_eq!(held(&ledger), [(Class::Batch, 4), (waiting, 4)]);
        // More work waits, and the test keeps the floor.
        let more = ledger.enqueue(ask(waiting, 2), at(LONG_RUN_SECONDS + 10.0));
        ten_steps(&mut ledger, LONG_RUN_SECONDS + 10.0);
        assert_eq!(held(&ledger)[0], (Class::Batch, 4));

        ledger.release(other);
        ledger.release(more);
        ten_steps(&mut ledger, LONG_RUN_SECONDS + 20.0);
        // One command that is not urgent holds at most five of the eight.
        assert_eq!(held(&ledger), [(Class::Batch, 5)]);
    }
}

/// A command that keeps the threads it started with would use its cores whatever its grant said.
#[test]
fn a_justiciars_long_test_that_cannot_run_on_fewer_cores_keeps_its_first_size() {
    let (mut ledger, _) = justiciars_test(false);
    ledger.enqueue(ask(Class::Land, 2), at(LONG_RUN_SECONDS));
    ten_steps(&mut ledger, LONG_RUN_SECONDS);
    assert_eq!(held(&ledger), [(Class::Batch, 8)]);
}

/// A command that a long test starts while nothing waits takes more than the floor, and gives
/// that back too when a landing comes.
#[test]
fn a_command_a_long_test_starts_later_gives_cores_back_too() {
    let mut ledger = Ledger::new(limits());
    let request = GrantRequest {
        run: false,
        grows: true,
        ..run(Class::Batch)
    };
    let id = ledger.enqueue(request, at(LONG_RUN_SECONDS));
    assert_eq!(ledger.step(at(LONG_RUN_SECONDS)).granted[0].cores, 5);
    ledger.adopt_run(id, tests_record(1));
    ledger.enqueue(ask(Class::Land, 4), at(LONG_RUN_SECONDS));
    ten_steps(&mut ledger, LONG_RUN_SECONDS);
    assert_eq!(held(&ledger), [(Class::Batch, 4), (Class::Land, 4)]);
}

#[test]
fn a_restarted_daemon_keeps_the_age_of_a_justiciars_test() {
    let clock = Arc::new(FakeClock::new(at(LONG_RUN_SECONDS - 10.0)));
    let scheduler = Scheduler::new(limits(), clock.clone(), Arc::new(FakeHost::default()));
    scheduler.adopt_all(vec![Adoption {
        class: Class::Agent,
        cores: 8,
        resources: Vec::new(),
        memory_mb: None,
        follow: Some(Follow {
            cores_file: ignite_core::test_files::temp_dir().join("ignite-no-such-test/cores"),
            asked: 12,
            shrinks: false,
        }),
        reserve: None,
        priority_ticket: None,
        urgency: Some(Urgency::Emergency),
        run: Some(tests_record(1)),
    }]);
    let cores = || {
        let classes = scheduler.status().classes;
        let of = |class| classes.iter().find(|c| c.class == class).unwrap().cores;
        (of(Class::Agent), of(Class::Batch))
    };
    assert!(scheduler.try_acquire(&ask(Class::Land, 4)).is_none());
    assert_eq!(cores(), (8, 0));

    // The landing's request makes the scheduler take its next step, in which the test ages.
    clock.advance(10.0);
    assert!(scheduler.try_acquire(&ask(Class::Land, 4)).is_none());
    let (agent, batch) = cores();
    assert_eq!(agent, 0);
    assert!(batch < 8, "it gives cores back");
}

/// When a request declines to start short while lower classes can return cores, the next
/// eligible command behind it starts on the available cores instead of leaving them idle,
/// while every blocked command preserves its own reason.
#[test]
fn an_eligible_command_starts_when_an_earlier_waiter_declines_to_reclaim() {
    use crate::sched::ledger::Blocker;

    // Two free cores: a rushed four-core waiter declines to reclaim, so the two-core waiter
    // behind it starts immediately and a third waiter keeps `EarlierRequests`.
    let mut ledger = Ledger::new(limits());
    ledger.adopt(Class::Agent, 6, Vec::new(), None, None, true);
    let reclaiming = ledger.enqueue(
        GrantRequest {
            urgency: Some(Urgency::Rush),
            ..ask(Class::Land, 4)
        },
        T0,
    );
    let eligible = ledger.enqueue(ask(Class::Land, 2), T0);
    let behind = ledger.enqueue(ask(Class::Land, 2), at(1.0));
    let step = ledger.step(at(1.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(eligible, 2)]);
    assert_eq!(
        step.blocked,
        [
            (reclaiming, Blocker::Reclaiming),
            (behind, Blocker::EarlierRequests),
        ]
    );

    // One free core: even when only one core is free, a small command behind the reclaiming
    // waiter is reconsidered and starts on it.
    let mut ledger = Ledger::new(limits());
    ledger.adopt(Class::Agent, 7, Vec::new(), None, None, true);
    let reclaiming = ledger.enqueue(
        GrantRequest {
            urgency: Some(Urgency::Rush),
            ..ask(Class::Land, 4)
        },
        T0,
    );
    let small = ledger.enqueue(ask(Class::Land, 1), T0);
    let third = ledger.enqueue(ask(Class::Land, 1), at(1.0));
    let step = ledger.step(at(1.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(small, 1)]);
    assert_eq!(
        step.blocked,
        [
            (reclaiming, Blocker::Reclaiming),
            (third, Blocker::EarlierRequests),
        ]
    );
}

/// Across two capacity changes on a fake clock, a blocked command updates its wait reason as
/// each change happens and reconciles the entire elapsed wait without double charging.
#[test]
fn a_blocked_command_reconciles_its_core_wait_across_capacity_changes() {
    use crate::steps::{Kind, Steps, Work};

    let clock = Arc::new(FakeClock::new(T0));
    let scheduler = Arc::new(Scheduler::new(
        limits(),
        clock.clone(),
        Arc::new(FakeHost::default()),
    ));
    let agent = scheduler
        .try_acquire(&GrantRequest {
            shrinks: true,
            ..ask(Class::Agent, 5)
        })
        .unwrap();
    let land_holder = scheduler.try_acquire(&ask(Class::Land, 3)).unwrap();

    let steps = Steps::new(clock.clone());
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let waiter = {
        let scheduler = Arc::clone(&scheduler);
        let land = Arc::clone(&land);
        std::thread::spawn(move || {
            let _entered = land.enter();
            scheduler.acquire(&ask(Class::Land, 5))
        })
    };
    while !land.view().waiting_for_cores {
        std::thread::yield_now();
    }
    // Wait for `acquire_since` to finish recording its wait target and release the scheduler lock.
    let _ = scheduler.status();

    // 4 s blocked by full shared pool (still under `RECLAIM_SECONDS`), then capacity change 1
    // releases 3 cores (4 free total, still short of the 5 wanted) while the shrinking agent
    // build can still return cores (`Blocker::Reclaiming`).
    clock.advance(4.0);
    scheduler.release(&land_holder);

    // 5 s blocked by reclaiming, then capacity change 2 releases the agent build and grants.
    clock.advance(5.0);
    scheduler.release(&agent);

    let grant = waiter.join().unwrap();
    assert_eq!(grant.cores, 5);
    scheduler.release(&grant);

    let finished = land.test_snapshot();
    assert_eq!(finished.by, [("cores".into(), 9.0)]);
    assert_eq!(
        finished.details.get("cores").map(String::as_str),
        Some(
            "5 s: lower-priority grants returning cores; \
             4 s: shared core pool exhausted (8 of 8 cores counted for Ignite grants, 0 for outside load)"
        )
    );
}

#[test]
fn a_resource_blocked_batch_does_not_keep_released_cores_from_a_build() {
    use crate::sched::ledger::Blocker;
    use ignite_core::traits::Clock;

    let clock = FakeClock::new(T0);
    let mut ledger = Ledger::new(limits());
    let owner = ledger.enqueue(super::with_resource(Class::Land, 4, "oracle"), clock.now());
    let other = ledger.enqueue(ask(Class::Land, 4), clock.now());
    assert_eq!(ledger.step(clock.now()).granted.len(), 2);
    let batch = ledger.enqueue(super::with_resource(Class::Batch, 4, "oracle"), clock.now());
    let build = ledger.enqueue(
        GrantRequest {
            shrinks: true,
            cores_file: Some("cores".into()),
            ..ask(Class::Land, 4)
        },
        clock.now(),
    );
    let first = ledger.step(clock.now());
    assert!(matches!(first.blocked.as_slice(), [
        (b, Blocker::SharedCores { committed: 8, .. }),
        (q, Blocker::Resource { .. })
    ] if *b == build && *q == batch));

    clock.advance(5.0);
    ledger.release(other);
    let released = ledger.step(clock.now());
    assert_eq!(
        released
            .granted
            .iter()
            .map(|g| (g.id, g.cores))
            .collect::<Vec<_>>(),
        [(build, 4)],
        "{:?}",
        released.blocked
    );
    assert!(
        matches!(released.blocked.as_slice(), [(id, Blocker::Resource { .. })] if *id == batch)
    );
    assert_eq!(ledger.status().committed, 8);

    // As soon as the resource is free, the batch floor applies even with another landing queued.
    clock.advance(60.0);
    ledger.release(owner);
    ledger.enqueue(ask(Class::Land, 4), clock.now());
    let ready = ledger.step(clock.now());
    assert_eq!(
        ready
            .granted
            .iter()
            .map(|g| (g.id, g.cores))
            .collect::<Vec<_>>(),
        [(batch, 4)]
    );
    assert_eq!(ledger.status().committed, 8);
}

/// A tip round's check that plays in the oracle engines and needs `memory_mb` of memory.
fn oracle_check_of_a_round(memory_mb: u64) -> GrantRequest {
    GrantRequest {
        reserve: Some(Reserve::TipRound),
        memory_mb: Some(memory_mb),
        ..super::with_resource(Class::Tip, 1, "oracle")
    }
}

fn started(ledger: &mut Ledger, seconds: f64) -> Vec<u64> {
    let step = ledger.step(at(seconds));
    step.granted.iter().map(|g| g.id).collect()
}

/// The oracle engines are free, but the tip round's check that is first in line for them waits
/// for memory. A landing's check that fits plays meanwhile. The round's check waits for that one
/// command to end, however much memory comes free, and is then ahead of later landings again.
#[test]
fn a_check_that_waits_for_memory_does_not_keep_a_free_resource_from_a_landing() {
    let mut ledger = Ledger::new(limits());
    let busy = ledger.enqueue(ask(Class::Agent, 2), T0);
    assert_eq!(started(&mut ledger, 0.0), [busy]);
    ledger.observe(Some(0.0), Some(2_000));
    let round = ledger.enqueue(oracle_check_of_a_round(8_000), at(1.0));
    let landing = ledger.enqueue(super::with_resource(Class::Land, 2, "oracle"), at(2.0));
    assert_eq!(started(&mut ledger, 2.0), [landing]);

    ledger.observe(Some(0.0), Some(16_000));
    let later = ledger.enqueue(super::with_resource(Class::Land, 2, "oracle"), at(3.0));
    assert!(
        started(&mut ledger, 3.0).is_empty(),
        "one command at a time"
    );
    ledger.release(landing);
    assert_eq!(started(&mut ledger, 4.0), [round]);
    assert!(
        started(&mut ledger, 5.0).is_empty(),
        "one command at a time"
    );
    ledger.release(round);
    assert_eq!(started(&mut ledger, 6.0), [later]);
}

/// A check that needs the oracle engines and a second resource, which a long command holds, does
/// not keep the engines unused until that command ends.
#[test]
fn a_check_that_waits_for_one_resource_does_not_keep_another_from_a_landing() {
    let mut ledger = Ledger::new(limits());
    let guest = ledger.enqueue(super::with_resource(Class::Agent, 1, "bench-vm"), T0);
    assert_eq!(started(&mut ledger, 0.0), [guest]);
    let mut both = oracle_check_of_a_round(1);
    both.resources.push("bench-vm".to_owned());
    let both = ledger.enqueue(both, at(1.0));
    let landing = ledger.enqueue(super::with_resource(Class::Land, 1, "oracle"), at(2.0));
    assert_eq!(started(&mut ledger, 2.0), [landing]);
    ledger.release(guest);
    assert!(
        started(&mut ledger, 3.0).is_empty(),
        "one command at a time"
    );
    ledger.release(landing);
    assert_eq!(started(&mut ledger, 4.0), [both]);
}

/// Every shared core and every core of the tip reserve is held, so a platform sweep that asked
/// first for the oracle engines cannot start. A landing's check that has waited long enough to
/// start on an idle core the shared ones do not count plays meanwhile.
#[test]
fn a_sweep_without_a_core_does_not_keep_a_free_resource_from_a_landing() {
    let mut ledger = Ledger::new(Limits {
        reserved: 2,
        tip_build: 2,
        ..limits()
    });
    let on_reserve = |reserve, request: GrantRequest| GrantRequest {
        reserve: Some(reserve),
        ..request
    };
    ledger.enqueue(ask(Class::Agent, 5), T0);
    ledger.enqueue(ask(Class::Agent, 3), T0);
    assert_eq!(started(&mut ledger, 0.0).len(), 2);
    let round = ledger.enqueue(on_reserve(Reserve::TipRound, ask(Class::Tip, 2)), T0);
    assert_eq!(started(&mut ledger, 0.0), [round]);
    assert_eq!(ledger.status().committed, 8);
    let sweep = super::with_resource(Class::Tip, 1, "oracle");
    let sweep = ledger.enqueue(on_reserve(Reserve::Sweep, sweep), at(1.0));
    let landing = ledger.enqueue(super::with_resource(Class::Land, 1, "oracle"), at(2.0));
    ledger.observe(Some(0.0), None);
    assert_eq!(started(&mut ledger, 60.0), [landing]);

    ledger.release(round);
    assert!(
        started(&mut ledger, 61.0).is_empty(),
        "one command at a time"
    );
    let later = ledger.enqueue(super::with_resource(Class::Land, 1, "oracle"), at(62.0));
    ledger.release(landing);
    assert_eq!(started(&mut ledger, 63.0), [sweep]);
    assert!(!ledger.holds(later));
}

/// A check of a round that only lacks a core keeps the free resource, because it gets the next
/// core. When its work is cancelled, a landing's check takes the resource at once. When the
/// command that holds the resource is told to stop, nothing else starts until it has ended.
#[test]
fn cancelling_a_check_hands_its_resource_on_only_once_its_command_ended() {
    let mut ledger = Ledger::new(limits());
    let busy = ledger.enqueue(ask(Class::Agent, 5), T0);
    let other = ledger.enqueue(ask(Class::Agent, 3), T0);
    assert_eq!(started(&mut ledger, 0.0).len(), 2);
    assert_eq!(ledger.status().committed, 8);
    let round = ledger.enqueue(oracle_check_of_a_round(1), at(1.0));
    let landing = ledger.enqueue(super::with_resource(Class::Land, 1, "oracle"), at(2.0));
    ledger.observe(Some(0.0), None);
    assert!(started(&mut ledger, 2.0).is_empty());
    ledger.release(round);
    ledger.release(other);
    assert_eq!(started(&mut ledger, 3.0), [landing]);
    ledger.release(landing);
    ledger.release(busy);

    let idle = ledger.enqueue(super::with_resource(Class::Idle, 1, "oracle"), at(4.0));
    assert_eq!(started(&mut ledger, 4.0), [idle]);
    let next = ledger.enqueue(super::with_resource(Class::Land, 1, "oracle"), at(5.0));
    let stopping = ledger.step(at(5.0));
    assert_eq!(stopping.stop, [idle]);
    assert!(
        stopping.granted.is_empty(),
        "the stopped command still runs"
    );
    assert!(started(&mut ledger, 6.0).is_empty(), "it has not ended yet");
    ledger.release(idle);
    assert_eq!(started(&mut ledger, 7.0), [next]);
}
