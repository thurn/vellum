//! Idle prebuild and startup recovery of managed checkouts.
use super::*;

#[test]
fn one_free_tree_is_kept_built_at_the_tip() {
    let f = Fixture::new(2, 2);
    let prebuild = f
        .trees
        .start_idle_prebuild(&f.tip(), &["bin".to_owned()])
        .unwrap()
        .unwrap();
    prebuild.join().unwrap().unwrap();
    assert_eq!(f.builds.requests().len(), 1);
    assert_eq!(f.builds.requests()[0].1, "bin");
    assert_eq!(f.state("tree-01"), "free");
    // Already built at the tip: nothing more to do.
    assert!(
        f.trees
            .start_idle_prebuild(&f.tip(), &["bin".to_owned()])
            .unwrap()
            .is_none()
    );
    // And the next compiling ticket gets that tree.
    assert_eq!(f.lease("T.1", true).tree.as_str(), "tree-01");
}

/// A free tree is prebuilt only for the tickets that are ready: when no ready ticket names files
/// or check families that need a product, the idle prebuild neither resets nor builds anything,
/// and a ready ticket that repairs a check gets what that check's family needs.
#[test]
fn a_free_tree_with_no_matching_ready_ticket_prebuilds_nothing() {
    let f = Fixture::new(2, 2);
    f.trees
        .config()
        .family_prebuilds
        .set(std::collections::BTreeMap::from([(
            "unit".to_owned(),
            vec!["bin".to_owned()],
        )]));
    let maintenance = (Vec::new(), Vec::new());
    for ready in [&[][..], std::slice::from_ref(&maintenance)] {
        let products = f.trees.config().idle_prebuild_products(ready);
        assert!(products.is_empty());
        assert!(
            f.trees
                .start_idle_prebuild(&f.tip(), &products)
                .unwrap()
                .is_none()
        );
    }
    assert!(f.builds.requests().is_empty());
    assert_eq!(f.state("tree-01"), "free");

    let repair = (Vec::new(), vec!["unit".to_owned()]);
    let products = f
        .trees
        .config()
        .idle_prebuild_products(&[maintenance, repair]);
    assert_eq!(products, ["bin"]);
    let prebuild = f
        .trees
        .start_idle_prebuild(&f.tip(), &products)
        .unwrap()
        .unwrap();
    prebuild.join().unwrap().unwrap();
    assert_eq!(f.builds.requests().len(), 1);
    assert_eq!(f.builds.requests()[0].1, "bin");
}

#[test]
fn an_idle_prebuild_can_wait_for_disk_space_after_its_caller_returns() {
    use std::sync::mpsc::{Receiver, Sender, channel};

    use ignite_core::protocol::Class;

    struct WaitingBuild {
        waiting: Sender<Class>,
        disk_room: Mutex<Receiver<()>>,
    }

    impl Builds for WaitingBuild {
        fn ensure(&self, _: &TreeId, _: &str, _: &[String]) -> BuildResult {
            let _wait = crate::steps::waiting("disk space");
            self.waiting.send(crate::steps::class().unwrap()).unwrap();
            self.disk_room.lock().unwrap().recv().unwrap();
            BuildResult::Current
        }
    }

    let mut f = Fixture::new(1, 2);
    let (waiting, started) = channel();
    let (give_room, disk_room) = channel();
    Arc::get_mut(&mut f.trees.inner).unwrap().builds = Arc::new(WaitingBuild {
        waiting,
        disk_room: Mutex::new(disk_room),
    });

    let prebuild = f
        .trees
        .start_idle_prebuild(&f.tip(), &["bin".to_owned()])
        .unwrap()
        .unwrap();
    assert_eq!(started.recv().unwrap(), Class::Idle);
    assert_eq!(f.state("tree-01"), "prebuilding");
    assert!(!prebuild.is_finished());

    give_room.send(()).unwrap();
    prebuild.join().unwrap().unwrap();
    assert_eq!(f.state("tree-01"), "free");
    assert!(
        f.trees
            .start_idle_prebuild(&f.tip(), &["bin".to_owned()])
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_main_checkout_is_left_alone_while_it_has_a_local_change() {
    let f = Fixture::new(1, 1);
    write(&f.seed, "a.txt", "newer\n");
    let newer = commit_all(&f.seed, "newer");
    git(&f.seed, &["push", "--quiet", "origin", "main"]);
    write(&f.repo, "a.txt", "a local change\n");

    assert_eq!(f.trees.fast_forward_main().unwrap(), FastForward::Busy);
    assert_eq!(
        git(&f.repo, &["rev-parse", "main"]).trim(),
        f.tip().as_str()
    );

    git(&f.repo, &["checkout", "--quiet", "--", "a.txt"]);
    let FastForward::Branches(moved) = f.trees.fast_forward_main().unwrap() else {
        panic!("the checkout is clean now");
    };
    assert_eq!(
        moved,
        [(
            "main".to_owned(),
            Branch::Moved {
                from: f.tip(),
                to: newer.clone()
            }
        )]
    );
    assert_eq!(fs::read_to_string(f.repo.join("a.txt")).unwrap(), "newer\n");
}

#[test]
fn a_branch_the_remote_lacks_is_skipped_and_the_others_still_move() {
    // A branch the checkout fast-forwards can be missing on the remote, such as a ref Ignite
    // creates by its first push. Its fetch failing with "couldn't find remote ref" once failed
    // every round of the daemon's main loop.
    let f = Fixture::new(1, 1);
    write(&f.seed, "a.txt", "newer\n");
    let newer = commit_all(&f.seed, "newer");
    git(&f.seed, &["push", "--quiet", "origin", "main"]);

    let branches = ["main".to_owned(), "unpushed".to_owned()];
    let FastForward::Branches(moved) =
        ignite_git::fastforward::main_checkout(&f.repo, "origin", &branches).unwrap()
    else {
        panic!("the checkout is clean");
    };
    assert_eq!(
        moved,
        [
            (
                "main".to_owned(),
                Branch::Moved {
                    from: f.tip(),
                    to: newer
                }
            ),
            ("unpushed".to_owned(), Branch::NotOnRemote),
        ]
    );
}

#[test]
fn setup_frees_a_landing_tree_left_landing_by_a_stopped_daemon() {
    let f = Fixture::new(1, 1);
    let leased = f
        .trees
        .lease_landing("machine:T.1", &f.tip())
        .unwrap()
        .unwrap();
    assert_eq!(f.state(leased.tree.as_str()), "landing");
    assert!(
        f.trees
            .lease_landing("machine:T.2", &f.tip())
            .unwrap()
            .is_none()
    );

    // The daemon restarts: the holder is gone, so `setup` must free the tree.
    f.trees.setup(&f.tip()).unwrap();

    assert_eq!(f.state(leased.tree.as_str()), "free");
    assert!(
        f.trees
            .lease_landing("machine:T.2", &f.tip())
            .unwrap()
            .is_some()
    );
}

#[test]
fn idle_work_never_takes_the_last_free_landing_tree() {
    let f = Fixture::with_landing(1, 2, 1);
    let idle = f
        .trees
        .lease_spare_landing("idle work", &f.tip())
        .unwrap()
        .expect("two landing trees are free, so idle work may take one");
    assert!(
        f.trees
            .lease_spare_landing("idle work", &f.tip())
            .unwrap()
            .is_none(),
        "idle work took the last free landing tree"
    );
    // Tip verification still finds the tree idle work left.
    let tip = f
        .trees
        .lease_landing("tip verification", &f.tip())
        .unwrap()
        .expect("the last landing tree is left for tip verification");
    assert_ne!(tip.tree, idle.tree);
}

/// A prebuild's builds are recorded under the ticket and session the tree is leased to, with
/// the build reason `prebuild`, so that their cost and how much of it no check used can be
/// read from the hub's records. A product the prebuild finds current is not recorded.
#[test]
fn a_prebuild_records_each_build_under_the_lease() {
    use ignite_core::protocol::{Class, Usage};

    let mut f = Fixture::new(0, 1);
    let mut config = f.trees.config().clone();
    config.ticket_tree_ceiling = 1;
    f.trees = Trees::new(
        config,
        open_in_memory().unwrap(),
        f.clock.clone(),
        f.builds.clone(),
    )
    .with_tree_records(
        ignite_core::ids::MachineId::new("test-host").unwrap(),
        "test-version".to_owned(),
        None,
    );
    let lease = f.lease("T.1", false);
    let usage = Usage {
        queued_s: 1.0,
        wall_s: 40.0,
        cpu_s: 300.0,
        instructions: None,
        peak_mb: 900,
    };
    f.builds.script_once(
        &lease.tree,
        "bin",
        BuildResult::Built {
            usage,
            units: Vec::new(),
        },
    );
    let products = ["bin".to_owned(), "bin".to_owned()];
    assert!(
        f.trees
            .build(&lease.tree, &f.tip(), &products, Class::Agent)
    );

    let hub = ignite_core::fakes::FakeHub::default();
    crate::outbox::flush(&f.trees.lock().db, &hub).unwrap();
    let builds: Vec<_> = hub
        .stored_records()
        .into_iter()
        .filter(|record| record.verb == "build")
        .collect();
    assert_eq!(builds.len(), 1, "the second ensure found `bin` current");
    let record = &builds[0];
    assert_eq!(record.family.as_deref(), Some("bin"));
    assert_eq!(record.build_reason.as_deref(), Some("prebuild"));
    assert_eq!(record.class, Class::Agent);
    assert_eq!(record.ticket.as_ref().map(TicketId::as_str), Some("T.1"));
    assert_eq!(
        record.session.as_ref().map(SessionId::as_str),
        Some("local_T_1")
    );
    assert_eq!(record.tree.as_ref(), Some(&lease.tree));
    assert!((record.cpu_s - 300.0).abs() < f64::EPSILON);
    assert!((record.wall_s - 40.0).abs() < f64::EPSILON);
}

/// Shared root outputs (such as `target`), `zero_extra_builds_only` gate checks, and
/// `{packages}` whole-workspace test products do not warm unrelated or rarely reused builds on
/// file-based leases or idle prebuilds, while fixed-target products beside edited files and
/// explicit family repairs still prebuild.
#[test]
fn shared_target_idle_and_lease_prebuilds_skip_tools_only_and_keep_protocol_forced_checks() {
    use ignite_core::protocol::Class;

    let manifest = ignite_core::manifest::Manifest::from_files(&[(
        std::path::PathBuf::from("checks.toml"),
        r#"
[product.boundary]
dir = "ui"
build = "cargo check -p ui"
inputs = ["crate-lib:ui"]
outputs = ["target"]

[product.engine-bins]
dir = "engine"
build = "cargo build -p engine-cli"
inputs = ["crate-lib:engine-cli"]
outputs = ["target", "engine/target/debug"]

[product.engine-tests]
dir = "engine"
build = "cargo nextest run --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target", "engine/target/debug"]

[product.headless]
dir = "ui"
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target/debug"]

[product.python-env]
build = "uv sync"
inputs = ["tools/**"]
outputs = ["tools/.venv"]

[family.boundary]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
zero_extra_builds_only = true
zero_extra_builds_always_when = ["engine/crates/protocol/src/*.rs"]
needs = ["python-env", "boundary"]
list = "list"
run = "run {checks}"
inputs = ["tools/src/ui.py", "engine/crates/protocol/**"]

[family.engine]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-tests"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]

[family.scenarios]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-bins"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]

[family.screens]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.pytest]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["python-env"]
list = "list"
run = "run {checks}"
inputs = ["tools/**"]
"#
        .to_owned(),
    )])
    .unwrap();

    let f = Fixture::new(6, 1);
    f.trees.reload_products(&manifest);

    let tools_files = vec![
        "tools/src/ingest.py".to_owned(),
        "data/catalog.json".to_owned(),
    ];
    let protocol_files = vec!["engine/crates/protocol/src/lib.rs".to_owned()];
    let repair_families = vec!["boundary".to_owned()];

    // Idle prebuild with only tools-only ready tickets skips all Cargo products.
    let tools_ready: Vec<_> = (0..4).map(|_| (tools_files.clone(), Vec::new())).collect();
    let idle_tools = f.trees.config().idle_prebuild_products(&tools_ready);
    assert!(idle_tools.is_empty());
    assert!(
        f.trees
            .start_idle_prebuild(&f.tip(), &idle_tools)
            .unwrap()
            .is_none()
    );
    assert!(f.builds.requests().is_empty());

    // Synthetic 6-ticket workload: 4 tools-only leases, 1 protocol edit, 1 explicit repair.
    let workload = [
        ("T.1", tools_files.as_slice(), &[][..]),
        ("T.2", tools_files.as_slice(), &[][..]),
        ("T.3", tools_files.as_slice(), &[][..]),
        ("T.4", tools_files.as_slice(), &[][..]),
        ("T.5", protocol_files.as_slice(), &[][..]),
        ("T.6", tools_files.as_slice(), repair_families.as_slice()),
    ];
    let mut lease_products: Vec<(String, Vec<String>)> = Vec::new();
    for (ticket, files, families) in workload {
        let lease = f.lease(ticket, false);
        let products = f.trees.config().lease_prebuild_products(files, families);
        assert!(
            f.trees
                .build(&lease.tree, &f.tip(), &products, Class::Agent)
        );
        lease_products.push((ticket.to_owned(), products));
    }

    assert_eq!(
        lease_products,
        [
            ("T.1".to_owned(), Vec::<String>::new()),
            ("T.2".to_owned(), Vec::<String>::new()),
            ("T.3".to_owned(), Vec::<String>::new()),
            ("T.4".to_owned(), Vec::<String>::new()),
            ("T.5".to_owned(), vec!["engine-bins".to_owned()]),
            ("T.6".to_owned(), vec!["boundary".to_owned()]),
        ]
    );

    // Every tools-only lease made 0 speculative Cargo calls; the protocol edit warmed only the
    // fixed-target `engine-bins` (skipping `{packages}` `engine-tests` and `zero_extra_builds_only`
    // `boundary`); the explicit repair warmed `boundary`.
    let built: Vec<String> = f
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert_eq!(built, ["engine-bins", "boundary"]);
}

#[test]
fn idle_and_lease_prebuilds_skip_when_build_cores_are_pressured() {
    use std::sync::atomic::{AtomicBool, Ordering};

    use ignite_core::protocol::Class;

    struct FlipPressure {
        pressured: Arc<AtomicBool>,
        seen: Mutex<Vec<String>>,
    }
    impl Builds for FlipPressure {
        fn ensure(&self, _: &TreeId, product: &str, _: &[String]) -> BuildResult {
            self.seen.lock().unwrap().push(product.to_owned());
            self.pressured.store(true, Ordering::SeqCst);
            BuildResult::Current
        }
    }

    let pressured = Arc::new(AtomicBool::new(true));
    let mut f = Fixture::new(0, 1);
    let mut config = f.trees.config().clone();
    config.ticket_tree_ceiling = 2;
    let flag = pressured.clone();
    f.trees = Trees::new(
        config,
        open_in_memory().unwrap(),
        f.clock.clone(),
        f.builds.clone(),
    )
    .with_prebuild_pressure(Arc::new(move |_| flag.load(Ordering::SeqCst)));
    f.trees.setup(&f.tip()).unwrap();

    // Under pressure, lease prebuilds run no speculative builds.
    let lease = f.lease("T.1", true);
    assert!(f.builds.requests().is_empty());
    assert!(
        !f.trees
            .build(&lease.tree, &f.tip(), &["bin".to_owned()], Class::Agent)
    );
    assert!(f.builds.requests().is_empty());

    // Release the tree so it is free; under pressure, idle prebuilds return None without touching it.
    f.trees.release(&lease.tree, &f.tip(), None).unwrap();
    assert_eq!(f.state(lease.tree.as_str()), "free");
    assert!(
        f.trees
            .start_idle_prebuild(&f.tip(), &["bin".to_owned()])
            .unwrap()
            .is_none()
    );
    assert!(f.builds.requests().is_empty());
    assert_eq!(f.state(lease.tree.as_str()), "free");

    // Once pressure clears, prebuilds resume; if pressure returns mid-sequence, later products stop.
    pressured.store(false, Ordering::SeqCst);
    let flip = Arc::new(FlipPressure {
        pressured: pressured.clone(),
        seen: Mutex::new(Vec::new()),
    });
    let flag = pressured.clone();
    let trees = Trees::new(
        f.trees.config().clone(),
        open_in_memory().unwrap(),
        f.clock.clone(),
        flip.clone(),
    )
    .with_prebuild_pressure(Arc::new(move |_| flag.load(Ordering::SeqCst)));
    assert!(!trees.build(
        &lease.tree,
        &f.tip(),
        &["first".to_owned(), "second".to_owned()],
        Class::Agent,
    ));
    assert_eq!(*flip.seen.lock().unwrap(), ["first"]);
}

#[test]
fn scheduler_prebuild_pressure_gates_when_cores_are_queued_or_saturated() {
    use ignite_core::capacity::Floor;
    use ignite_core::protocol::Class;
    use ignite_os::Native;

    use crate::sched::{GrantRequest, Limits, Scheduler};

    let ask = |class: Class, cores: u32| GrantRequest {
        class,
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
    };

    let clock = Arc::new(FakeClock::new(
        Timestamp::parse("2026-12-21T00:00:00.000Z").unwrap(),
    ));
    let limits = Limits {
        cores: 4,
        reserved: 0,
        tip_build: 0,
        floor: Floor { batch: 0, tip: 0 },
        one_session: false,
        resources: BTreeMap::new(),
    };
    let scheduler = Arc::new(Scheduler::new(limits, clock, Arc::new(Native)));
    scheduler.ignore_outside_load();
    let pressured = crate::trees::scheduler_prebuild_pressure(scheduler.clone());

    // Empty machine: neither agent nor idle prebuilds are pressured.
    assert!(!pressured(Class::Agent));
    assert!(!pressured(Class::Idle));

    // One core held (below total): idle prebuilds yield, agent lease prebuilds still allowed.
    let g1 = scheduler.acquire(&ask(Class::Agent, 1));
    assert!(!pressured(Class::Agent));
    assert!(pressured(Class::Idle));

    // All cores committed: both agent and idle prebuilds are gated.
    let g2 = scheduler.acquire(&ask(Class::Agent, 2));
    let g3 = scheduler.acquire(&ask(Class::Agent, 1));
    assert!(pressured(Class::Agent));
    assert!(pressured(Class::Idle));

    scheduler.release(&g3);
    scheduler.release(&g2);
    scheduler.release(&g1);
    assert!(!pressured(Class::Agent));
    assert!(!pressured(Class::Idle));
}
