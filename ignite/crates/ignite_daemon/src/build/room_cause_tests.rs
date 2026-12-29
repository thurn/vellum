//! Limiting-cause recording and early wakeup tests for disk-space waits.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::steps::{Kind, Steps, Work};
use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::MachineId;
use ignite_core::time::Timestamp;

struct TickingRoom {
    inner: Arc<FakeRoom>,
    clock: Arc<FakeClock>,
}

impl DiskRoom for TickingRoom {
    fn available(&self, root: &Path) -> Option<u64> {
        self.inner.available(root)
    }

    fn pause(&self, how_long: std::time::Duration) {
        self.clock.advance(1.0);
        self.inner.pause(how_long);
    }
}

#[test]
fn a_waiting_build_records_its_limiting_cause_and_rechecks_when_room_returns() {
    let lc = crate::build::room::limiting_cause;
    assert_eq!(lc(3 * GB, 5 * GB, 4 * GB), "free-space-and-reservation");
    assert_eq!(lc(3 * GB, 5 * GB, 0), "free-space-shortage");
    assert_eq!(lc(7 * GB, 5 * GB, 4 * GB), "reserved-by-running-builds");

    // Releasing a reservation wakes pause_for_room after one check instead of a full RECHECK.
    let early = FakeRoom::new(&[Some(7 * GB)]);
    let pauses = AtomicUsize::new(0);
    crate::build::room::pause_for_room(early.as_ref(), &|| false, &|| {
        pauses.fetch_add(1, Ordering::SeqCst) >= 1
    });
    assert_eq!(early.pauses(), 1);

    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let progress = FakeRoom::new(&[Some(3 * GB), Some(7 * GB), Some(9 * GB)]);
    steps.measure_disk(move || progress.available(Path::new(".")));
    let check = steps.begin(Kind::Verb("check".to_owned()), Work::default());
    let entered = check.enter();

    let inner = FakeRoom::new(&[Some(3 * GB), Some(7 * GB), Some(9 * GB)]);
    let mut f = fixture("room-limiting-cause", false);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    f.manager = Arc::new(manager.with_room(Arc::new(TickingRoom {
        inner,
        clock: clock.clone(),
    })));
    f.manager.hold_other_build();
    f.manager.seed_growth("tests", &[4 * GB, 4 * GB]);
    reserve_held(&f, 4 * GB, 7 * GB);
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
    drop(entered);

    let hub = Arc::new(FakeHub::default());
    let db = ignite_store::local::open_in_memory().unwrap();
    let machine = MachineId::new("cloud-machine").unwrap();
    let cache = crate::cache::ResultCache::new(db, hub.clone(), machine, clock);
    cache.record_waits_and_disk(&check.test_snapshot(), "version");
    let wait = hub
        .stored_records()
        .into_iter()
        .find(|record| record.family.as_deref() == Some("check:disk-space"))
        .and_then(|record| record.waiting_for)
        .unwrap_or_default();
    assert!(
        wait.contains("free-space-shortage") && wait.contains("reserved-by-running-builds"),
        "{wait}"
    );

    // A genuinely full disk (alone, below measured growth) still blocks.
    let full = with_room("room-still-full", false, &FakeRoom::new(&[Some(3 * GB)]));
    full.manager.seed_growth("tests", &[4 * GB, 4 * GB]);
    let BuildResult::Failed { output, .. } = full.manager.ensure(&tree(), "tests", &[]) else {
        panic!("expected refusal");
    };
    assert!(fs::read_to_string(output).unwrap().starts_with(NOT_STARTED));
}

#[test]
fn reclaim_scan_during_build_admission_reuses_the_locked_size() {
    use crate::trees::tests::{Fixture as TreeFixture, count_size_scans};

    let trees = TreeFixture::checkout_only_with_headroom(1, 1_000);
    let lease = trees.lease("T.1", false);
    let output = lease.path.join("target");
    let profile = output.join("debug");
    for name in ["app-aaaa", "app-bbbb"] {
        let fingerprint = profile.join(".fingerprint").join(name);
        fs::create_dir_all(&fingerprint).unwrap();
        fs::write(fingerprint.join("bin-app"), "0000000000000001").unwrap();
    }
    let deps = profile.join("deps");
    fs::create_dir_all(&deps).unwrap();
    let replaced = deps.join("app-aaaa");
    let retained = deps.join("app-bbbb");
    fs::write(&replaced, "replaced binary").unwrap();
    fs::write(&retained, "live binary").unwrap();
    // Equal fingerprint mtimes make the later unit name the tie-breaker.
    for name in ["app-aaaa", "app-bbbb"] {
        fs::File::options()
            .write(true)
            .open(profile.join(".fingerprint").join(name).join("bin-app"))
            .unwrap()
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
    }
    trees
        .trees
        .config()
        .compiled_outputs
        .set(names(&["target"]).into_iter().collect());
    let room = FakeRoom::new(&[Some(800)]);
    let git = fixture("room-reclaim-scan-inputs", false).git;
    let f = manager_in_tree(lease.tree.clone(), lease.path.clone(), git, false);
    let manager = Arc::into_inner(f.manager).unwrap().with_room(room.clone());
    manager.attach_trees(&trees.trees);

    let (result, scans) = count_size_scans(|| manager.ensure(&lease.tree, "tests", &[]));
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert!(!replaced.exists());
    assert!(retained.is_file());
    // One size under the cleanup lock, one after deleting the replaced build and one for
    // the warm build estimate. Admission finds the safe passes exhausted.
    assert_eq!(scans.iter().filter(|path| **path == output).count(), 3);

    room.set(&[Some(3 * GB)]);
    manager.seed_growth("lint", &[4 * GB, 4 * GB]);
    let (result, scans) = count_size_scans(|| manager.ensure(&lease.tree, "lint", &[]));
    let BuildResult::Failed { output, .. } = result else {
        panic!("{result:?}");
    };
    let refusal = fs::read_to_string(output).unwrap();
    assert!(refusal.starts_with(NOT_STARTED), "{refusal}");
    assert!(refusal.contains("needs 4.0 GB free"), "{refusal}");
    assert!(
        refusal.contains("safe cleanup left insufficient space"),
        "{refusal}"
    );
    assert!(scans.is_empty(), "{scans:?}");
    assert!(retained.is_file());
    assert_eq!(room.pauses(), 0);
}

#[test]
fn a_shared_build_waits_for_its_reader_before_asking_for_disk_space() {
    let room = FakeRoom::new(&[Some(7 * GB), Some(9 * GB)]);
    let f = with_room("room-shared-reader", false, &room);
    f.manager.seed_growth("lint", &[4 * GB, 4 * GB]);
    f.manager.hold_other_build();
    reserve_held(&f, 4 * GB, 7 * GB);

    let reader = hold_outputs(&f.dir, &names(&["target"]), &Use::Read).unwrap();
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
    let work = steps.begin(Kind::Verb("test".to_owned()), Work::default());
    let first = {
        let manager = f.manager.clone();
        let work = work.clone();
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "lint", &[])
        })
    };
    while !work
        .waits()
        .iter()
        .any(|wait| wait.contains("published products in use"))
    {
        thread::yield_now();
    }
    let second = spawn_ensure(&f, "lint");
    until_waiting(&f.manager, (1, 0));
    let early_reads = room.reads();
    let early_pauses = room.pauses();
    assert!(f.launcher.builds().is_empty());
    assert_eq!(f.manager.reserved_bytes(), 4 * GB);

    // Once the reader finishes, the build still needs 5 GB beyond the other
    // writer's 4 GB. Only the second reading permits it to start.
    room.set(&[Some(7 * GB), Some(9 * GB)]);
    drop(reader);
    assert!(matches!(first.join().unwrap(), BuildResult::Built { .. }));
    assert!(matches!(second.join().unwrap(), BuildResult::Current));
    assert_eq!(f.launcher.builds().len(), 1);
    assert_eq!(room.pauses() - early_pauses, pauses_per_reading());
    assert_eq!((early_reads, early_pauses), (0, 0));
}

/// Products share the directory of compiled crates, so its size says little about what one of them
/// adds. In cloud landings on December 28, 2026 two builds beside a full build pack reserved 10 GB
/// and 7 GB with 11 GB free, and took turns, though builds like them added at most 3.5 GB and
/// 4.4 GB. What the manifest says a warm build adds lets both run. It says nothing about a cold
/// build, which still waits.
#[test]
fn a_warm_build_reserves_no_more_than_its_manifest_says_it_adds() {
    let waits = pauses_per_reading();
    for (present, warm_gb, pauses) in [
        (true, None, waits),
        (true, Some(5), 0),
        (true, Some(6), waits),
        (false, Some(5), waits),
    ] {
        let room = FakeRoom::new(&[Some(11 * GB), Some(2 * START_BYTES)]);
        let f = with_room("room-warm-declared", false, &room);
        edit_product(&f, "tests", |p| p.warm_gb = warm_gb);
        f.manager.hold_other_build();
        reserve_held(&f, 6 * GB, 11 * GB);
        if present {
            fs::create_dir_all(f.dir.join("target")).unwrap();
            fs::write(f.dir.join("target").join("unpacked"), "output").unwrap();
        }
        let result = f.manager.ensure(&tree(), "tests", &[]);
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
        assert_eq!(room.pauses(), pauses, "{present} {warm_gb:?}");
    }
}

#[test]
fn freeing_disk_space_wakes_a_waiting_build_immediately() {
    let room = FakeRoom::new(&[Some(7 * GB)]);
    let f = with_room("room-wake-on-reclaim", false, &room);
    f.manager.seed_growth("tests", &[4 * GB, 4 * GB]);
    f.manager.hold_other_build();
    reserve_held(&f, 4 * GB, 7 * GB);

    let waiting = spawn_ensure(&f, "tests");
    while f.manager.waiting_for_room() == 0 {
        thread::yield_now();
    }
    let before_pauses = room.pauses();
    let volume = f.dir.clone();
    // Freeing 3 GB credits the running build's reservation and bumps room_epoch, so the
    // waiting build wakes on the next tick instead of sleeping a full RECHECK interval.
    f.manager.release_beside_builds(&volume, &mut || {
        room.set(&[Some(10 * GB)]);
    });

    assert!(matches!(waiting.join().unwrap(), BuildResult::Built { .. }));
    assert!(
        room.pauses() - before_pauses < pauses_per_reading(),
        "woke only after a full RECHECK interval"
    );
}
