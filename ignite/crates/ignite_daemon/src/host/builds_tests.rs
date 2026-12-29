//! Ownership of a build the daemon runs for a separate verb process.

use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::build::{DiskRoom, tests::fixture};
use ignite_core::capacity::BYTES_PER_GB as GB;
use ignite_core::protocol::host::LeaveBuild;

/// A disk with too little room to run a build until the test makes space.
#[derive(Default)]
struct Disk(AtomicBool);

impl DiskRoom for Disk {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(if self.0.load(Ordering::Relaxed) {
            u64::MAX
        } else {
            0
        })
    }

    fn pause(&self, _: Duration) {
        std::thread::yield_now();
    }
}

fn build(handle: &Handle, request: u64, product: &str) -> Build {
    Build {
        handle: handle.clone(),
        request_id: RequestId::new(handle.clone(), request),
        first_asked_at: T0,
        tree: TreeId::new("tree-01").unwrap(),
        product: product.to_owned(),
        packages: vec![],
        next_packages: vec![],
        next_program: None,
        test_targets: ignite_core::inputs::TestTargets::new(),
        count_crates: None,
        who: BuildWho {
            class: Class::Land,
            ticket: None,
            session: None,
            retry_failure: false,
            reserve: None,
            sweep_cores: None,
        },
    }
}

#[test]
fn a_finished_verb_releases_its_build_reservation_without_starting_a_command() {
    let db = database();
    let runs = runs_folder("finished-build-owner");
    let owner = running(&db, "L-6");
    let waiter = running(&db, "L-7");
    let disk = Arc::new(Disk::default());
    let manager = Arc::into_inner(fixture("finished-build-owner", false).manager)
        .unwrap()
        .with_room(disk.clone());
    // A build on a short disk waits only while another build could free space.
    manager.hold_other_build();
    let steps = Arc::new(Steps::new(Arc::new(FakeClock::new(T0))));
    let host = Host::with_timing(
        HostParts {
            headless_dispatch: None,
            starter: Starter::new(&runs, None),
            builds: Arc::new(manager),
            landing: Arc::new(Landing::default()),
            db: db.clone(),
            steps: steps.clone(),
            clock: Arc::new(FakeClock::new(T0)),
        },
        timing(),
    );
    let mut registry = Registry::default();
    host.register(&mut registry);

    let build = |handle: &Handle, product: &str| build(handle, 1, product);
    let wait_for = |handle: &Handle, call: &Build, prefix: &str| {
        send(&registry, &hello(handle)).unwrap();
        let activity = steps.by_handle(handle).unwrap();
        let progress = activity.subscribe();
        assert!(matches!(
            send(&registry, call).unwrap(),
            BuildReply::Waiting { .. }
        ));
        loop {
            let line = progress.recv().unwrap();
            if line.starts_with(prefix) {
                break;
            }
        }
        assert!(matches!(
            send(&registry, call).unwrap(),
            BuildReply::Waiting { what } if format!("waiting for {what}").starts_with(prefix)
        ));
        activity
    };
    let first = build(&owner, "tests");
    let second = build(&waiter, "lint");
    wait_for(&owner, &first, "waiting for disk space");
    let waiting = wait_for(
        &waiter,
        &second,
        "waiting for the build of tests in tree-01 (ignite land L-6)",
    );

    // The process writes a terminal result without asking the daemon to stop first.
    // The other build should move on to its own disk wait before any space becomes available.
    let progress = waiting.subscribe();
    finish_row(&db, &owner, "done", &Reply::text(Exit::Success, "done"));
    send(&registry, &Finished { handle: owner }).unwrap();
    loop {
        let line = progress.recv().unwrap();
        if line.starts_with("waiting for disk space") {
            break;
        }
    }
    let result = |call: &Build| loop {
        match send(&registry, call).unwrap() {
            BuildReply::Waiting { .. } => {}
            reply => break reply,
        }
    };
    let BuildReply::Failed { output, .. } = result(&first) else {
        panic!("an abandoned build reported success");
    };
    assert!(
        fs::read_to_string(output)
            .unwrap()
            .contains("stopped waiting for disk space")
    );
    disk.0.store(true, Ordering::Relaxed);
    assert!(matches!(result(&second), BuildReply::Built { .. }));
}

/// 8 GB are free at every reading.
struct EightGigabytes;

impl DiskRoom for EightGigabytes {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(8 * GB)
    }

    fn pause(&self, _: Duration) {
        std::thread::yield_now();
    }
}

/// A cloud landing whose Clippy failed left the build of the scenario runner, which only its
/// listing needed, and built Clippy again at its base. That build waited 254 seconds for disk
/// space, until the daemon had finished the build that the landing had left.
#[test]
fn a_build_the_landing_has_left_holds_no_disk_space_against_its_next_build() {
    let db = database();
    let runs = runs_folder("left-build-room");
    let landing = running(&db, "L-6");
    let builds = fixture("left-build-room", true);
    let started = builds.run_until_unwanted();
    let manager = Arc::into_inner(builds.manager)
        .unwrap()
        .with_room(Arc::new(EightGigabytes));
    // Each build reserves 5 GB, so the disk has room for one of the two.
    for product in ["tests", "lint-apart"] {
        manager.seed_growth(product, &[4 * GB, 4 * GB]);
    }
    let steps = Arc::new(Steps::new(Arc::new(FakeClock::new(T0))));
    let host = Host::with_timing(
        HostParts {
            headless_dispatch: None,
            starter: Starter::new(&runs, None),
            builds: Arc::new(manager),
            landing: Arc::new(Landing::default()),
            db: db.clone(),
            steps: steps.clone(),
            clock: Arc::new(FakeClock::new(T0)),
        },
        timing(),
    );
    let mut registry = Registry::default();
    host.register(&mut registry);
    send(&registry, &hello(&landing)).unwrap();
    let result = |call: &Build| loop {
        match send(&registry, call).unwrap() {
            BuildReply::Waiting { .. } => {}
            reply => break reply,
        }
    };

    let listing = build(&landing, 1, "tests");
    send(&registry, &listing).unwrap();
    started(1);
    let progress = steps.by_handle(&landing).unwrap().subscribe();
    let at_base = build(&landing, 2, "lint-apart");
    send(&registry, &at_base).unwrap();
    while !progress
        .recv()
        .unwrap()
        .starts_with("waiting for disk space")
    {}

    let leave = LeaveBuild {
        handle: landing.clone(),
        request_id: listing.request_id.clone(),
    };
    send(&registry, &leave).unwrap();
    // The listing's build never succeeds, so only its end can let this one start.
    started(2);
    assert!(matches!(result(&listing), BuildReply::Failed { .. }));

    // A build that the daemon does not know is no error, and the other build goes on.
    let unknown = LeaveBuild {
        request_id: RequestId::new(landing.clone(), 9),
        ..leave
    };
    send(&registry, &unknown).unwrap();
    assert!(matches!(
        send(&registry, &at_base).unwrap(),
        BuildReply::Waiting { .. }
    ));
    finish_row(&db, &landing, "done", &Reply::text(Exit::Success, "done"));
    send(&registry, &Finished { handle: landing }).unwrap();
    assert!(matches!(result(&at_base), BuildReply::Failed { .. }));
}

#[test]
fn selected_asks_the_build_manager() {
    let db = database();
    let runs = runs_folder("selected");
    let handle = running(&db, "L-6");
    let daemon = daemon(&db, &runs, None);
    let tree = TreeId::new("landing-1").unwrap();
    let ask = |product: &str| Selected {
        verify_inputs: true,
        handle: handle.clone(),
        tree: tree.clone(),
        product: product.to_owned(),
        packages: vec!["engine".to_owned()],
    };
    let initial = send(&daemon.registry, &ask("rust-tests")).unwrap();
    assert!(!initial.current);
    daemon
        .builds
        .script(&tree, "rust-tests", BuildResult::Current);
    assert!(send(&daemon.registry, &ask("rust-tests")).unwrap().current);
    let old: ignite_core::protocol::host::SelectedReply =
        serde_json::from_str(r#"{"packages":[]}"#).unwrap();
    assert!(!old.current);
    daemon.builds.script_selected(&tree, "rust-tests", &[]);
    assert!(
        send(&daemon.registry, &ask("rust-tests"))
            .unwrap()
            .packages
            .is_empty()
    );
    assert_eq!(
        send(&daemon.registry, &ask("other")).unwrap().packages,
        ["engine"]
    );
    let _ = fs::remove_dir_all(&runs);
}
