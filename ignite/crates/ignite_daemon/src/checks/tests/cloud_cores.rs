//! A cloud landing's builds get the container's cores.
//!
//! On 2026-12-10 a cloud landing was stopped at the 2-hour background limit. The container's 4
//! cores were split as they are on a fleet machine: 2 for the express lane and 2 for tip builds,
//! neither of which a container ever runs, so land work got 1 core. Its `client-tests`,
//! `rust-tests` and `client` builds then ran one after another on that core.

use std::collections::BTreeMap;

use ignite_core::capacity::{MachineFacts, derive_for, derive_for_cloud};
use ignite_core::config::{Config, Machine, Os};
use ignite_core::manifest::Manifest;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::Reserve;

use crate::sched::{GrantRequest, Ledger, Limits};

const T0: Timestamp = Timestamp::from_millis(1_800_000_000_000);

/// A container as Claude Code cloud gives one: 4 cores, no extra hardware threads.
const CONTAINER: MachineFacts = MachineFacts {
    os: Os::Linux,
    logical_cores: 4,
    physical_cores: 4,
    memory_mb: 16_000,
    disk_total_gb: 70,
};

fn config() -> Config {
    Config::parse(
        "ignite.toml",
        r#"
        [repository]
        remote = "origin"
        staging = "s"
        master = "m"
        trees = "t"
        checks = "c"
        [hub]
        url = "http://h"
        project = "p"
        [gate]
        threshold = 1.0
        [pool.cloud]
        launcher = "jarvis"
        environment = "env_1"
        repository = "https://example.com/repo"
        launch_tier = "haiku"
        cores = 4
        "#,
    )
    .unwrap()
}

/// The limits the cloud session's daemon schedules by, as `Daemon::start_cloud` derives them.
fn cloud_limits() -> Limits {
    let config = config();
    let manifest = Manifest::default();
    let machine = config.cloud_machine("cloud-session", &manifest).unwrap();
    let derived = derive_for_cloud(&CONTAINER, &machine);
    Limits::for_machine(&config, &machine, &manifest, &CONTAINER, &derived).for_one_session()
}

fn build(cores: u32) -> GrantRequest {
    GrantRequest {
        class: Class::Land,
        cores,
        resources: Vec::new(),
        memory_mb: None,
        shrinks: false,
        grows: false,
        cores_file: None,
        reserve: None,
        priority_ticket: None,
        urgency: None,
        run: false,
        beside: None,
    }
}

#[test]
fn a_cloud_session_keeps_no_cores_back_for_tip_or_express_work() {
    let limits = cloud_limits();
    assert_eq!((limits.cores, limits.reserved), (4, 0));
    assert_eq!(limits.max_per_command(), 2);
}

/// A Cargo build that only compiles, asking for the cores `BuildSettings::cores` gives it.
fn compile(class: Class, limits: &Limits) -> GrantRequest {
    GrantRequest {
        class,
        shrinks: true,
        cores_file: Some("/runs/build/cores".into()),
        ..build(limits.max_alone())
    }
}

/// Steps the ledger once a second from `from` for ten seconds, and returns the size each grant
/// ended with, in the order they were made.
fn settle(ledger: &mut Ledger, from: i64, sizes: &mut BTreeMap<u64, u32>) -> Vec<u32> {
    for second in from..from + 10 {
        let step = ledger.step(at(second));
        sizes.extend(step.granted.iter().map(|g| (g.id, g.cores)));
        sizes.extend(step.resized);
        assert!(sizes.values().sum::<u32>() <= 4, "at {second} s: {sizes:?}");
    }
    sizes.values().copied().collect()
}

fn at(second: i64) -> Timestamp {
    Timestamp::from_millis(T0.millis() + second * 1000)
}

#[test]
fn a_lone_build_in_a_container_gets_every_core_at_once() {
    let limits = cloud_limits();
    let mut ledger = Ledger::new(limits.clone());
    let id = ledger.enqueue(compile(Class::Land, &limits), T0);
    let step = ledger.step(T0);
    assert_eq!(step.granted.len(), 1);
    assert_eq!(step.resized, [(id, 4)]);
}

#[test]
fn two_land_builds_in_a_container_run_at_once_on_two_cores_each() {
    let limits = cloud_limits();
    let mut ledger = Ledger::new(limits.clone());
    ledger.enqueue(compile(Class::Land, &limits), T0);
    ledger.enqueue(compile(Class::Land, &limits), T0);
    let step = ledger.step(T0);
    let granted: Vec<u32> = step.granted.iter().map(|g| g.cores).collect();
    assert_eq!(granted, [2, 2]);
    assert!(step.resized.is_empty());
}

/// Whatever the classes of the two, the build that had the container to itself gives back two
/// cores, and takes them again when the other ends.
#[test]
fn a_second_build_in_a_container_leaves_both_with_two_cores() {
    for (first, second) in [
        (Class::Land, Class::Land),
        (Class::Land, Class::Agent),
        (Class::Agent, Class::Agent),
    ] {
        let limits = cloud_limits();
        let mut ledger = Ledger::new(limits.clone());
        let mut sizes = BTreeMap::new();
        ledger.enqueue(compile(first, &limits), T0);
        assert_eq!(settle(&mut ledger, 0, &mut sizes), [4]);
        let late = ledger.enqueue(compile(second, &limits), at(10));
        assert_eq!(
            settle(&mut ledger, 10, &mut sizes),
            [2, 2],
            "{first:?}, {second:?}"
        );
        ledger.release(late);
        sizes.remove(&late);
        assert_eq!(settle(&mut ledger, 20, &mut sizes), [4]);
    }
}

/// A test run keeps the thread count it starts with, so it waits the two seconds a lone build
/// takes to give back both cores instead of starting on the first.
#[test]
fn tests_that_start_beside_a_lone_build_get_two_cores() {
    let limits = cloud_limits();
    let mut ledger = Ledger::new(limits.clone());
    ledger.enqueue(compile(Class::Land, &limits), T0);
    ledger.step(T0);
    ledger.enqueue(build(4), at(1));
    let granted: Vec<u32> = (1..5)
        .flat_map(|second| ledger.step(at(second)).granted)
        .map(|g| g.cores)
        .collect();
    assert_eq!(granted, [2]);
}

#[test]
fn a_command_that_cannot_give_cores_back_keeps_to_two_in_a_container() {
    let mut ledger = Ledger::new(cloud_limits());
    ledger.enqueue(build(4), T0);
    let step = ledger.step(T0);
    assert_eq!(step.granted[0].cores, 2);
    assert!(step.resized.is_empty());
}

/// On 2026-12-23 cloud landings ran tests for 502 minutes on 1.5 of 4 cores: a run kept the one or
/// two threads of the grant it started with, whatever ended meanwhile.
#[test]
fn a_test_runner_in_a_container_has_threads_for_every_core() {
    let limits = cloud_limits();
    for class in [Class::Land, Class::Agent] {
        assert_eq!(
            limits.test_threads(class, None, Some(3)),
            Some(5),
            "{class:?}"
        );
    }
    // An audit is held to its cores: four of them run side by side.
    assert_eq!(limits.test_threads(Class::Batch, None, Some(3)), None);
    assert_eq!(
        limits.test_threads(Class::Agent, Some(Reserve::Audit), Some(3)),
        None
    );
}

/// On 2026-12-29 a landing's run of 16 tests started on 1 of the 3 cores it asked for and ran them
/// one after another for 199 seconds, although its grant grew to 3.
#[test]
fn a_fleet_test_runner_has_threads_for_what_its_grant_may_grow_to() {
    let limits = Limits {
        one_session: false,
        ..cloud_limits()
    };
    for class in [Class::Land, Class::Agent] {
        assert_eq!(
            limits.test_threads(class, None, Some(1)),
            Some(1),
            "{class:?}"
        );
        assert_eq!(
            limits.test_threads(class, None, Some(2)),
            Some(2),
            "{class:?}"
        );
        // No more than one command may hold beside others.
        assert_eq!(
            limits.test_threads(class, None, Some(64)),
            Some(2),
            "{class:?}"
        );
        // A grant that cannot grow keeps its size.
        assert_eq!(limits.test_threads(class, None, None), None, "{class:?}");
    }
    assert_eq!(limits.test_threads(Class::Batch, None, Some(2)), None);
}

/// On 2026-12-29 a tip round's run of the tests started on the one core of cygnus's reserve that
/// was free and ran for 511 seconds on one thread.
#[test]
fn a_rounds_test_runner_has_threads_for_the_reserve_it_grows_into() {
    // The largest command here may hold ten cores, and the reserve has six.
    let limits = Limits {
        cores: 15,
        reserved: 8,
        tip_build: 6,
        one_session: false,
        ..cloud_limits()
    };
    let threads = |reserve, asked| limits.test_threads(Class::Tip, reserve, asked);
    for reserve in [Reserve::TipRound, Reserve::TipBuild] {
        assert_eq!(threads(Some(reserve), Some(10)), Some(6), "{reserve:?}");
        assert_eq!(threads(Some(reserve), Some(2)), Some(2), "{reserve:?}");
        assert_eq!(threads(Some(reserve), None), None, "{reserve:?}");
    }
    // The round takes back what a sweep grew into, and other tip work has no reserve.
    assert_eq!(threads(Some(Reserve::Sweep), Some(10)), None);
    assert_eq!(threads(None, Some(10)), None);
}

/// A run on every core still counts as its share, so a build that starts beside it does not wait.
#[test]
fn a_build_beside_a_test_run_in_a_container_starts_at_once() {
    let limits = cloud_limits();
    let mut ledger = Ledger::new(limits.clone());
    ledger.enqueue(build(limits.max_per_command()), T0);
    assert_eq!(ledger.step(T0).granted.len(), 1);
    ledger.enqueue(compile(Class::Land, &limits), at(1));
    let step = ledger.step(at(1));
    assert_eq!(step.granted[0].cores, 2);
}

/// Listing a changed crate's tests compiles them. On one core that took 697 to 972 seconds.
#[test]
fn a_listing_in_a_container_asks_for_every_core() {
    let limits = cloud_limits();
    assert_eq!(limits.listing_cores(), 4);
    let fleet = Limits {
        one_session: false,
        ..limits
    };
    assert_eq!(fleet.listing_cores(), 1);
}

#[test]
fn a_lone_build_on_a_fleet_machine_keeps_to_two_thirds() {
    let config = config();
    let manifest = Manifest::default();
    let machine = Machine::default();
    let facts = MachineFacts {
        logical_cores: 18,
        physical_cores: 18,
        ..CONTAINER
    };
    let derived = derive_for(&facts, &machine);
    let limits = Limits::for_machine(&config, &machine, &manifest, &facts, &derived);
    assert_eq!(limits.max_alone(), limits.max_per_command());
    let mut ledger = Ledger::new(limits.clone());
    ledger.enqueue(
        GrantRequest {
            cores: 18,
            ..compile(Class::Land, &limits)
        },
        T0,
    );
    let step = ledger.step(T0);
    assert_eq!(step.granted[0].cores, limits.cores * 2 / 3);
    assert!(step.resized.is_empty());
}

#[test]
fn four_nightly_audit_workers_in_a_container_run_at_once_on_one_core_each() {
    let limits = cloud_limits();
    let mut ledger = Ledger::new(limits);
    for _ in 0..4 {
        ledger.enqueue(
            GrantRequest {
                class: Class::Batch,
                cores: 1,
                resources: Vec::new(),
                memory_mb: None,
                shrinks: false,
                grows: false,
                cores_file: None,
                reserve: None,
                priority_ticket: None,
                urgency: None,
                run: false,
                beside: None,
            },
            T0,
        );
    }
    let granted: Vec<u32> = ledger.step(T0).granted.iter().map(|g| g.cores).collect();
    assert_eq!(granted, [1, 1, 1, 1]);
}

#[test]
fn a_nightly_exploration_in_a_container_may_hold_every_core() {
    let mut ledger = Ledger::new(cloud_limits());
    let whole = GrantRequest {
        class: Class::Batch,
        reserve: Some(Reserve::Container),
        ..build(Reserve::EVERY_CORE)
    };
    ledger.enqueue(whole, T0);
    let granted: Vec<u32> = ledger.step(T0).granted.iter().map(|g| g.cores).collect();
    assert_eq!(granted, [4]);
}
