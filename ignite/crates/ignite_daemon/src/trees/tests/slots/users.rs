//! What a cleanup says it waits for.

use ignite_core::ids::{Handle, SessionId};

use super::*;
use crate::steps::{Activity, Kind, Steps, Work};

/// The record of a cleanup's wait named only the lock, or a process such as `cargo`. It names
/// the check that keeps the tree in use, and says for how long.
#[test]
fn a_cleanup_names_the_check_it_waits_for_and_the_time() {
    let f = Fixture::new(1, 1);
    let lease = f.lease("T.1", false);
    // Over the 15-byte hard ceiling, so the build cannot start before the cleanup.
    write(&lease.path, "out/compiled", "nineteen bytes here");
    let steps = Steps::new(f.clock.clone());
    let begin = |verb: &str, handle: &str| -> Arc<Activity> {
        let work = Work {
            session: Some(SessionId::new("s-1").unwrap()),
            ..Work::default()
        };
        let activity = steps.begin(Kind::Verb(verb.to_owned()), work);
        activity.attach_handle(&Handle::new(handle).unwrap());
        activity
    };
    let (land, test) = (begin("land", "L-1"), begin("test", "T-2"));
    let rust = {
        let _entered = land.enter();
        crate::checks::cargo_runner(&lease.path, "rust", "out", true)
    };
    std::thread::scope(|scope| {
        let build = scope.spawn(|| {
            let _entered = test.enter();
            let size = disk::Size::Logical;
            f.trees
                .prepare_build_with_headroom(&lease.tree, 10, true, size, &|| false)
        });
        while test.waits().is_empty() {
            assert!(!build.is_finished());
            std::thread::yield_now();
        }
        f.clock.advance(30.0);
        drop(rust);
        build.join().unwrap().unwrap();
    });
    assert!(!lease.path.join("out/compiled").exists());
    let waits = test.wait_intervals();
    let [wait] = waits["tree-cleanup"].as_slice() else {
        panic!("one wait: {waits:?}");
    };
    assert!((wait.at.seconds_since(wait.started) - 30.0).abs() < 1e-9);
    let what = &wait.what;
    assert!(
        what.starts_with("land L-1 (rust) before cleaning build outputs in tree-01"),
        "{what}"
    );
}

struct FakeRoom {
    free: Box<dyn Fn() -> Option<u64> + Send + Sync>,
}

impl crate::build::DiskRoom for FakeRoom {
    fn available(&self, _: &std::path::Path) -> Option<u64> {
        (self.free)()
    }

    fn pause(&self, how_long: std::time::Duration) {
        std::thread::sleep(how_long.min(std::time::Duration::from_millis(5)));
    }
}

/// Larger than a filesystem block (4–16 KiB) so [`disk::Size::Private`] block accounting stays
/// between `CEILING` and `hard_ceiling(CEILING)` in the busy-landing tests below.
const LANDING_CEILING: u64 = 64 * 1024;

#[test]
fn tip_round_in_busy_landing_tree_clears_idle_ticket_tree_instead_of_waiting() {
    let f = Fixture::with_landing(1, 2, 1);
    let idle = f.lease("T.1", false);
    write(&idle.path, "out/compiled", &"x".repeat(64 * 1024));
    store::release(
        &f.trees.lock().db,
        idle.tree.as_str(),
        Some(f.tip().as_str()),
        &f.trees.now(),
    )
    .unwrap();

    let landing = f
        .trees
        .lease_landing("tip-round", &f.tip())
        .unwrap()
        .unwrap();
    let active_output = landing.path.join("out/compiled");
    write(&landing.path, "out/compiled", &"x".repeat(80 * 1024));

    let steps = Steps::new(f.clock.clone());
    let tip = steps.begin(Kind::Verb("tip-round".to_owned()), Work::default());
    let _entered = tip.enter();
    let reader = crate::checks::cargo_runner(&landing.path, "rust", "out", true);

    let idle_out = idle.path.join("out");
    let room = FakeRoom {
        free: Box::new(move || {
            Some(if idle_out.exists() {
                40 * 1024
            } else {
                80 * 1024
            })
        }),
    };

    f.trees
        .prepare_build(&landing.tree, LANDING_CEILING, 0, &room, &|| false)
        .unwrap();

    drop(reader);
    assert!(
        !idle.path.join("out").exists(),
        "idle ticket tree should be cleared"
    );
    assert!(
        active_output.is_file(),
        "active landing outputs must stay intact while a reader holds the tree"
    );
    assert!(!tip.wait_intervals().contains_key("tree-cleanup"));
}

/// Two leased trees that no command used once held most of the volume in blocks they shared,
/// and stayed whole while other trees' builds ran out of space.
#[test]
fn a_build_on_a_short_disk_trims_only_an_idle_leased_tree_over_the_ceiling() {
    let f = Fixture::with_landing(3, 1, 1);
    let [idle, busy, small] = ["T.1", "T.2", "T.3"].map(|ticket| f.lease(ticket, false));
    let large = "x".repeat(100 * 1024);
    write(&idle.path, "out/compiled", &large);
    write(&busy.path, "out/compiled", &large);
    write(&small.path, "out/compiled", "small");
    let reader = crate::checks::cargo_runner(&busy.path, "rust", "out", true);
    let landing = f
        .trees
        .lease_landing("tip-round", &f.tip())
        .unwrap()
        .unwrap();
    write(&landing.path, "out/compiled", &"x".repeat(80 * 1024));

    let trimmed = idle.path.join("out/compiled");
    let room = FakeRoom {
        free: Box::new(move || Some(if trimmed.exists() { 40 } else { 80 } * 1024)),
    };
    let landing_reader = crate::checks::cargo_runner(&landing.path, "rust", "out", true);
    f.trees
        .prepare_build(&landing.tree, LANDING_CEILING, 0, &room, &|| false)
        .unwrap();
    drop((reader, landing_reader));

    assert!(!idle.path.join("out/compiled").exists());
    assert!(busy.path.join("out/compiled").is_file(), "a check uses it");
    assert!(
        small.path.join("out/compiled").is_file(),
        "under the ceiling"
    );
    let status = f.trees.status().unwrap();
    let row = status.trees.iter().find(|row| row.tree == idle.tree);
    assert_eq!(row.unwrap().state, "leased");
}

#[test]
fn tip_round_in_busy_landing_tree_defers_under_moderate_pressure_and_trims_unused_caches() {
    let f = Fixture::with_landing(0, 2, 1);
    let landing = f
        .trees
        .lease_landing("tip-round", &f.tip())
        .unwrap()
        .unwrap();
    let profile = landing.path.join("out/debug");
    write(&profile, ".fingerprint/pkg-aaaa/lib-pkg", "1234567890");
    write(&profile, "deps/libpkg-aaaa.rlib", &"x".repeat(64 * 1024));
    let cache = "incremental/pkg-aaaa/s-session/query-cache.bin";
    write(&profile, cache, &"x".repeat(20 * 1024));

    let steps = Steps::new(f.clock.clone());
    let tip = steps.begin(Kind::Verb("tip-round".to_owned()), Work::default());
    let _entered = tip.enter();
    let reader = crate::checks::cargo_runner(&landing.path, "rust", "out", true);

    // Below the 64 KiB ceiling, but at least half of it (32 KiB) and above the build's growth (16 KiB).
    let room = FakeRoom {
        free: Box::new(|| Some(40 * 1024)),
    };
    f.clock.advance(20.0 * 60.0);
    f.trees
        .prepare_build(&landing.tree, LANDING_CEILING, 16 * 1024, &room, &|| false)
        .unwrap();

    drop(reader);
    assert!(
        !profile.join(cache).exists(),
        "unused incremental caches should be trimmed without blocking"
    );
    assert!(
        profile.join("deps/libpkg-aaaa.rlib").is_file(),
        "active compiled outputs must stay intact while a reader holds the tree"
    );
    assert!(!tip.wait_intervals().contains_key("tree-cleanup"));
}

#[test]
fn tip_round_in_busy_landing_tree_still_waits_when_disk_is_below_half_ceiling() {
    let f = Fixture::with_landing(0, 2, 1);
    let landing = f
        .trees
        .lease_landing("tip-round", &f.tip())
        .unwrap()
        .unwrap();
    let active_output = landing.path.join("out/compiled");
    write(&landing.path, "out/compiled", &"x".repeat(80 * 1024));

    let steps = Steps::new(f.clock.clone());
    let tip = steps.begin(Kind::Verb("tip-round".to_owned()), Work::default());
    let reader = {
        let _entered = tip.enter();
        crate::checks::cargo_runner(&landing.path, "rust", "out", true)
    };
    let room = FakeRoom {
        free: Box::new(|| Some(16 * 1024)),
    };
    std::thread::scope(|scope| {
        let build = scope.spawn(|| {
            let _entered = tip.enter();
            f.trees
                .prepare_build(&landing.tree, LANDING_CEILING, 0, &room, &|| false)
        });
        while tip.waits().is_empty() {
            assert!(!build.is_finished());
            std::thread::yield_now();
        }
        assert!(
            active_output.is_file(),
            "outputs must not be deleted while the reader holds the lock"
        );
        f.clock.advance(30.0);
        drop(reader);
        build.join().unwrap().unwrap();
    });
    assert!(!active_output.exists());
    assert!(tip.wait_intervals().contains_key("tree-cleanup"));
}
