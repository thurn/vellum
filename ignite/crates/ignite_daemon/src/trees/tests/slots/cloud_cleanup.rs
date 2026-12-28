//! Single-tree cloud checkout build preparation: headroom vs disk pressure.

use std::collections::BTreeSet;

use super::*;
use crate::build::{DiskRoom, Refusal};
use crate::trees::RoomReclaim;
use crate::trees::slots::CLOUD_HEADROOM_BYTES;

struct TestRoom {
    free: Option<u64>,
    pauses: AtomicU64,
}

impl TestRoom {
    fn new(free: Option<u64>) -> Self {
        Self {
            free,
            pauses: AtomicU64::new(0),
        }
    }
}

impl DiskRoom for TestRoom {
    fn available(&self, _: &Path) -> Option<u64> {
        self.free
    }

    fn pause(&self, _: std::time::Duration) {
        assert_eq!(self.pauses.fetch_add(1, Ordering::Relaxed), 0);
    }
}

fn populate_checkout(f: &Fixture) -> (TreeLease, PathBuf) {
    let lease = f.lease("T.1", false);
    let profile = lease.path.join("out/debug");
    write(&profile, ".fingerprint/pkg-aaaa/lib-pkg", "1234567890");
    write(&profile, "deps/libpkg-aaaa.rlib", &"x".repeat(100));
    for cache in ["first-aaaa", "second-bbbb"] {
        write(
            &profile,
            &format!("incremental/{cache}/s-session/query-cache.bin"),
            &"x".repeat(50),
        );
    }
    store::release(
        &f.trees.lock().db,
        lease.tree.as_str(),
        Some(f.tip().as_str()),
        &f.trees.now(),
    )
    .unwrap();
    (lease, profile)
}

#[test]
fn cloud_headroom_is_the_room_an_unmeasured_warm_build_reserves() {
    assert_eq!(CLOUD_HEADROOM_BYTES, 10 * BYTES_PER_GB);
}

#[test]
fn cloud_checkout_with_headroom_keeps_incremental_caches_above_nominal_ceiling() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);

    // 210 bytes of outputs exceeds the nominal 150-byte ceiling, but the volume has at least
    // the 100-byte headroom threshold free, so active incremental caches must stay intact.
    for available in [100, 120] {
        f.trees
            .prepare_checkout_build(
                &lease.tree,
                150,
                Some(available),
                (100, 0),
                &TestRoom::new(Some(available)),
                &|| false,
            )
            .unwrap();
        assert_eq!(
            disk::Size::Logical
                .measure(&[lease.path.join("out")])
                .unwrap(),
            210
        );
        assert!(profile.join("incremental/first-aaaa").is_dir());
        assert!(profile.join("incremental/second-bbbb").is_dir());
        assert!(f.trees.last_disk_cleanup_at().is_none());
        assert_eq!(
            f.trees.row(&lease.tree).unwrap().built_commit.as_deref(),
            Some(f.tip().as_str())
        );
    }
}

#[test]
fn a_checkout_skips_cleanup_if_space_returns_before_the_cleanup_lock() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);

    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(75),
            (100, 0),
            &TestRoom::new(Some(100)),
            &must_not_wait,
        )
        .unwrap();
    assert_eq!(
        fs::read_dir(profile.join("incremental")).unwrap().count(),
        2
    );
    assert_eq!(f.builds.releases(), 0);
}

#[test]
fn admission_does_not_retry_a_trim_that_ran_out_of_caches_during_preparation() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);

    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(75),
            (200, 0),
            &TestRoom::new(Some(75)),
            &must_not_wait,
        )
        .unwrap();
    assert_eq!(f.builds.releases(), 1);
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());

    let _reader = running_check(&lease);
    let result = f
        .trees
        .reclaim_for_room(&lease.tree, (75, 165), &BTreeSet::new(), || false)
        .unwrap();
    assert!(matches!(result, RoomReclaim::Cleaned(0)));
    assert_eq!(f.builds.releases(), 1);
}

#[test]
fn cloud_checkout_under_disk_pressure_reclaims_deficit_and_preserves_built_commit() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);

    // Headroom is 100 bytes (target free with 20% buffer is 120). With 75 bytes free, the
    // deficit is 45 bytes: even though 210 bytes is under the nominal 400-byte ceiling, disk
    // pressure trims one 50-byte incremental cache and keeps the rest and `built_commit`.
    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(75),
            (100, 0),
            &TestRoom::new(Some(75)),
            &|| false,
        )
        .unwrap();
    assert_eq!(
        disk::Size::Logical
            .measure(&[lease.path.join("out")])
            .unwrap(),
        160
    );
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());
    assert_eq!(
        f.trees.row(&lease.tree).unwrap().built_commit.as_deref(),
        Some(f.tip().as_str())
    );
    assert!(
        f.trees
            .last_build_cleanup()
            .as_deref()
            .is_some_and(|line| line.contains("to restore disk headroom"))
    );
}

#[test]
fn cloud_checkout_under_severe_disk_pressure_escalates_and_invalidates_built_commit() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);

    // With 0 bytes free, trimming both 50-byte incremental caches leaves less than half of the
    // 220-byte headroom free, so cleanup escalates to the profile and invalidates the cached
    // `built_commit`.
    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(0),
            (220, 0),
            &TestRoom::new(Some(0)),
            &|| false,
        )
        .unwrap();
    assert!(!profile.exists());
    assert_eq!(f.trees.row(&lease.tree).unwrap().built_commit, None);
    assert_eq!(f.builds.releases(), 1);
}

/// The shared `debug` profile of a container is most of what its disk holds. Deleting it for the
/// last of the headroom made the next build compile everything and fill the disk again.
#[test]
fn a_checkout_with_room_for_a_build_keeps_its_compiled_profile() {
    for (free, growth, kept) in [
        // Both 50-byte caches go, and 145 bytes free is under the 240 that was wanted.
        (45, 0, true),
        (0, 0, true),
        // The build is refused with less free than its measured growth, so the profile goes.
        (0, 101, false),
    ] {
        let f = Fixture::checkout_only(1);
        let (lease, profile) = populate_checkout(&f);
        f.trees
            .prepare_checkout_build(
                &lease.tree,
                400,
                Some(free),
                (200, growth),
                &TestRoom::new(Some(free)),
                &|| false,
            )
            .unwrap();
        let library = profile.join("deps/libpkg-aaaa.rlib");
        assert_eq!(library.is_file(), kept, "{free} free, {growth} growth");
        let built = f.trees.row(&lease.tree).unwrap().built_commit;
        assert_eq!(built.is_some(), kept, "{free} free, {growth} growth");
        assert!(!profile.join("incremental/first-aaaa").exists());
        assert!(!profile.join("incremental/second-bbbb").exists());
    }
}

#[test]
fn cloud_checkout_falls_back_to_nominal_ceiling_when_free_space_is_unknown() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);
    let outputs = [lease.path.join("out")];
    // The nominal ceiling counts private bytes, which can include a whole disk block for
    // each fixture file. Set the ceiling just below the measured size so one cache can make
    // enough room while the compiled library stays intact.
    let ceiling = disk::Size::Private.measure(&outputs).unwrap() - 1;

    f.trees
        .prepare_checkout_build(
            &lease.tree,
            ceiling,
            None,
            (100, 0),
            &TestRoom::new(None),
            &|| false,
        )
        .unwrap();
    assert!(disk::Size::Private.measure(&outputs).unwrap() < ceiling);
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());
    assert_eq!(
        f.trees.row(&lease.tree).unwrap().built_commit.as_deref(),
        Some(f.tip().as_str())
    );
}

/// A command that uses the checkout, as the interface checks of a cloud gate do for minutes.
fn running_check(lease: &TreeLease) -> fs::File {
    let lock = command_lock(&lease.path).unwrap();
    lock.lock_shared().unwrap();
    lock
}

/// For a preparation that must not wait: only a wait asks whether its work was stopped.
fn must_not_wait() -> bool {
    panic!("the build waited for the running check");
}

#[test]
fn a_build_beside_a_running_check_trims_unused_caches_without_waiting() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);
    let _check = running_check(&lease);

    // 75 bytes free is under the 100-byte headroom. The 45-byte deficit takes one cache.
    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(75),
            (100, 0),
            &TestRoom::new(Some(75)),
            &must_not_wait,
        )
        .unwrap();
    let caches = fs::read_dir(profile.join("incremental")).unwrap().count();
    assert_eq!(caches, 1);
    // Running builds' disk reservations hear of the deletion.
    assert_eq!(f.builds.releases(), 1);
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());
    assert_eq!(
        f.trees.row(&lease.tree).unwrap().built_commit.as_deref(),
        Some(f.tip().as_str())
    );
}

#[test]
fn a_build_beside_a_running_check_keeps_the_caches_that_a_running_cargo_uses() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);
    let _check = running_check(&lease);
    write(&profile, ".cargo-build-lock", "");
    let cargo = fs::File::open(profile.join(".cargo-build-lock")).unwrap();
    cargo.lock().unwrap();

    f.trees
        .prepare_checkout_build(
            &lease.tree,
            400,
            Some(75),
            (100, 0),
            &TestRoom::new(Some(75)),
            &must_not_wait,
        )
        .unwrap();
    let caches = fs::read_dir(profile.join("incremental")).unwrap().count();
    assert_eq!(caches, 2);
}

/// Starting anyway would fill the disk, which ended whole landings.
#[test]
fn a_build_beside_a_running_check_waits_when_trimming_leaves_too_little_room() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);
    let _check = running_check(&lease);
    write(&profile, ".cargo-build-lock", "");
    let cargo = fs::File::open(profile.join(".cargo-build-lock")).unwrap();
    cargo.lock().unwrap();

    let room = TestRoom::new(Some(40));
    let stopped = || room.pauses.load(Ordering::Relaxed) == 1;
    let error = f
        .trees
        .prepare_checkout_build(&lease.tree, 400, Some(40), (100, 0), &room, &stopped)
        .unwrap_err();
    assert!(error.to_string().contains("stopped waiting to clean"));
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());
}

/// A room whose waits take the time they ask for, beside a check that ends after `reads_for`.
struct WaitingRoom {
    clock: Arc<FakeClock>,
    reads_for: f64,
    waited: Mutex<f64>,
    check: Mutex<Option<fs::File>>,
}

impl DiskRoom for WaitingRoom {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(40)
    }

    fn pause(&self, how_long: std::time::Duration) {
        self.clock.advance(how_long.as_secs_f64());
        let mut waited = self.waited.lock().unwrap();
        *waited += how_long.as_secs_f64();
        if *waited >= self.reads_for {
            self.check.lock().unwrap().take();
        }
    }
}

/// The build manager defers a build that a reader kept from its room, and refuses any other.
#[test]
fn a_busy_checkout_is_told_from_a_failed_cleanup_and_can_be_waited_for() {
    let f = Fixture::checkout_only(1);
    let (lease, profile) = populate_checkout(&f);
    let room = |reads_for| WaitingRoom {
        clock: f.clock.clone(),
        reads_for,
        waited: Mutex::default(),
        check: Mutex::new(Some(running_check(&lease))),
    };
    let prepare = |room: &WaitingRoom, stopped: bool| {
        f.trees
            .prepare_checkout_build(&lease.tree, 400, Some(40), (400, 0), room, &|| stopped)
    };

    let busy = room(100.0);
    let refused = prepare(&busy, false).unwrap_err();
    assert!(matches!(refused, Refusal::Busy { .. }), "{refused}");
    assert!((*busy.waited.lock().unwrap() - 30.0).abs() < 1.0);
    assert!(profile.join("deps/libpkg-aaaa.rlib").is_file());
    let stopped = prepare(&busy, true).unwrap_err();
    assert!(matches!(stopped, Refusal::Failed(_)), "{stopped}");

    let wait = |room: &WaitingRoom| {
        f.trees
            .wait_for_readers(&lease.tree, 240.0, room, &|| false)
    };
    wait(&busy).unwrap();
    assert!((*busy.waited.lock().unwrap() - 100.0).abs() < 1.0);
    prepare(&busy, false).unwrap();

    let endless = room(f64::INFINITY);
    let outlasted = wait(&endless).unwrap_err();
    assert!(outlasted.to_string().contains("waited 240 seconds for"));
    assert!((*endless.waited.lock().unwrap() - 240.0).abs() < 1.0);
}
