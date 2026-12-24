//! How a tip round's checks get cores beside agents' commands, landings and platform sweeps.

use ignite_core::protocol::Class;
use ignite_core::traits::Reserve;

use super::{T0, ask, at, limits};
use crate::sched::{GrantRequest, Ledger, Limits};

/// 8 shared cores and 6 kept for tip rounds. No express cores, which agents could borrow.
fn shared_and_reserve() -> Limits {
    Limits {
        cores: 8,
        reserved: 6,
        tip_build: 6,
        ..limits()
    }
}

fn on_reserve(reserve: Reserve, cores: u32) -> GrantRequest {
    GrantRequest {
        reserve: Some(reserve),
        ..ask(Class::Tip, cores)
    }
}

/// A sweep, whose compile jobs follow the grant's size through the cores file.
fn sweep(cores: u32) -> GrantRequest {
    GrantRequest {
        cores_file: Some("cores".into()),
        ..on_reserve(Reserve::Sweep, cores)
    }
}

/// A ledger in which two agent commands that never shrink hold every shared core.
fn busy() -> Ledger {
    let mut ledger = Ledger::new(shared_and_reserve());
    ledger.enqueue(ask(Class::Agent, 5), T0);
    ledger.enqueue(ask(Class::Agent, 3), T0);
    assert_eq!(ledger.step(T0).granted.len(), 2);
    ledger
}

fn granted(ledger: &mut Ledger, seconds: f64) -> Vec<(u64, u32)> {
    let step = ledger.step(at(seconds));
    step.granted.iter().map(|g| (g.id, g.cores)).collect()
}

/// An overdue sweep is running with four cores of the reserve when a verifying train's check
/// that builds nothing asks for five. The check starts at once on all but the sweep's first.
#[test]
fn a_trains_check_starts_on_the_reserve_beside_agents_and_a_sweep() {
    let mut ledger = busy();
    let swept = ledger.enqueue(sweep(4), at(1.0));
    assert_eq!(granted(&mut ledger, 1.0), [(swept, 1)]);
    assert_eq!(ledger.step(at(2.0)).resized, [(swept, 4)]);
    let check = ledger.enqueue(on_reserve(Reserve::TipRound, 5), at(3.0));
    let step = ledger.step(at(3.0));
    assert_eq!(step.resized, [(swept, 1)]);
    assert_eq!(step.granted[0].id, check);
    assert_eq!(step.granted[0].cores, 5);
}

/// The round's request is served before a sweep that asked earlier.
#[test]
fn a_sweep_takes_only_what_the_round_leaves() {
    let mut ledger = busy();
    let swept = ledger.enqueue(sweep(4), at(1.0));
    let first = ledger.enqueue(on_reserve(Reserve::TipRound, 5), at(2.0));
    let second = ledger.enqueue(on_reserve(Reserve::TipRound, 5), at(2.0));
    let mut both = granted(&mut ledger, 2.0);
    both.sort_unstable();
    assert_eq!(both, [(first, 5), (second, 1)]);
    ledger.release(second);
    assert_eq!(granted(&mut ledger, 3.0), [(swept, 1)]);
}

/// With the reserve full, the round's next check takes the first shared core that comes free,
/// before agents and landings that asked earlier. The landing gets the core after it.
#[test]
fn a_check_that_finds_the_reserve_full_takes_the_next_shared_core() {
    let mut ledger = Ledger::new(shared_and_reserve());
    let landing = ledger.enqueue(ask(Class::Land, 2), T0);
    let short = ledger.enqueue(ask(Class::Agent, 1), T0);
    let shorter = ledger.enqueue(ask(Class::Agent, 1), T0);
    ledger.enqueue(ask(Class::Agent, 4), T0);
    assert_eq!(ledger.step(T0).granted.len(), 4);
    ledger.enqueue(on_reserve(Reserve::TipBuild, 5), at(1.0));
    ledger.enqueue(on_reserve(Reserve::TipRound, 1), at(1.0));
    assert_eq!(ledger.step(at(1.0)).granted.len(), 2);

    let agent = ledger.enqueue(ask(Class::Agent, 1), at(2.0));
    let next = ledger.enqueue(ask(Class::Land, 1), at(3.0));
    let check = ledger.enqueue(on_reserve(Reserve::TipRound, 5), at(4.0));
    assert!(ledger.holds(landing));
    ledger.release(short);
    assert_eq!(granted(&mut ledger, 5.0), [(check, 1)]);
    ledger.release(shorter);
    assert_eq!(granted(&mut ledger, 6.0), [(next, 1)]);
    assert!(!ledger.holds(agent));
}

/// While no landing holds a core, the first core that comes free goes to a waiting landing.
#[test]
fn a_waiting_check_leaves_the_first_core_to_a_landing_that_holds_none() {
    let mut ledger = busy();
    let short = ledger.enqueue(on_reserve(Reserve::TipBuild, 5), at(1.0));
    ledger.enqueue(on_reserve(Reserve::TipRound, 1), at(1.0));
    assert_eq!(ledger.step(at(1.0)).granted.len(), 2);
    let check = ledger.enqueue(on_reserve(Reserve::TipRound, 1), at(2.0));
    let landing = ledger.enqueue(ask(Class::Land, 5), at(2.0));
    assert!(granted(&mut ledger, 2.0).is_empty());
    // Agents' three-core command ends.
    ledger.release(2);
    let mut both = granted(&mut ledger, 3.0);
    both.extend(granted(&mut ledger, 15.0));
    assert!(both.contains(&(check, 1)), "{both:?}");
    assert!(both.contains(&(landing, 2)), "{both:?}");
    assert!(ledger.holds(short));
}

/// A request that needs more memory than is free keeps no cores from the round's next one.
#[test]
fn a_check_waiting_for_memory_leaves_the_reserve_to_the_next() {
    let mut ledger = busy();
    ledger.observe(Some(0.5), Some(10_000));
    let large = GrantRequest {
        memory_mb: Some(20_000),
        ..on_reserve(Reserve::TipRound, 5)
    };
    ledger.enqueue(large, at(1.0));
    let small = ledger.enqueue(on_reserve(Reserve::TipRound, 6), at(2.0));
    assert_eq!(granted(&mut ledger, 2.0), [(small, 5)]);
}

fn with_guest(request: GrantRequest) -> GrantRequest {
    GrantRequest {
        resources: vec!["guest".to_owned()],
        ..request
    }
}

/// An agent's check waits for a shared core and for the machine's one benchmark guest. A sweep
/// that asks for the guest later could start at once on the reserve, but the check asked first.
#[test]
fn a_sweep_does_not_take_a_resource_ahead_of_an_earlier_check() {
    let mut ledger = busy();
    let check = ledger.enqueue(with_guest(ask(Class::Agent, 3)), at(1.0));
    let swept = ledger.enqueue(with_guest(sweep(1)), at(5.0));
    assert!(granted(&mut ledger, 5.0).is_empty());
    ledger.release(2);
    // The `tip` floor keeps the other two shared cores for the waiting sweep.
    assert_eq!(granted(&mut ledger, 6.0), [(check, 1)]);
    let later = ledger.enqueue(with_guest(ask(Class::Agent, 3)), at(7.0));
    ledger.release(check);
    assert_eq!(granted(&mut ledger, 8.0), [(swept, 1)]);
    ledger.release(swept);
    assert_eq!(granted(&mut ledger, 9.0), [(later, 3)]);
}

/// A check of the round itself still takes the resource before everything that asked earlier.
#[test]
fn a_rounds_check_takes_a_resource_ahead_of_earlier_requests() {
    let mut ledger = busy();
    let swept = ledger.enqueue(with_guest(sweep(1)), at(1.0));
    let agent = ledger.enqueue(with_guest(ask(Class::Agent, 3)), at(1.0));
    let check = ledger.enqueue(with_guest(on_reserve(Reserve::TipRound, 1)), at(2.0));
    assert_eq!(granted(&mut ledger, 2.0), [(check, 1)]);
    assert!(!ledger.holds(swept) && !ledger.holds(agent));
}
