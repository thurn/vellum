//! One-core landing steps that start while builds hold every shared core.

use ignite_core::protocol::Class;

use super::{T0, ask, at, limits};
use crate::sched::{Ledger, PAST_POOL_SECONDS};

/// A landing's one-core lint check waited for another landing's build to end, because a landing
/// is guaranteed a core only while no landing holds one.
#[test]
fn a_one_core_landing_step_does_not_wait_for_builds_to_free_a_core() {
    let mut ledger = Ledger::new(limits());
    ledger.enqueue(ask(Class::Land, 16), T0);
    ledger.enqueue(ask(Class::Land, 8), T0);
    assert_eq!(ledger.step(T0).granted.len(), 2);
    let build = ledger.enqueue(ask(Class::Land, 2), at(1.0));
    let steps: Vec<u64> = (0..7)
        .map(|_| ledger.enqueue(ask(Class::Land, 1), at(1.0)))
        .collect();
    let agent = ledger.enqueue(ask(Class::Agent, 1), at(1.0));
    // A running build may give a core back first.
    assert_eq!(ledger.step(at(1.0)).granted, []);
    let later = at(1.0 + PAST_POOL_SECONDS);
    let granted: Vec<u64> = ledger.step(later).granted.iter().map(|g| g.id).collect();
    // 24 shared cores, so six steps start past them. The seventh, a larger build and an
    // agent's command wait.
    assert_eq!(granted, steps[..6]);
    ledger.release(steps[0]);
    let granted: Vec<u64> = ledger.step(later).granted.iter().map(|g| g.id).collect();
    assert_eq!(granted, [steps[6]]);
    assert!(!ledger.holds(build) && !ledger.holds(agent));
}
