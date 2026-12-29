//! Grants that lend the cores their commands leave idle, the outside load measured against
//! what Ignite's commands use, and memory pressure.

use ignite_core::capacity::Floor;
use ignite_core::ids::TreeId;
use ignite_core::protocol::Class;
use ignite_core::traits::Reserve;

use super::{T0, ask, at, limits};
use crate::sched::{Beside, GrantRequest, LEND_WINDOW_SECONDS, Ledger, Limits, Step};

/// A landing's build, whose grant grows to the `cores` it asked for.
fn growing(cores: u32) -> GrantRequest {
    GrantRequest {
        cores_file: Some("cores".into()),
        shrinks: true,
        ..ask(Class::Land, cores)
    }
}

/// Records that grant `id`'s command has used `cores` cores on average from `from` to `to`
/// seconds after `T0`, one reading a second, starting from `cpu_s` CPU seconds. Returns the
/// CPU seconds at `to`.
fn run_at(ledger: &mut Ledger, id: u64, cores: f64, from: f64, to: f64, mut cpu_s: f64) -> f64 {
    let mut now = from;
    while now <= to {
        ledger.observe_use(id, at(now), cpu_s);
        now += 1.0;
        cpu_s += cores;
    }
    cpu_s - cores
}

/// Over an hour every core was granted while the machine stayed half idle and requests
/// waited: a `uv run` wrapper held almost five cores and used 0.14. A grant whose command uses
/// little lends the rest once it has been measured for the whole window.
#[test]
fn a_grant_that_leaves_its_cores_idle_lends_them_to_a_waiting_request() {
    let mut ledger = Ledger::new(limits());
    let wrapper = ledger.enqueue(ask(Class::Agent, 12), T0);
    let other = ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.step(T0);
    assert_eq!(ledger.status().granted, 24);

    let waiting = ledger.enqueue(ask(Class::Agent, 8), T0);
    // Measured for less than the window: nothing is lent yet.
    let window = LEND_WINDOW_SECONDS;
    let cpu = run_at(&mut ledger, wrapper, 0.1, 0.0, window - 1.0, 0.0);
    run_at(&mut ledger, other, 12.0, 0.0, window - 1.0, 0.0);
    assert!(ledger.step(at(window - 1.0)).granted.is_empty());

    // A whole window at 0.1 cores: the wrapper counts as 2 of its 12, and lends 10.
    run_at(&mut ledger, wrapper, 0.1, window, window, cpu);
    run_at(
        &mut ledger,
        other,
        12.0,
        window,
        window,
        12.0 * (window - 1.0),
    );
    let step = ledger.step(at(window));
    assert_eq!(step.granted.len(), 1);
    assert_eq!(step.granted[0].id, waiting);
    assert_eq!(step.granted[0].cores, 8);
    let status = ledger.status();
    assert_eq!((status.granted, status.committed), (32, 22));
}

/// When a grant that lent its cores uses them again, the cores count as its own within a few
/// seconds: nothing more is lent, and `idle` work is stopped to make room.
#[test]
fn a_lender_whose_use_rises_takes_its_cores_back_from_idle_work() {
    let mut ledger = Ledger::new(limits());
    let lender = ledger.enqueue(ask(Class::Agent, 16), T0);
    ledger.step(T0);
    let window = LEND_WINDOW_SECONDS;
    let cpu = run_at(&mut ledger, lender, 0.0, 0.0, window, 0.0);
    // The machine is idle beside the lender, so idle work may take up to 70% of it.
    ledger.observe(Some(0.0), None);
    let idle = ledger.enqueue(ask(Class::Idle, 16), at(window));
    let step = ledger.step(at(window));
    assert_eq!(step.granted[0].id, idle);
    // 70% of 24 is 16; the lender counts as one core, so idle work gets 15.
    assert_eq!(step.granted[0].cores, 15);

    // The lender starts using all 16 cores: within a few readings it counts all of them, the
    // machine is over, and the idle work is stopped.
    let mut now = window + 1.0;
    let mut cpu = cpu;
    let stopped = loop {
        cpu += 16.0;
        ledger.observe_use(lender, at(now), cpu);
        let step = ledger.step(at(now));
        if !step.stop.is_empty() {
            break step.stop;
        }
        now += 1.0;
        assert!(now < window + 10.0, "the idle work was never stopped");
    };
    assert_eq!(stopped, [idle]);
}

/// `ignite status` showed no load outside Ignite whenever every core was granted, though about
/// seven cores were busy outside it: every granted core was counted as Ignite's.
#[test]
fn outside_load_is_what_is_busy_beyond_what_ignites_commands_use() {
    let mut ledger = Ledger::new(limits());
    let id = ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.enqueue(ask(Class::Agent, 12), T0);
    ledger.step(T0);
    // Before any use is read, a grant counts all its cores: 18 busy is all Ignite's.
    ledger.observe(Some(0.75), None);
    assert_eq!(ledger.status().outside, 0);
    // One grant's command used 2 cores over the last second; the other is not measured and
    // counts its 12. Of 18 busy cores, 4 are outside.
    ledger.observe_use(id, at(1.0), 0.0);
    ledger.observe_use(id, at(2.0), 2.0);
    ledger.observe(Some(0.75), None);
    assert_eq!(ledger.status().outside, 4);
    assert_eq!(ledger.status().used, 2);
}

#[test]
fn nothing_new_starts_while_swap_grows() {
    let mut ledger = Ledger::new(limits());
    ledger.enqueue(ask(Class::Agent, 4), T0);
    ledger.step(T0);
    ledger.observe_swap(T0, 1_600);
    ledger.observe_swap(at(30.0), 1_900);
    assert!(ledger.status().memory_pressed);
    let waiting = ledger.enqueue(ask(Class::Land, 4), at(30.0));
    assert!(ledger.step(at(30.0)).granted.is_empty());

    // Swap stops growing; once the growth leaves the window, work starts again.
    ledger.observe_swap(at(95.0), 1_900);
    assert!(!ledger.status().memory_pressed);
    assert_eq!(ledger.step(at(95.0)).granted[0].id, waiting);
}

/// Swap-history growth does not freeze admission while ample free memory remains
/// (e.g. >8 GB free on a fleet host), but still freezes admission when free memory is tight.
#[test]
fn swap_growth_does_not_freeze_admission_when_free_memory_is_ample() {
    let mut ledger = Ledger::new(limits());
    ledger.enqueue(ask(Class::Agent, 4), T0);
    ledger.step(T0);

    ledger.observe(Some(0.2), Some(8_697));
    ledger.observe_swap(T0, 6_000);
    ledger.observe_swap(at(30.0), 6_434);
    assert!(!ledger.status().memory_pressed);
    let landing = ledger.enqueue(ask(Class::Land, 4), at(30.0));
    assert_eq!(ledger.step(at(30.0)).granted[0].id, landing);

    // When free memory tightens below the ample threshold while swap growth is still in the
    // window, admission pauses until the growth expires or free memory recovers.
    ledger.observe(Some(0.2), Some(2_048));
    assert!(ledger.status().memory_pressed);
    let waiting = ledger.enqueue(ask(Class::Land, 4), at(31.0));
    assert!(ledger.step(at(31.0)).granted.is_empty());

    ledger.observe(Some(0.2), Some(8_697));
    assert!(!ledger.status().memory_pressed);
    assert_eq!(ledger.step(at(32.0)).granted[0].id, waiting);
}

#[test]
fn nothing_new_starts_while_free_memory_runs_out_unless_nothing_runs() {
    let mut ledger = Ledger::new(limits());
    ledger.observe(Some(0.0), Some(500));
    let first = ledger.enqueue(ask(Class::Agent, 4), T0);
    // Nothing runs, so waiting would not free memory: it starts.
    assert_eq!(ledger.step(T0).granted[0].id, first);
    ledger.enqueue(ask(Class::Land, 4), T0);
    assert!(ledger.step(at(1.0)).granted.is_empty());
}

/// A landing's build that waits for a lock another build holds uses no CPU. It lent its cores
/// but still counted as short of the ones it had asked for, so the scheduler grew it into the
/// cores it had just lent, and no agent command could start behind it. It now asks for nothing
/// while it is idle, and grows as before once it compiles.
#[test]
fn a_blocked_build_wants_no_more_cores_until_it_runs_again() {
    let mut ledger = Ledger::new(limits());
    let running = ledger.enqueue(ask(Class::Land, 16), T0);
    let blocked = ledger.enqueue(growing(16), T0);
    let step = ledger.step(T0);
    let sizes: Vec<_> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(sizes, [(running, 16), (blocked, 8)]);

    let window = LEND_WINDOW_SECONDS;
    run_at(&mut ledger, running, 16.0, 0.0, window, 0.0);
    let cpu = run_at(&mut ledger, blocked, 0.01, 0.0, window, 0.0);
    let agent = ledger.enqueue(ask(Class::Agent, 4), at(window));
    let step = ledger.step(at(window));
    assert_eq!(step.resized, []);
    let sizes: Vec<_> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(sizes, [(agent, 4)]);
    let status = ledger.status();
    assert!(status.committed <= status.cores, "{status:?}");

    // The lock is free: the build compiles on its 8 cores, and with the other landing gone it
    // grows to the 16 it asked for.
    ledger.release(running);
    let resumed = window + 1.0;
    run_at(&mut ledger, blocked, 8.0, resumed, resumed + 6.0, cpu + 8.0);
    let step = ledger.step(at(resumed + 6.0));
    assert_eq!(step.resized, [(blocked, 16)]);
}

/// The same landing's listing gives cores to a lint check that is short of them. A lint check
/// that is blocked uses none, so the listing keeps its cores and grows.
#[test]
fn a_blocked_lint_check_leaves_the_listing_its_cores() {
    let part = |lint, cores| GrantRequest {
        beside: Some(Beside {
            tree: TreeId::new("tree-01").unwrap(),
            lint,
        }),
        ..growing(cores)
    };
    let mut ledger = Ledger::new(limits());
    let other = ledger.enqueue(ask(Class::Land, 16), T0);
    let lint = ledger.enqueue(part(true, 16), T0);
    let step = ledger.step(T0);
    let sizes: Vec<_> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
    assert_eq!(sizes, [(other, 16), (lint, 8)]);

    let window = LEND_WINDOW_SECONDS;
    run_at(&mut ledger, lint, 0.01, 0.0, window, 0.0);
    let listing = ledger.enqueue(part(false, 4), at(window));
    let step = ledger.step(at(window));
    assert_eq!((step.granted[0].id, step.granted[0].cores), (listing, 4));
    assert_eq!(ledger.step(at(window + 1.0)).resized, []);
}

/// A container runs one session, so its listing build takes every core that nothing else wants.
/// When a lint check of the same landing waited, each step took a core from the build and gave it
/// back at once, because the check waited for its own landing and not for the machine's cores. A
/// Clippy run of under a second waited up to 678 seconds, until the build ended.
#[test]
fn a_listing_build_alone_in_a_container_gives_a_core_to_a_waiting_lint_check() {
    let part = |lint, request| GrantRequest {
        beside: Some(Beside {
            tree: TreeId::new("tree-01").unwrap(),
            lint,
        }),
        ..request
    };
    // A Cargo build shrinks to one core, and a script that rereads its cores file only to the
    // size it started with.
    for build in [growing(4), reader(4)] {
        let mut limits = limits().for_one_session();
        limits.cores = 4;
        let mut ledger = Ledger::new(limits);
        let listing = ledger.enqueue(part(false, build), T0);
        ledger.step(T0);
        assert_eq!(ledger.status().committed, 4);

        let lint = ledger.enqueue(part(true, ask(Class::Land, 1)), at(1.0));
        assert_eq!(ledger.step(at(1.0)).resized, [(listing, 3)]);
        let step = ledger.step(at(2.0));
        let granted: Vec<_> = step.granted.iter().map(|g| (g.id, g.cores)).collect();
        assert_eq!(granted, [(lint, 1)]);
        assert_eq!(ledger.status().committed, 4);

        // The build takes the core again once the check has ended.
        ledger.release(lint);
        assert_eq!(ledger.step(at(3.0)).resized, [(listing, 4)]);
    }
}

fn reader(cores: u32) -> GrantRequest {
    GrantRequest {
        grows: true,
        shrinks: false,
        ..growing(cores)
    }
}

/// A six-second check waited 1,006 seconds while two checks that reread their core files
/// averaged 1.0 and 0.11 cores. Each held two cores in this four-core reproduction.
#[test]
fn a_quiet_reader_lends_its_second_core_to_a_waiting_check() {
    let mut limits = limits().for_one_session();
    limits.cores = 4;
    let mut ledger = Ledger::new(limits);
    let busy = ledger.enqueue(reader(4), T0);
    let quiet = ledger.enqueue(reader(4), T0);
    let step = ledger.step(T0);
    assert_eq!(
        step.granted.iter().map(|g| g.cores).collect::<Vec<_>>(),
        [2, 2]
    );
    // An agent's: a landing's one-core step would start past the shared cores instead.
    let check = ledger.enqueue(ask(Class::Agent, 1), at(1.0));
    let window = LEND_WINDOW_SECONDS;
    let cpu = run_at(&mut ledger, quiet, 0.11, 0.0, window - 1.0, 0.0);
    run_at(&mut ledger, busy, 1.0, 0.0, window - 1.0, 0.0);
    assert!(ledger.step(at(window - 1.0)).granted.is_empty());

    let cpu = run_at(&mut ledger, quiet, 0.11, window, window, cpu + 0.11);
    ledger.observe_use(busy, at(window), window);
    assert_eq!(ledger.status().committed, 3);
    let step = ledger.step(at(window));
    assert_eq!(
        step.granted
            .iter()
            .map(|g| (g.id, g.cores))
            .collect::<Vec<_>>(),
        [(check, 1)]
    );
    assert!(step.resized.is_empty());
    assert_eq!(ledger.status().committed, 4);

    ledger.release(check);
    ledger.release(busy);
    // With no other demand the cloud scheduler must not grow the quiet reader into
    // the cores it lent and discard the readings that let the next check start.
    assert!(ledger.step(at(window + 1.0)).resized.is_empty());
    run_at(
        &mut ledger,
        quiet,
        2.0,
        window + 1.0,
        window + 5.0,
        cpu + 2.0,
    );
    assert_eq!(ledger.status().committed, 2);
    assert_eq!(ledger.step(at(window + 5.0)).resized, [(quiet, 4)]);
}

/// The two class floors and a reader using half its grant still count in full.
#[test]
fn only_the_quiet_grant_lends_beside_tip_batch_and_a_busy_reader() {
    let mut limits = limits();
    limits.cores = 10;
    limits.floor.batch = 4;
    let mut ledger = Ledger::new(limits);
    let tip = ledger.enqueue(ask(Class::Tip, 2), T0);
    let batch = ledger.enqueue(ask(Class::Batch, 4), T0);
    let busy = ledger.enqueue(reader(2), T0);
    let quiet = ledger.enqueue(reader(2), T0);
    assert_eq!(ledger.step(T0).granted.len(), 4);
    let window = LEND_WINDOW_SECONDS;
    run_at(&mut ledger, busy, 1.0, 0.0, window, 0.0);
    run_at(&mut ledger, quiet, 0.11, 0.0, window, 0.0);
    let first = ledger.enqueue(ask(Class::Land, 1), at(window));
    let second = ledger.enqueue(ask(Class::Land, 1), at(window));
    let step = ledger.step(at(window));
    assert_eq!(
        step.granted.iter().map(|g| g.id).collect::<Vec<_>>(),
        [first]
    );
    assert!(step.resized.is_empty());
    assert!(ledger.holds(tip) && ledger.holds(batch) && ledger.holds(busy));
    assert!(!ledger.holds(second));
    assert_eq!(ledger.status().committed, 10);
}

#[test]
fn a_memory_blocked_batch_does_not_keep_lent_cores_from_a_build() {
    use crate::sched::ledger::Blocker;
    use ignite_core::fakes::FakeClock;
    use ignite_core::traits::Clock;

    let clock = FakeClock::new(T0);
    let mut ledger = Ledger::new(limits());
    ledger.enqueue(ask(Class::Land, 16), clock.now());
    let quiet = ledger.enqueue(ask(Class::Land, 8), clock.now());
    ledger.step(clock.now());
    ledger.observe(None, Some(4096));
    let batch = ledger.enqueue(
        GrantRequest {
            memory_mb: Some(8192),
            ..ask(Class::Batch, 8)
        },
        clock.now(),
    );
    let build = ledger.enqueue(growing(6), clock.now());
    ledger.observe_use(quiet, clock.now(), 0.0);
    assert!(ledger.step(clock.now()).granted.is_empty());

    // The quiet command counts as two cores once the sampling window is full.
    clock.advance(LEND_WINDOW_SECONDS);
    ledger.observe_use(quiet, clock.now(), 0.1 * LEND_WINDOW_SECONDS);
    assert_eq!(ledger.status().committed, 18);
    let lent = ledger.step(clock.now());
    assert_eq!(
        lent.granted
            .iter()
            .map(|g| (g.id, g.cores))
            .collect::<Vec<_>>(),
        [(build, 6)],
        "{:?}",
        lent.blocked
    );
    assert!(matches!(lent.blocked.as_slice(), [(id, Blocker::Memory { .. })] if *id == batch));
    assert_eq!(ledger.status().committed, 24);
}

/// Multivac's shared pool is five cores, so one command holds at most three, with three more kept
/// for tip builds. A landing's Clippy held those three shared cores and its listing waited for it
/// to end beside the three idle reserve cores, for up to 14 minutes. Now the listing starts on
/// them, takes none of the two free shared cores, and gives them back when a tip build asks.
#[test]
fn a_landings_listing_borrows_the_idle_reserve_beside_its_lint_check() {
    let part = |lint, request| GrantRequest {
        beside: Some(Beside {
            tree: TreeId::new("tree-01").unwrap(),
            lint,
        }),
        ..request
    };
    let tip_build = GrantRequest {
        reserve: Some(Reserve::TipBuild),
        ..ask(Class::Tip, 3)
    };
    let mut ledger = Ledger::new(Limits {
        cores: 5,
        reserved: 5,
        tip_build: 3,
        floor: Floor::default(),
        ..limits()
    });
    ledger.begin_express(None, T0);
    let lint = ledger.enqueue(part(true, ask(Class::Land, 3)), T0);
    assert_eq!(ledger.step(T0).granted[0].id, lint);

    // While a tip build is active the landing keeps to what one command may hold.
    let first = ledger.enqueue(tip_build.clone(), at(1.0));
    let listing = ledger.enqueue(part(false, growing(3)), at(1.0));
    let sizes = |step: &Step| -> Vec<(u64, u32)> {
        step.granted.iter().map(|g| (g.id, g.cores)).collect()
    };
    assert_eq!(sizes(&ledger.step(at(1.0))), [(first, 3)]);

    ledger.release(first);
    assert_eq!(sizes(&ledger.step(at(2.0))), [(listing, 3)]);
    let status = ledger.status();
    assert_eq!((status.granted, status.agent_borrowed), (3, 3));
    let other = ledger.enqueue(ask(Class::Land, 2), at(3.0));
    assert_eq!(sizes(&ledger.step(at(3.0))), [(other, 2)]);

    let second = ledger.enqueue(tip_build, at(4.0));
    let step = ledger.step(at(4.0));
    assert_eq!(sizes(&step), [(second, 3)]);
    assert_eq!(step.resized, [(listing, 1)]);
    assert_eq!(ledger.status().agent_borrowed, 0);
    assert!(step.stop.is_empty());
}
