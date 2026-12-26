//! Tip and express reserve ownership, and loans to agents when those reserves are idle.

use std::collections::BTreeMap;
use std::sync::Arc;

use ignite_core::capacity::Floor;
use ignite_core::config::Os;
use ignite_core::fakes::FakeClock;
use ignite_core::ids::TicketId;
use ignite_core::protocol::Class;
use ignite_core::traits::Reserve;

use super::{FakeHost, T0, ask, at, derived_limits, limits, with_resource};
use crate::sched::{Adoption, GrantRequest, Ledger, Limits, Scheduler};

/// 28 logical cores: 24 shared and 4 kept for the tip round's builds.
fn with_reserve() -> Limits {
    Limits {
        cores: 24,
        reserved: 4,
        tip_build: 4,
        ..limits()
    }
}

fn tip_build(cores: u32) -> GrantRequest {
    GrantRequest {
        reserve: Some(Reserve::TipBuild),
        ..ask(Class::Tip, cores)
    }
}

#[test]
fn command_admission_waits_for_os_memory_pressure_to_clear_or_grants_to_drain() {
    let host = Arc::new(FakeHost::default());
    let scheduler = Scheduler::new(with_reserve(), Arc::new(FakeClock::new(T0)), host.clone());
    let agent = ask(Class::Agent, 4);
    let tip = tip_build(4);
    let held = scheduler.try_acquire(&agent).unwrap();
    *host.free_memory_mb.lock().unwrap() = Some(8_000);
    *host.active_memory_pressure.lock().unwrap() = Some(true);
    scheduler.sample();
    assert!(scheduler.status().memory_pressed);
    assert!(scheduler.try_acquire(&agent).is_none());
    assert!(scheduler.try_acquire(&tip).is_none());

    scheduler.release(&held);
    let held = scheduler.try_acquire(&tip).unwrap();
    assert!(scheduler.try_acquire(&agent).is_none());

    *host.active_memory_pressure.lock().unwrap() = Some(false);
    scheduler.sample();
    assert!(!scheduler.status().memory_pressed);
    assert!(scheduler.try_acquire(&agent).is_some());
    scheduler.release(&held);
}

#[test]
fn the_tip_reserve_is_left_out_of_the_cores_handed_out() {
    let limits = derived_limits(Os::Macos, 18, 18);
    assert_eq!((limits.cores, limits.reserved, limits.tip_build), (9, 9, 6));
    assert_eq!(limits.machine_cores(), 18);
    // At least one core is handed out, and the express lane's cores come first.
    let small = derived_limits(Os::Macos, 4, 4);
    assert_eq!((small.cores, small.reserved, small.tip_build), (1, 3, 1));
    assert_eq!(small.machine_cores(), 4);
}

/// Every shared core is granted to agent work and the rest of the machine is busy outside
/// Ignite; a tip round's build still starts at once on the reserve.
#[test]
fn a_tip_build_starts_at_once_on_the_reserve_when_nothing_else_is_free() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.enqueue(ask(Class::Agent, 8), T0);
    ledger.step(T0);
    assert_eq!(ledger.status().granted, 24);
    ledger.observe(Some(1.0), None);
    let build = ledger.enqueue(tip_build(8), T0);
    let step = ledger.step(at(1.0));
    assert_eq!(step.granted.len(), 1);
    assert_eq!((step.granted[0].id, step.granted[0].cores), (build, 4));
    let status = ledger.status();
    assert_eq!((status.tip_build, status.tip_build_used), (4, 4));
    // The shared cores do not count the reserve's.
    assert_eq!(status.granted, 24);
}

#[test]
fn a_tip_build_takes_the_rest_of_what_it_wants_from_the_shared_cores() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.step(T0);
    ledger.enqueue(tip_build(10), T0);
    let step = ledger.step(T0);
    assert_eq!(step.granted[0].cores, 10);
    let status = ledger.status();
    assert_eq!((status.granted, status.tip_build_used), (22, 4));
}

fn tip_round(cores: u32) -> GrantRequest {
    GrantRequest {
        reserve: Some(Reserve::TipRound),
        ..ask(Class::Tip, cores)
    }
}

/// Agents hold every shared core. A tip round's check before `master` moves starts at once on
/// the reserve, while a `tip` command after the move waits for shared cores.
#[test]
fn a_check_before_the_move_starts_on_the_reserve_and_one_after_it_waits() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.enqueue(ask(Class::Agent, 8), T0);
    ledger.step(T0);
    assert_eq!(ledger.status().granted, 24);
    let after = ledger.enqueue(ask(Class::Tip, 2), at(1.0));
    let before = ledger.enqueue(tip_round(6), at(2.0));
    let step = ledger.step(at(2.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(before, 4)]);
    assert_eq!(ledger.status().tip_build_used, 4);
    assert!(ledger.step(at(30.0)).granted.iter().all(|g| g.id != after));
}

/// Build checks come first on the reserve: a waiting tip build takes it before a check of the
/// same round that asked earlier, and the check gets what is left.
#[test]
fn tip_builds_take_the_reserve_before_the_rounds_other_checks() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.enqueue(ask(Class::Agent, 8), T0);
    ledger.step(T0);
    assert_eq!(ledger.status().granted, 24);
    let check = ledger.enqueue(tip_round(4), at(1.0));
    let build = ledger.enqueue(tip_build(3), at(2.0));
    let step = ledger.step(at(2.0));
    let mut granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    granted.sort_unstable();
    assert_eq!(granted, [(check, 1), (build, 3)]);
}

#[test]
fn landings_borrow_idle_reserve_cores_when_long_commands_fill_the_shared_pool() {
    // Five fixed commands on a ten-core machine fill the shared pool while three reserve
    // cores remain idle; landing commands borrow all three immediately and hand them off.
    let limits = derived_limits(Os::Macos, 10, 10);
    assert_eq!((limits.cores, limits.reserved), (5, 5));
    let mut ledger = Ledger::new(limits);
    for _ in 0..5 {
        ledger.enqueue(ask(Class::Batch, 1), T0);
    }
    assert_eq!(ledger.step(T0).granted.len(), 5);
    ledger.observe(Some(0.68), Some(8000));
    let first = ledger.enqueue(ask(Class::Land, 1), at(1.0));
    let second = ledger.enqueue(ask(Class::Land, 1), at(1.0));
    let third = ledger.enqueue(ask(Class::Land, 1), at(1.0));
    let fourth = ledger.enqueue(ask(Class::Land, 1), at(1.0));
    let step = ledger.step(at(1.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(first, 1), (second, 1), (third, 1)]);
    assert_eq!(ledger.status().committed, 5);
    assert_eq!(ledger.status().agent_borrowed, 3);
    assert!(ledger.step(at(2.0)).granted.is_empty());
    assert!(ledger.release(first));
    assert_eq!(ledger.step(at(3.0)).granted[0].id, fourth);
}

#[test]
fn a_landing_waits_for_idle_capacity_and_returns_its_loan_to_the_tip_build() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Batch, 12), T0);
    ledger.enqueue(ask(Class::Batch, 12), T0);
    ledger.step(T0);
    let land = ledger.enqueue(ask(Class::Land, 4), at(1.0));
    ledger.observe(Some(1.0), None);
    assert!(ledger.step(at(1.0)).granted.is_empty());

    ledger.observe(Some(24.0 / 28.0), None);
    let step = ledger.step(at(2.0));
    assert_eq!((step.granted[0].id, step.granted[0].cores), (land, 4));
    let build = ledger.enqueue(tip_build(4), at(3.0));
    let step = ledger.step(at(3.0));
    assert_eq!((step.granted[0].id, step.granted[0].cores), (build, 4));
    assert_eq!(ledger.status().agent_borrowed, 0);
    assert_eq!(ledger.status().committed, 28);
    assert!(ledger.holds(land));
}

#[test]
fn a_landing_loan_still_requires_free_resources_and_memory() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(with_resource(Class::Batch, 12, "oracle"), T0);
    ledger.enqueue(ask(Class::Batch, 12), T0);
    ledger.step(T0);
    ledger.observe(Some(24.0 / 28.0), Some(8000));
    ledger.enqueue(with_resource(Class::Land, 1, "oracle"), at(1.0));
    let mut large = ask(Class::Land, 1);
    large.memory_mb = Some(9000);
    ledger.enqueue(large, at(1.0));
    assert!(ledger.step(at(1.0)).granted.is_empty());

    let ready = ledger.enqueue(ask(Class::Land, 1), at(2.0));
    let step = ledger.step(at(2.0));
    assert_eq!(step.granted.len(), 1);
    assert_eq!(step.granted[0].id, ready);
}

#[test]
fn ordinary_tip_requests_cannot_borrow_idle_reserve_cores() {
    let mut ledger = Ledger::new(Limits {
        floor: Floor::default(),
        one_session: false,
        ..with_reserve()
    });
    ledger.enqueue(ask(Class::Land, 16), T0);
    ledger.enqueue(ask(Class::Land, 16), T0);
    ledger.enqueue(ask(Class::Tip, 4), T0);
    let step = ledger.step(T0);
    let cores: Vec<u32> = step.granted.iter().map(|g| g.cores).collect();
    assert_eq!(cores, [16, 12], "the tip request without the reserve waits");
    assert_eq!(ledger.status().agent_borrowed, 4);
    assert_eq!(ledger.status().tip_build_used, 0);
    assert!(ledger.step(at(20.0)).granted.is_empty());
}

#[test]
fn landings_borrow_unused_tip_cores_immediately_and_yield_them_to_tip_builds() {
    let mut ledger = Ledger::new(Limits {
        cores: 8,
        reserved: 6,
        tip_build: 6,
        ..limits()
    });
    ledger.enqueue(ask(Class::Batch, 4), T0);
    ledger.enqueue(ask(Class::Batch, 4), T0);
    assert_eq!(ledger.step(T0).granted.len(), 2);

    let growing = ledger.enqueue(
        GrantRequest {
            shrinks: true,
            grows: true,
            cores_file: Some("cores".into()),
            ..ask(Class::Land, 4)
        },
        at(1.0),
    );
    let fixed = ledger.enqueue(ask(Class::Land, 2), at(1.0));
    let step = ledger.step(at(1.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(fixed, 2), (growing, 4)]);
    assert_eq!(
        (
            ledger.status().agent_borrowed,
            ledger.status().tip_build_used
        ),
        (6, 0)
    );

    let tip = ledger.enqueue(tip_build(5), at(2.0));
    let step = ledger.step(at(2.0));
    assert_eq!((step.granted[0].id, step.granted[0].cores), (tip, 5));
    assert_eq!(step.resized, [(growing, 1)]);
    assert_eq!(
        (
            ledger.status().agent_borrowed,
            ledger.status().tip_build_used
        ),
        (0, 5)
    );
}

#[test]
fn two_tip_builds_share_the_reserve_in_arrival_order() {
    let mut ledger = Ledger::new(with_reserve());
    for _ in 0..2 {
        ledger.enqueue(ask(Class::Land, 16), T0);
    }
    ledger.step(T0);
    let first = ledger.enqueue(tip_build(3), at(1.0));
    let second = ledger.enqueue(tip_build(3), at(2.0));
    let third = ledger.enqueue(tip_build(3), at(3.0));
    let step = ledger.step(at(3.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(first, 3), (second, 1)]);
    // The third waits until a reserved grant ends, and the reserve is free again.
    assert!(ledger.release(first));
    let step = ledger.step(at(4.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(third, 3)]);
    assert!(ledger.release(second));
    assert!(ledger.release(third));
    assert_eq!(ledger.status().tip_build_used, 0);
}

#[test]
fn a_shrinking_tip_build_gives_no_cores_back_to_landings() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(
        GrantRequest {
            shrinks: true,
            ..tip_build(12)
        },
        T0,
    );
    assert_eq!(ledger.step(T0).granted[0].cores, 12);
    // Land fills the rest of the shared cores and asks for more, but a tip build is scheduled
    // ahead of `land`, so it keeps all it holds. It is still reported in `tip`.
    ledger.enqueue(ask(Class::Land, 16), T0);
    ledger.enqueue(ask(Class::Land, 16), T0);
    for second in 1..40 {
        ledger.step(at(f64::from(second)));
    }
    let tip = ledger.status().classes[2].cores;
    assert_eq!(tip, 12);
}

/// Eight shared cores are free and an agent build and a landing build wait for them; a tip
/// round's build asked for later still takes them, with the reserve, before either starts.
#[test]
fn a_tip_build_is_granted_cores_before_waiting_agent_and_landing_builds() {
    let mut ledger = Ledger::new(Limits {
        floor: Floor::default(),
        one_session: false,
        ..with_reserve()
    });
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.step(T0);
    let agent = ledger.enqueue(ask(Class::Agent, 8), at(1.0));
    let land = ledger.enqueue(ask(Class::Land, 8), at(2.0));
    let build = ledger.enqueue(tip_build(12), at(3.0));
    let step = ledger.step(at(3.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(build, 12)]);
    // The landing takes the shared cores next. The agent can start on the idle tip reserve.
    assert!(ledger.release(build));
    let step = ledger.step(at(4.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(land, 8), (agent, 4)]);
    assert_eq!(ledger.status().agent_borrowed, 4);
}

/// Shrinking agent builds hold every shared core; a growing tip build starts on the reserve,
/// and the agent builds give their cores back to it one a step until it has what it asked for.
#[test]
fn shrinking_agent_builds_give_their_shared_cores_back_to_a_tip_build() {
    let mut ledger = Ledger::new(with_reserve());
    for _ in 0..2 {
        ledger.enqueue(
            GrantRequest {
                shrinks: true,
                ..ask(Class::Agent, 12)
            },
            T0,
        );
    }
    ledger.step(T0);
    assert_eq!(ledger.status().granted, 24);
    ledger.enqueue(
        GrantRequest {
            grows: true,
            cores_file: Some(std::path::PathBuf::from("cores")),
            ..tip_build(12)
        },
        at(1.0),
    );
    assert_eq!(ledger.step(at(1.0)).granted[0].cores, 4);
    for second in 2..20 {
        ledger.step(at(f64::from(second)));
    }
    let classes = ledger.status().classes;
    assert_eq!((classes[1].cores, classes[2].cores), (16, 12));
}

/// A restarted daemon takes over a tip build's grant: it holds the reserve until it is
/// released, and no new tip build takes those cores in the meantime.
#[test]
fn an_adopted_tip_build_holds_the_reserve_until_released() {
    let clock = Arc::new(FakeClock::new(T0));
    let host = Arc::new(FakeHost::default());
    let scheduler = Scheduler::new(with_reserve(), clock, host);
    let adopted = scheduler.adopt_all(vec![Adoption {
        class: Class::Tip,
        cores: 4,
        resources: Vec::new(),
        memory_mb: None,
        follow: None,
        reserve: Some(Reserve::TipBuild),
        priority_ticket: None,
        urgency: None,
        run: None,
    }]);
    assert_eq!(scheduler.status().tip_build_used, 4);
    assert_eq!(scheduler.status().granted, 0);
    scheduler.release(&adopted[0]);
    assert_eq!(scheduler.status().tip_build_used, 0);
}

/// The express lane borrows what is free when it starts, and idle cores of the tip reserve
/// count as free, so keeping them for the tip round does not slow an update of Ignite. A tip
/// build that arrives during the loan still starts on the whole reserve.
#[test]
fn the_express_lane_borrows_the_idle_reserve_and_a_tip_build_still_gets_it() {
    let clock = Arc::new(FakeClock::new(T0));
    let host = Arc::new(FakeHost::default());
    let scheduler = Scheduler::new(with_reserve(), clock, host);
    let agent = scheduler.acquire(&ask(Class::Agent, 16));
    let loan = scheduler.try_borrow(12).unwrap();
    assert_eq!(
        loan.cores, 12,
        "8 shared cores and the 4 idle reserved ones"
    );
    // A second loan finds the reserve already lent.
    scheduler.release(&agent);
    let second = scheduler.try_borrow(12).unwrap();
    assert_eq!(second.cores, 12);
    scheduler.release(&second);
    // Nothing shared is free, yet a loan gets the idle reserve alone.
    let filler = scheduler.acquire(&ask(Class::Agent, 16));
    scheduler.release_id(loan.id);
    let filler2 = scheduler.acquire(&ask(Class::Agent, 8));
    let reserve_only = scheduler.try_borrow(12).unwrap();
    assert_eq!(reserve_only.cores, 4);
    let build = scheduler.try_acquire(&tip_build(4)).unwrap();
    assert_eq!(build.cores, 4, "the loan does not hold the reserve back");
    scheduler.release(&reserve_only);
    // With no idle reserve and nothing shared free, nothing is lent.
    assert!(scheduler.try_borrow(12).is_none());
    for grant in [&filler, &filler2, &build] {
        scheduler.release(grant);
    }
}

/// With no tip reserve a `Reserve::TipBuild` request is still served first, from the shared
/// cores alone.
#[test]
fn without_a_reserve_a_tip_build_is_served_first_from_the_shared_cores() {
    let mut ledger = Ledger::new(Limits {
        floor: Floor::default(),
        one_session: false,
        ..limits()
    });
    ledger.enqueue(ask(Class::Land, 16), T0);
    ledger.enqueue(ask(Class::Land, 16), T0);
    let build = ledger.enqueue(tip_build(4), T0);
    let step = ledger.step(T0);
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted[0], (build, 4));
    assert_eq!(ledger.status().tip_build_used, 0);
    let express = ledger.begin_express(None, T0);
    assert!(ledger.finish_express(express, 4).is_none());
}

#[test]
fn master_blocking_work_follows_tip_builds_and_goes_ahead_of_older_agent_work() {
    let mut ledger = Ledger::new(Limits {
        floor: Floor::default(),
        one_session: false,
        ..with_reserve()
    });
    let running = ledger.enqueue(ask(Class::Agent, 16), T0);
    let finishing = ledger.enqueue(ask(Class::Agent, 8), T0);
    assert_eq!(ledger.step(T0).granted.len(), 2);
    let express = ledger.begin_express(None, T0);
    assert_eq!(ledger.finish_express(express, 4), Some(4));

    let feature = ledger.enqueue(ask(Class::Agent, 1), T0);
    let now = at(super::super::AGED_SECONDS + 1.0);
    let ticket = TicketId::new("FIX").unwrap();
    let regression = ledger.enqueue(
        GrantRequest {
            priority_ticket: Some(ticket.clone()),
            ..ask(Class::Agent, 8)
        },
        now,
    );
    let waiting = ledger.step(now);
    assert!(waiting.granted.is_empty());
    assert!(waiting.stop.is_empty());
    assert!(waiting.resized.is_empty());

    let tip = ledger.enqueue(tip_build(12), now);
    assert!(ledger.release(finishing));
    let step = ledger.step(now);
    assert_eq!(step.granted.len(), 1);
    assert_eq!((step.granted[0].id, step.granted[0].cores), (tip, 12));
    assert_eq!(ledger.status().tip_build_used, 4);
    assert!(ledger.status().priority_grants.is_empty());

    assert!(ledger.release(tip));
    let step = ledger.step(now);
    assert_eq!(step.granted.len(), 1);
    assert_eq!((step.granted[0].id, step.granted[0].cores), (regression, 8));
    assert!(ledger.holds(running));
    assert!(!ledger.holds(feature));
    assert_eq!(
        ledger.status().priority_grants,
        BTreeMap::from([(ticket, 1)])
    );

    assert!(ledger.release(regression));
    assert_eq!(ledger.step(now).granted[0].id, feature);
    assert!(ledger.status().priority_grants.is_empty());
}

#[test]
fn an_agent_borrows_the_idle_tip_reserve_and_a_tip_build_reclaims_it_in_one_step() {
    let mut ledger = Ledger::new(with_reserve());
    for _ in 0..2 {
        ledger.enqueue(ask(Class::Agent, 12), T0);
    }
    ledger.step(T0);
    let borrower = ledger.enqueue(ask(Class::Agent, 4), at(1.0));
    let loan = &ledger.step(at(1.0)).granted[0];
    assert_eq!((loan.id, loan.cores), (borrower, 4));
    assert_eq!(ledger.status().agent_borrowed, 4);

    let build = ledger.enqueue(tip_build(4), at(2.0));
    let agent = ledger.enqueue(ask(Class::Agent, 1), at(2.0));
    let step = ledger.step(at(2.0));
    assert_eq!(step.granted.len(), 1);
    assert_eq!((step.granted[0].id, step.granted[0].cores), (build, 4));
    assert_eq!(ledger.status().agent_borrowed, 0);
    assert_eq!(ledger.status().tip_build_used, 4);
    assert_eq!(ledger.status().granted, 28);
    assert!(ledger.holds(borrower));
    assert!(step.stop.is_empty());

    ledger.release(build);
    assert!(ledger.step(at(3.0)).granted.is_empty());
    ledger.release(borrower);
    assert_eq!(ledger.step(at(4.0)).granted[0].id, agent);
}

#[test]
fn a_waiting_tip_build_keeps_its_reserve_until_it_can_start() {
    let mut ledger = Ledger::new(with_reserve());
    let mut holder = ask(Class::Agent, 12);
    holder.resources.push("oracle".to_owned());
    ledger.enqueue(holder, T0);
    ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.step(T0);

    let mut build = tip_build(4);
    build.resources.push("oracle".to_owned());
    let build = ledger.enqueue(build, at(1.0));
    let agent = ledger.enqueue(ask(Class::Agent, 4), at(1.0));
    assert!(ledger.step(at(1.0)).granted.is_empty());
    assert!(ledger.release(build));
    assert_eq!(ledger.step(at(2.0)).granted[0].id, agent);
}

#[test]
fn an_express_run_claims_its_cores_even_without_extra_cores() {
    let clock = Arc::new(FakeClock::new(T0));
    let host = Arc::new(FakeHost::default());
    let scheduler = Scheduler::new(
        Limits {
            reserved: 3,
            ..limits()
        },
        clock,
        host,
    );
    let first = scheduler.acquire(&ask(Class::Agent, 16));
    let full = scheduler.acquire(&ask(Class::Agent, 11));
    assert_eq!(full.cores, 11);
    assert_eq!(scheduler.status().agent_borrowed, 3);

    let express = scheduler.try_borrow(1).unwrap();
    assert_eq!(express.cores, 0);
    assert_eq!(scheduler.status().agent_borrowed, 0);
    scheduler.release(&full);
    let while_active = scheduler.acquire(&ask(Class::Agent, 11));
    assert_eq!(while_active.cores, 8);

    let other_express = scheduler.try_borrow(0).unwrap();
    scheduler.release(&express);
    assert!(scheduler.try_acquire(&ask(Class::Agent, 1)).is_none());
    scheduler.release(&other_express);
    assert_eq!(scheduler.acquire(&ask(Class::Agent, 3)).cores, 3);
    assert_eq!(scheduler.status().agent_borrowed, 3);
    scheduler.release(&first);
}

#[test]
fn a_tip_build_takes_back_cores_that_an_agent_grew_into() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Land, 16), T0);
    let first_build = ledger.enqueue(tip_build(4), T0);
    ledger.step(T0);
    let agent = ledger.enqueue(
        GrantRequest {
            grows: true,
            cores_file: Some("cores".into()),
            ..ask(Class::Agent, 16)
        },
        T0,
    );
    assert_eq!(ledger.step(T0).granted[0].cores, 8);
    ledger.release(first_build);
    assert_eq!(ledger.step(at(1.0)).resized, [(agent, 12)]);
    assert_eq!(ledger.status().agent_borrowed, 4);

    let build = ledger.enqueue(tip_build(4), at(2.0));
    let step = ledger.step(at(2.0));
    assert_eq!(step.granted[0].id, build);
    assert_eq!(step.resized, [(agent, 8)]);
    assert!(step.stop.is_empty());
    assert_eq!(ledger.status().agent_borrowed, 0);
}

#[test]
fn an_agent_only_borrows_reserve_cores_that_outside_work_leaves_idle() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.step(T0);

    // Two of the four spare cores are busy outside Ignite.
    ledger.observe(Some(26.0 / 28.0), None);
    ledger.enqueue(ask(Class::Agent, 4), at(1.0));
    assert_eq!(ledger.step(at(1.0)).granted[0].cores, 2);
    assert_eq!(ledger.status().agent_borrowed, 2);
    ledger.enqueue(ask(Class::Agent, 1), at(2.0));
    assert!(ledger.step(at(2.0)).granted.is_empty());
}

/// On jarvis on 2026-11-26 a landing held the `bench-vm` resource when a tip round's `counts`
/// check asked for it, and an agent's `counts` check asked a few seconds later. The agent's
/// class is served before `tip`, so it took the resource when the landing released it, and the
/// tip check, which `master` was waiting for, ran six minutes later. A request on the tip
/// reserve now gets the resource first, and the agent takes it after the tip check.
#[test]
fn a_resource_goes_to_a_waiting_tip_round_check_before_a_higher_class() {
    let mut ledger = Ledger::new(Limits {
        resources: BTreeMap::from([("bench-vm".to_owned(), 1)]),
        ..with_reserve()
    });
    let landing = ledger.enqueue(with_resource(Class::Land, 4, "bench-vm"), T0);
    assert_eq!(ledger.step(T0).granted[0].id, landing);

    let mut check = tip_round(4);
    check.resources.push("bench-vm".to_owned());
    let check = ledger.enqueue(check, at(1.0));
    let agent = ledger.enqueue(with_resource(Class::Agent, 4, "bench-vm"), at(2.0));
    let later_landing = ledger.enqueue(with_resource(Class::Land, 4, "bench-vm"), at(3.0));
    assert!(ledger.step(at(3.0)).granted.is_empty());

    ledger.release(landing);
    let ids = |step: crate::sched::Step| step.granted.iter().map(|g| g.id).collect::<Vec<_>>();
    assert_eq!(ids(ledger.step(at(4.0))), [check]);
    ledger.release(check);
    // Without a tip request waiting, the classes take turns in their usual order.
    assert_eq!(ids(ledger.step(at(5.0))), [later_landing]);
    ledger.release(later_landing);
    assert_eq!(ids(ledger.step(at(6.0))), [agent]);
}

#[test]
fn audit_work_gets_one_shared_core_under_load_then_yields_it_to_a_repair() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.enqueue(ask(Class::Agent, 7), T0);
    let occupied: u32 = ledger.step(T0).granted.iter().map(|g| g.cores).sum();
    assert_eq!(occupied, 23);
    let audit = ledger.enqueue(
        GrantRequest {
            reserve: Some(Reserve::Audit),
            ..ask(Class::Idle, 12)
        },
        T0,
    );
    ledger.enqueue(ask(Class::Agent, 8), T0);
    let busy = ledger.step(at(1.0));
    let grant = busy.granted.iter().find(|g| g.id == audit).unwrap();
    assert_eq!(grant.cores, 1);
    assert_eq!(ledger.status().tip_build_used, 0);
    assert!(!busy.stop.contains(&audit));
    ledger.enqueue(
        GrantRequest {
            urgency: Some(crate::sched::Urgency::Emergency),
            ..ask(Class::Land, 1)
        },
        at(2.0),
    );
    assert!(ledger.step(at(2.0)).stop.contains(&audit));
}

#[test]
fn independent_tip_work_uses_idle_tip_reserve_while_another_tip_waits_on_a_resource() {
    let mut ledger = Ledger::new(Limits {
        resources: BTreeMap::from([("bench-vm".to_owned(), 1)]),
        ..with_reserve()
    });
    // Saturate all 24 shared cores and hold the single `bench-vm` resource.
    let holder = ledger.enqueue(with_resource(Class::Land, 12, "bench-vm"), T0);
    let busy = ledger.enqueue(ask(Class::Agent, 12), T0);
    let initial = ledger.step(T0);
    assert_eq!(initial.granted.len(), 2);
    assert!(ledger.holds(holder) && ledger.holds(busy));

    // A train check queues for `bench-vm`, followed by independent train work and competing
    // higher-class requests for `bench-vm`.
    let mut waiting_tip = tip_round(4);
    waiting_tip.resources.push("bench-vm".to_owned());
    let waiting_tip = ledger.enqueue(waiting_tip, at(1.0));
    let independent_tip = ledger.enqueue(tip_round(4), at(2.0));
    let agent = ledger.enqueue(with_resource(Class::Agent, 4, "bench-vm"), at(3.0));
    let later_landing = ledger.enqueue(with_resource(Class::Land, 4, "bench-vm"), at(4.0));

    let ids = |step: crate::sched::Step| step.granted.iter().map(|g| g.id).collect::<Vec<_>>();
    // Before release, independent tip work progresses on the idle tip reserve while the
    // blocked tip check keeps its place in `waiting`.
    assert_eq!(ids(ledger.step(at(4.0))), [independent_tip]);

    // When the holder releases `bench-vm`, the waiting tip check gets the next eligible turn
    // ahead of `later_landing` and `agent` without starvation.
    ledger.release(holder);
    assert_eq!(ids(ledger.step(at(5.0))), [waiting_tip]);

    ledger.release(waiting_tip);
    assert_eq!(ids(ledger.step(at(6.0))), [later_landing]);
    ledger.release(later_landing);
    assert_eq!(ids(ledger.step(at(7.0))), [agent]);
}

/// A listing that asks for four cores while a build holds most of the reserve starts on the one
/// left. When the build ends, a request already waiting on the reserve is served first, and the
/// listing takes the cores after that. The next request on the reserve gets them back at once,
/// and landings and agents, which hold every shared core, get none. Release train 33's listing of
/// its `oracle` checks stayed on one core for 943 seconds beside idle reserve cores.
#[test]
fn a_running_tip_command_grows_into_the_idle_reserve_after_waiting_requests() {
    let mut ledger = Ledger::new(with_reserve());
    ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.enqueue(ask(Class::Agent, 8), T0);
    ledger.step(T0);
    let follows = |cores| GrantRequest {
        cores_file: Some("cores".into()),
        ..tip_round(cores)
    };
    let build = ledger.enqueue(tip_round(3), at(1.0));
    ledger.step(at(1.0));
    let listing = ledger.enqueue(follows(4), at(2.0));
    let step = ledger.step(at(2.0));
    assert_eq!((step.granted[0].id, step.granted[0].cores), (listing, 1));
    assert!(ledger.step(at(3.0)).resized.is_empty(), "nothing is idle");

    // The build ends while another request waits: that one starts first.
    let second = ledger.enqueue(tip_round(2), at(4.0));
    ledger.release(build);
    let agent = ledger.enqueue(ask(Class::Agent, 4), at(4.0));
    let step = ledger.step(at(4.0));
    let granted: Vec<(u64, u32)> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(granted, [(second, 2)]);
    assert_eq!(step.resized, [(listing, 2)]);
    ledger.release(second);
    assert_eq!(ledger.step(at(5.0)).resized, [(listing, 4)]);
    let status = ledger.status();
    assert_eq!((status.granted, status.tip_build_used), (24, 4));

    // A waiting landing wants shared cores, which the listing holds none of.
    let landing = ledger.enqueue(ask(Class::Land, 4), at(6.0));
    assert!(ledger.step(at(6.0)).resized.is_empty());
    ledger.release(landing);

    let next = ledger.enqueue(tip_build(3), at(7.0));
    let step = ledger.step(at(7.0));
    assert_eq!(step.resized, [(listing, 1)]);
    assert_eq!((step.granted[0].id, step.granted[0].cores), (next, 3));
    assert_eq!(ledger.status().tip_build_used, 4);
    assert!(!ledger.holds(agent));
}

#[test]
fn cancelling_a_resource_blocked_tip_waiter_and_all_blocked_queue_normally() {
    let mut ledger = Ledger::new(Limits {
        resources: BTreeMap::from([("bench-vm".to_owned(), 1)]),
        ..with_reserve()
    });
    let holder = ledger.enqueue(with_resource(Class::Land, 12, "bench-vm"), T0);
    ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.step(T0);

    // All-blocked case: two tip checks both need `bench-vm`, with no independent tip work.
    let mut tip_a = tip_round(4);
    tip_a.resources.push("bench-vm".to_owned());
    let tip_a = ledger.enqueue(tip_a, at(1.0));
    let mut tip_b = tip_round(4);
    tip_b.resources.push("bench-vm".to_owned());
    let tip_b = ledger.enqueue(tip_b, at(2.0));
    let later_landing = ledger.enqueue(with_resource(Class::Land, 4, "bench-vm"), at(3.0));
    assert!(ledger.step(at(3.0)).granted.is_empty());

    // Cancelling `tip_a` drops its wait without disturbing `tip_b`'s tip precedence.
    assert!(ledger.release(tip_a));
    assert!(ledger.step(at(4.0)).granted.is_empty());

    let ids = |step: crate::sched::Step| step.granted.iter().map(|g| g.id).collect::<Vec<_>>();
    ledger.release(holder);
    assert_eq!(ids(ledger.step(at(5.0))), [tip_b]);

    // A cancelled waiting tip check no longer holds `bench-vm` back from `later_landing`.
    let mut tip_c = tip_round(4);
    tip_c.resources.push("bench-vm".to_owned());
    let tip_c = ledger.enqueue(tip_c, at(6.0));
    assert!(ledger.release(tip_c));
    ledger.release(tip_b);
    assert_eq!(ids(ledger.step(at(7.0))), [later_landing]);
}
