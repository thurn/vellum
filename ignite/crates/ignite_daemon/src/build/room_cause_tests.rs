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
