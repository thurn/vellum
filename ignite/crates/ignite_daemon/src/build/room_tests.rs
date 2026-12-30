//! A build waits while the disk has less free space than its estimate (the fallback, half the
//! tree ceiling, below [`START_BYTES`], for a product with no measurements) and another build that
//! could free space is running, instead of starting and failing with `ENOSPC` partway through. A
//! build alone on its machine starts at once, because nothing would ever free space for it,
//! unless its measured growth alone is more than the disk has.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize};

use super::*;
use crate::build::DiskRoom;
use crate::build::room::RECHECK;

const GB: u64 = ignite_core::capacity::BYTES_PER_GB;
const START_BYTES: u64 = 30 * GB;

/// A disk whose free space reads from `volume`, or from a script, the last reading repeating
/// once it runs out, and whose pauses return at once.
///
/// Give a test that expects a cleanup a `volume` that follows the files it deletes. A script
/// counts reads, so it shifts when the daemon reads the disk once more on the way.
#[derive(Default)]
struct FakeRoom {
    volume: Option<Box<dyn Fn() -> u64 + Send + Sync>>,
    readings: Mutex<VecDeque<Option<u64>>>,
    reads: Mutex<usize>,
    pauses: Mutex<usize>,
}

impl FakeRoom {
    fn new(readings: &[Option<u64>]) -> Arc<Self> {
        Arc::new(Self {
            readings: Mutex::new(readings.iter().copied().collect()),
            ..Self::default()
        })
    }

    fn following(volume: impl Fn() -> u64 + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            volume: Some(Box::new(volume)),
            ..Self::default()
        })
    }

    fn set(&self, readings: &[Option<u64>]) {
        *lock(&self.readings) = readings.iter().copied().collect();
    }

    fn reads(&self) -> usize {
        *lock(&self.reads)
    }

    fn pauses(&self) -> usize {
        *lock(&self.pauses)
    }
}

impl DiskRoom for FakeRoom {
    fn available(&self, _: &Path) -> Option<u64> {
        *lock(&self.reads) += 1;
        if let Some(volume) = &self.volume {
            return Some(volume());
        }
        let mut readings = lock(&self.readings);
        if readings.len() > 1 {
            readings.pop_front().flatten()
        } else {
            readings.front().copied().flatten()
        }
    }

    fn pause(&self, _: std::time::Duration) {
        *lock(&self.pauses) += 1;
        thread::yield_now();
    }
}

/// The fixture's manager, made to wait for disk space on `room`.
fn with_room(name: &str, gated: bool, room: &Arc<FakeRoom>) -> Fixture {
    let mut f = fixture(name, gated);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    f.manager = Arc::new(manager.with_room(Arc::clone(room) as Arc<dyn DiskRoom>));
    f
}

/// How many pauses one wait between two readings of the free space takes.
fn pauses_per_reading() -> usize {
    usize::try_from(RECHECK.as_millis() / super::flight::STOP_RECHECK.as_millis()).unwrap()
}

#[test]
fn a_build_waits_while_the_disk_is_short_and_starts_once_it_has_room() {
    let room = FakeRoom::new(&[Some(2), Some(START_BYTES - 1), Some(START_BYTES)]);
    let f = with_room("room-waits", false, &room);
    f.manager.hold_other_build();
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    // Two readings were short, each followed by a wait, and the third had room. A fourth, after
    // the build, measured its growth.
    assert_eq!(room.reads(), 4);
    assert_eq!(room.pauses(), 2 * pauses_per_reading());
    assert_eq!(f.launcher.builds().len(), 1);
}

#[test]
fn a_cloud_check_records_disk_admission_and_progress_separately_from_shared_builds() {
    use ignite_core::fakes::{FakeClock, FakeHub};
    use ignite_core::ids::{MachineId, SessionId, TicketId};
    use ignite_core::protocol::hub::DiskObservation;
    use ignite_core::time::Timestamp;

    use crate::steps::waited::{BuildWait, waiting_with_progress};
    use crate::steps::{Kind, Steps, Work};

    let room = FakeRoom::new(&[Some(7 * GB), Some(6 * GB), Some(20 * GB)]);
    let f = with_room("cloud-disk-record", false, &room);
    f.manager.hold_other_build();
    f.manager.seed_growth("tests", &[4 * GB, 4 * GB]);
    reserve_held(&f, 4 * GB, 7 * GB);

    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let progress = FakeRoom::new(&[None, Some(3 * GB), Some(10 * GB)]);
    steps.measure_disk(move || progress.available(Path::new(".")));
    let ticket = TicketId::new("t.1").unwrap();
    let session = SessionId::new("cloud-session").unwrap();
    let work = Work {
        ticket: Some(ticket.clone()),
        session: Some(session.clone()),
        tree: Some(tree()),
        ..Work::default()
    };
    let check = steps.begin(Kind::Verb("check".to_owned()), work.clone());
    let entered = check.enter();
    check.set_step("listing checks");
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
    {
        let _shared = waiting_with_progress("building other tests", None, Some(BuildWait::Shared));
        clock.advance(2.0);
    }
    drop(entered);

    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        MachineId::new("cloud-machine").unwrap(),
        clock,
    );
    cache.record_waits_and_disk(&check.test_snapshot(), "version");

    let records = hub.stored_records();
    assert_eq!(records.len(), 3);
    for record in &records {
        assert_eq!(record.ticket.as_ref(), Some(&ticket));
        assert_eq!(record.session.as_ref(), Some(&session));
        assert_eq!(record.tree, work.tree);
    }
    let disk_wait = &records[0];
    assert_eq!(disk_wait.family.as_deref(), Some("check:disk-space"));
    let Some(DiskObservation::Wait { admissions }) = &disk_wait.disk else {
        panic!("missing admission inputs")
    };
    assert_eq!(
        (
            admissions.len(),
            admissions[0].free_bytes,
            admissions[0].predicted_growth_bytes,
            admissions[0].measured_growth_bytes,
            admissions[0].reserved_bytes
        ),
        (1, 7 * GB, 5 * GB, Some(4 * GB), 4 * GB)
    );
    assert_eq!(records[1].family.as_deref(), Some("check:shared-build"));
    assert_eq!(records[1].disk, None);
    assert_eq!(records[2].verb, "disk-sample");
    assert_eq!(records[2].family.as_deref(), Some("check"));
    assert_eq!(
        records[2].disk,
        Some(DiskObservation::Progress {
            min_free_bytes: Some(3 * GB),
            total_bytes: None,
            packs: None,
        })
    );

    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
    steps.measure_disk(|| None);
    let land = steps.begin(Kind::Verb("land".to_owned()), work);
    land.set_step("rebasing");
    cache.record_waits_and_disk(&land.test_snapshot(), "version");
    let records = hub.stored_records();
    assert_eq!(records[3].family.as_deref(), Some("land"));
    assert_eq!(
        records[3].disk,
        Some(DiskObservation::Progress {
            min_free_bytes: None,
            total_bytes: None,
            packs: None,
        })
    );
}

/// In a cloud container the one tree's outputs are under the ceiling and nothing else builds, so
/// a wait for space would never end.
#[test]
fn a_build_alone_on_its_machine_starts_on_a_short_disk() {
    let room = FakeRoom::new(&[Some(START_BYTES - 1)]);
    let f = with_room("room-alone", false, &room);
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), 0);
}

/// Once the other builds end without freeing space, a waiting build stops waiting.
#[test]
fn a_waiting_build_starts_when_the_other_builds_end() {
    let room = FakeRoom::new(&[Some(1)]);
    let f = with_room("room-others-end", false, &room);
    f.manager.hold_other_build();
    let waiter = {
        let manager = Arc::clone(&f.manager);
        thread::spawn(move || manager.ensure(&tree(), "tests", &[]))
    };
    while room.pauses() == 0 {
        thread::yield_now();
    }
    f.manager.end_other_build();
    let result = waiter.join().unwrap();
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
}

#[test]
fn a_tree_that_holds_the_product_answers_without_reading_the_disk() {
    let room = FakeRoom::new(&[Some(START_BYTES * 2)]);
    let f = with_room("room-current", false, &room);
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
    room.set(&[Some(1)]);
    let reads = room.reads();
    assert_eq!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Current
    );
    assert_eq!(room.reads(), reads);
    assert_eq!(room.pauses(), 0);
}

#[test]
fn a_disk_whose_free_space_cannot_be_read_never_holds_a_build() {
    let room = FakeRoom::new(&[None]);
    let f = with_room("room-unreadable", false, &room);
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), 0);
}

#[test]
fn a_stopped_request_stops_waiting_for_disk_space_and_builds_nothing() {
    let room = FakeRoom::new(&[Some(1)]);
    let f = with_room("room-stopped", false, &room);
    f.manager.hold_other_build();
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    let check = steps.begin(
        crate::steps::Kind::Verb("check".to_owned()),
        crate::steps::Work::default(),
    );
    let waiter = {
        let (manager, check) = (Arc::clone(&f.manager), Arc::clone(&check));
        thread::spawn(move || {
            let _entered = check.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while room.pauses() == 0 {
        thread::yield_now();
    }
    check.request_stop().unwrap();
    let result = waiter.join().unwrap();
    let BuildResult::Failed { output, .. } = result else {
        panic!("{result:?}");
    };
    let text = fs::read_to_string(output).unwrap();
    assert!(text.contains("stopped waiting for disk space"), "{text}");
    assert!(f.launcher.builds().is_empty());
    // Nothing was remembered as failing, so the next request with room builds.
    room.set(&[Some(START_BYTES)]);
    let next = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(next, BuildResult::Built { .. }), "{next:?}");
}

/// Independent compiled products can use the same tree at once. Neither gives a tree-wide
/// cleanup the command lock until both builds have published their results.
#[test]
fn independent_compiled_builds_run_together_and_hold_off_cleanup() {
    let trees = crate::trees::tests::Fixture::new(1, 1);
    let lease = trees.lease("T.1", false);
    let clock = Arc::new(ignite_core::time::SystemClock);
    let steps = crate::steps::Steps::new(clock);
    let git = fixture("parallel-compiled-inputs", false).git;
    let mut f = manager_in(lease.path.clone(), git, true);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    f.manager = Arc::new(manager.with_room(FakeRoom::new(&[Some(u64::MAX)])));
    f.manager.attach_trees(&trees.trees);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    manifest
        .products
        .get_mut("scripted-compile")
        .unwrap()
        .outputs = names(&["other-target"]);
    f.manager.settings.manifest.set(manifest);

    let spawn = |product: &'static str| {
        let work = steps.begin(
            crate::steps::Kind::Verb("check".to_owned()),
            crate::steps::Work::default(),
        );
        let manager = f.manager.clone();
        let task = {
            let work = work.clone();
            thread::spawn(move || {
                let _entered = work.enter();
                manager.ensure(&tree(), product, &[])
            })
        };
        (work, task)
    };
    let (_, first) = spawn("tests");
    f.launcher.wait_for(|state| state.active == 1);
    let (second_work, second) = spawn("scripted-compile");
    let together = loop {
        if !second_work.waits().is_empty() || second.is_finished() {
            break false;
        }
        if f.launcher.with(|state| state.active == 2) {
            break true;
        }
        thread::yield_now();
    };

    let cleanup = crate::trees::command_lock(&lease.path).unwrap();
    let locked_during_both = matches!(cleanup.try_lock(), Err(fs::TryLockError::WouldBlock));
    if !locked_during_both {
        let _ = cleanup.unlock();
    }
    f.launcher.release_one();
    let built_first = first.join().unwrap();
    let locked_during_second = matches!(cleanup.try_lock(), Err(fs::TryLockError::WouldBlock));
    if !locked_during_second {
        let _ = cleanup.unlock();
    }
    f.launcher.release_one();
    let built_second = second.join().unwrap();

    assert!(together, "independent targets waited on one another");
    assert!(locked_during_both && locked_during_second);
    assert!(cleanup.try_lock().is_ok());
    assert!(matches!(built_first, BuildResult::Built { .. }));
    assert!(matches!(built_second, BuildResult::Built { .. }));
}

/// Changes what the manifest says about `product`.
fn edit_product(f: &Fixture, product: &str, edit: impl FnOnce(&mut Product)) {
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    edit(manifest.products.get_mut(product).unwrap());
    f.manager.settings.manifest.set(manifest);
}

/// Gives `product` its own output directory, so that it can build beside `tests`.
fn own_outputs(f: &Fixture, product: &str) {
    edit_product(f, product, |p| {
        p.outputs = names(&[&format!("{product}-target")]);
    });
}

fn spawn_ensure(f: &Fixture, product: &'static str) -> thread::JoinHandle<BuildResult> {
    let manager = Arc::clone(&f.manager);
    thread::spawn(move || manager.ensure(&tree(), product, &[]))
}

/// A product whose recent builds added little starts on a disk far under the fallback, while
/// another build runs.
#[test]
fn a_build_starts_when_its_measured_growth_fits() {
    let room = FakeRoom::new(&[Some(6 * GB)]);
    let f = with_room("room-measured", false, &room);
    f.manager.seed_growth("tests", &[4 * GB, 3 * GB]);
    f.manager.hold_other_build();
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), 0);
}

/// Another product's measurements say nothing about a new product, which waits for the fallback.
#[test]
fn a_product_without_measurements_waits_for_the_fallback() {
    let room = FakeRoom::new(&[Some(6 * GB), Some(START_BYTES)]);
    let f = with_room("room-fallback", false, &room);
    f.manager.seed_growth("lint", &[4 * GB, 3 * GB]);
    f.manager.seed_growth("tests", &[GB]);
    f.manager.hold_other_build();
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), pauses_per_reading());
}

/// A build over outputs already in its tree, as after a cloud checkout unpacks a build pack,
/// rebuilds only what changed. Without measurements, and over outputs that hold little, it needs
/// an eighth of the tree ceiling free, a quarter of [`START_BYTES`], not half the ceiling.
#[test]
fn a_build_over_small_present_outputs_needs_an_eighth_of_the_ceiling() {
    let room = FakeRoom::new(&[Some(START_BYTES / 4)]);
    let f = with_room("room-warm-fallback", false, &room);
    f.manager.hold_other_build();
    fs::create_dir_all(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target").join("unpacked"), "output").unwrap();
    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), 0);
}

/// A build pack can hold the compiled crates that the client's builds share without the client's
/// own programs. A build over those crates is not cold: it reserves at most a quarter of the
/// ceiling. In cloud landings on 2026-12-25 it reserved half, and the builds beside it waited.
/// The programs alone do not make a build warm, because it compiles every crate again. It then
/// needs half the ceiling, or what the product's manifest says a cold build adds.
#[test]
fn a_build_is_cold_only_without_the_crates_it_reuses() {
    let waits = pauses_per_reading();
    for (present, cold_gb, pauses) in [
        ("target", None, 0),
        ("app/programs", None, waits),
        ("app/programs", Some(15), 0),
        ("app/programs", Some(16), waits),
    ] {
        let room = FakeRoom::new(&[Some(START_BYTES / 2), Some(START_BYTES)]);
        let f = with_room("room-shared-crates", false, &room);
        edit_product(&f, "tests", |p| {
            p.outputs = names(&["target", "app/programs"]);
            p.cold_gb = cold_gb;
        });
        f.manager.hold_other_build();
        fs::create_dir_all(f.dir.join(present)).unwrap();
        fs::write(f.dir.join(present).join("unpacked"), "output").unwrap();
        let result = f.manager.ensure(&tree(), "tests", &[]);
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
        assert_eq!(room.pauses(), pauses, "{present} {cold_gb:?}");
    }
}

/// A running build holds its estimate in reserve, so a second build that would fit only on the
/// disk's raw free space waits, and a failed build gives its reservation back.
#[test]
fn a_failed_build_gives_back_the_room_it_reserved() {
    let room = FakeRoom::new(&[Some(12 * GB)]);
    let f = with_room("room-reserved", true, &room);
    own_outputs(&f, "lint");
    // Estimates: 5 GB for `tests` and 7.5 GB for `lint`, together more than the 12 GB free.
    f.manager.seed_growth("tests", &[4 * GB, 4 * GB]);
    f.manager.seed_growth("lint", &[6 * GB, 6 * GB]);
    f.launcher
        .with(|state| state.failing = Some((Some(1), false)));
    let tests = spawn_ensure(&f, "tests");
    f.launcher.wait_for(|state| state.active == 1);
    assert_eq!(f.manager.reserved_bytes(), 5 * GB);
    let lint = spawn_ensure(&f, "lint");
    while f.manager.waiting_for_room() == 0 {
        thread::yield_now();
    }
    assert_eq!(f.launcher.builds().len(), 1);

    f.launcher.release_one();
    let failed = tests.join().unwrap();
    assert!(matches!(failed, BuildResult::Failed { .. }), "{failed:?}");
    f.launcher
        .wait_for(|state| state.builds == 2 && state.active == 1);
    assert_eq!(f.manager.reserved_bytes(), 15 * GB / 2);
    f.launcher.release_one();
    assert!(matches!(lint.join().unwrap(), BuildResult::Failed { .. }));
    assert_eq!(f.manager.reserved_bytes(), 0);
    // A failed build is not measured.
    assert_eq!(f.manager.growth_of("tests"), [4 * GB, 4 * GB]);
}

/// Builds that wait for room cannot free any, so they never wait for each other: once the build
/// that could free space ends, one starts and the other waits only for that one.
#[test]
fn builds_waiting_for_room_do_not_wait_for_each_other() {
    let room = FakeRoom::new(&[Some(GB)]);
    let f = with_room("room-no-deadlock", false, &room);
    own_outputs(&f, "lint");
    f.manager.hold_other_build();
    let tests = spawn_ensure(&f, "tests");
    let lint = spawn_ensure(&f, "lint");
    while f.manager.waiting_for_room() < 2 {
        thread::yield_now();
    }
    f.manager.end_other_build();
    for result in [tests.join().unwrap(), lint.join().unwrap()] {
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    }
    assert_eq!(f.launcher.builds().len(), 2);
    assert_eq!(f.manager.reserved_bytes(), 0);
}

/// With nothing to free space, a build whose measured growth alone is more than the disk has
/// fails at once with the shortage instead of failing partway with `ENOSPC`, and is not
/// remembered as the change's failure.
#[test]
fn a_build_alone_whose_measured_growth_cannot_fit_reports_the_shortage() {
    let room = FakeRoom::new(&[Some(5 * GB)]);
    let f = with_room("room-short", false, &room);
    f.manager.seed_growth("tests", &[10 * GB, 8 * GB]);
    let result = f.manager.ensure(&tree(), "tests", &[]);
    let BuildResult::Failed { output, .. } = result else {
        panic!("{result:?}");
    };
    let text = fs::read_to_string(output).unwrap();
    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("needs 10.0 GB free"), "{text}");
    assert!(text.contains("free 5.0 GB more"), "{text}");
    assert!(f.launcher.builds().is_empty());
    assert_eq!(room.pauses(), 0);
    room.set(&[Some(20 * GB)]);
    let next = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(next, BuildResult::Built { .. }), "{next:?}");
}

/// A build alone records the free space it used, and a restarted manager reads it back. A build
/// beside another is not measured, because the other's writes would count as its own.
#[test]
fn a_build_alone_records_its_growth_and_one_beside_another_does_not() {
    let room = FakeRoom::new(&[Some(20 * GB), Some(14 * GB)]);
    let f = with_room("room-growth", false, &room);
    let db = f.dir.join("daemon.db");
    let manager = Arc::into_inner(f.manager).unwrap();
    let f = Fixture {
        manager: Arc::new(manager.with_store(ignite_store::local::open(&db).unwrap())),
        ..f
    };
    let built = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
    assert_eq!(f.manager.growth_of("tests"), [6 * GB]);

    f.manager.seed_growth("lint", &[GB, GB]);
    f.manager.hold_other_build();
    room.set(&[Some(20 * GB), Some(10 * GB)]);
    let beside = f.manager.ensure(&tree(), "lint", &[]);
    assert!(matches!(beside, BuildResult::Built { .. }), "{beside:?}");
    assert_eq!(f.manager.growth_of("lint"), [GB, GB]);

    let restarted = manager_in(f.dir.clone(), Arc::clone(&f.git), false);
    let manager = Arc::into_inner(restarted.manager).unwrap();
    let manager = manager.with_store(ignite_store::local::open(&db).unwrap());
    assert_eq!(manager.growth_of("tests"), [6 * GB]);
}

/// On a lone tree below the disk threshold, the daemon cleans the tree's own reclaimable outputs
/// (incremental caches and replaced builds) and proceeds without waiting, or fails at once naming
/// the space needed if measured growth still cannot fit.
#[test]
fn a_lone_tree_below_disk_threshold_reclaims_outputs_and_proceeds_or_fails_at_once() {
    let trees = crate::trees::tests::Fixture::new(1, 1);
    let lease = trees.lease("T.1", false);
    let incremental = lease.path.join("target/debug/incremental/crate-a");
    fs::create_dir_all(&incremental).unwrap();
    fs::create_dir_all(lease.path.join("target/debug/.fingerprint")).unwrap();
    let cache_file = incremental.join("cache.bin");
    fs::write(&cache_file, vec![b'x'; 4096]).unwrap();

    let full = Arc::new(AtomicBool::new(false));
    let room = FakeRoom::following({
        let (full, cache_file) = (Arc::clone(&full), cache_file.clone());
        move || {
            if full.load(Ordering::SeqCst) || cache_file.exists() {
                5 * GB
            } else {
                25 * GB
            }
        }
    });
    let git = fixture("room-lone-reclaim-inputs", false).git;
    let mut f = manager_in(lease.path.clone(), git, false);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    f.manager = Arc::new(manager.with_room(Arc::clone(&room) as Arc<dyn DiskRoom>));
    f.manager.attach_trees(&trees.trees);

    let result = f.manager.ensure(&lease.tree, "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert!(
        !cache_file.exists(),
        "incremental cache should be reclaimed"
    );
    assert_eq!(room.pauses(), 0);

    // If measured growth still exceeds free space even after reclaiming, fail at once without
    // waiting.
    f.manager.seed_growth("lint", &[12 * GB, 10 * GB]);
    full.store(true, Ordering::SeqCst);
    let failed = f.manager.ensure(&lease.tree, "lint", &[]);
    let BuildResult::Failed { output, .. } = failed else {
        panic!("{failed:?}");
    };
    let text = fs::read_to_string(output).unwrap();
    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("needs 12.0 GB free"), "{text}");
    assert!(text.contains("free 7.0 GB more"), "{text}");
    assert_eq!(room.pauses(), 0);
}

#[test]
fn a_build_with_a_free_slot_reclaims_idle_output_and_reserves_from_the_new_reading() {
    let trees = crate::trees::tests::Fixture::new(4, 1);
    crate::trees::tests::set_slot_budget(&trees, 8);
    let lease = trees.lease("T.1", false);
    let other = trees.lease("T.2", false);
    let status = trees.trees.status().unwrap();
    let mut idle = status
        .trees
        .iter()
        .filter(|row| row.kind == crate::trees::Kind::Ticket && row.state == "free")
        .collect::<Vec<_>>();
    idle.sort_by_key(|row| &row.tree);
    let busy = crate::trees::command_lock(&idle[0].path).unwrap();
    busy.lock_shared().unwrap();
    let victim = &idle[1].tree;
    for row in &status.trees {
        fs::create_dir_all(row.path.join("out")).unwrap();
        fs::write(row.path.join("out/bin"), "compiled").unwrap();
    }
    assert!(trees.trees.build_slots().free > 0);

    let git = fixture("room-idle-inputs", false).git;
    let f = manager_in_tree(lease.tree.clone(), lease.path.clone(), git, false);
    // The tree ceiling is 100 GB. Local cleanup leaves 5 GB free, clearing the idle
    // tree brings it to 55 GB, and the build finishes with 50 GB free.
    let victim_output = idle[1].path.join("out/bin");
    let launcher = Arc::clone(&f.launcher);
    let room = FakeRoom::following(move || {
        if victim_output.exists() {
            5 * GB
        } else if launcher.builds().is_empty() {
            55 * GB
        } else {
            50 * GB
        }
    });
    let manager = Arc::into_inner(f.manager).unwrap().with_room(room.clone());
    manager.attach_trees(&trees.trees);
    let result = manager.ensure(&lease.tree, "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(manager.growth_of("tests"), [5 * GB]);
    assert_eq!(room.pauses(), 0);
    assert!(other.path.join("out/bin").exists());
    for row in &status.trees {
        assert_eq!(
            row.path.join("out/bin").exists(),
            &row.tree != victim,
            "{}",
            row.tree
        );
    }
}

#[test]
fn express_builds_clear_only_as_many_idle_trees_as_needed_up_to_the_limit() {
    use ignite_core::protocol::host::ExpressBuildStage;

    let trees = crate::trees::tests::Fixture::new(5, 1);
    crate::trees::tests::set_slot_budget(&trees, 8);
    let lease = trees.lease("T.1", false);
    let mut idle = trees
        .trees
        .status()
        .unwrap()
        .trees
        .into_iter()
        .filter(|row| row.kind == crate::trees::Kind::Ticket && row.state == "free")
        .collect::<Vec<_>>();
    idle.sort_by(|a, b| a.tree.cmp(&b.tree));
    // The disk has room once the first `needed` idle trees are cleared.
    let needed = Arc::new(AtomicUsize::new(0));
    let room = FakeRoom::following({
        let needed = Arc::clone(&needed);
        let outputs: Vec<_> = idle.iter().map(|row| row.path.join("out")).collect();
        move || match outputs.get(..needed.load(Ordering::SeqCst)) {
            Some(first) if first.iter().all(|output| !output.exists()) => 50 * GB,
            _ => 5 * GB,
        }
    });
    let f = fixture("room-idle-express", false);
    let manager = Arc::into_inner(f.manager).unwrap().with_room(room.clone());
    manager.attach_trees(&trees.trees);
    // No number of cleared trees is enough in the last case, which stops at the limit.
    for (trees_needed, cleared) in [(0, 0), (1, 1), (2, 2), (usize::MAX, 3)] {
        for row in &idle {
            fs::create_dir_all(row.path.join("out")).unwrap();
        }
        needed.store(trees_needed, Ordering::SeqCst);
        manager
            .express_build(&lease.path, Path::new("out"), ExpressBuildStage::Prepare)
            .unwrap();
        assert!(lease.path.join("out").is_dir());
        for (i, row) in idle.iter().enumerate() {
            assert_eq!(row.path.join("out").exists(), i >= cleared, "{}", row.tree);
        }
    }
    assert_eq!(room.pauses(), 0);
}

/// A scratch volume whose free space increases only after the clippy cache is removed. One
/// fixture KiB represents one GB on the container, so the regression uses real files cheaply.
struct CloudScratch {
    checkout: PathBuf,
    clippy_output: PathBuf,
}

impl DiskRoom for CloudScratch {
    fn available(&self, path: &Path) -> Option<u64> {
        assert_eq!(path, self.checkout);
        let clippy_bytes = fs::metadata(&self.clippy_output).map_or(0, |file| file.len());
        Some(5_053_767_680 + (3072 - clippy_bytes) * GB / 1024)
    }

    fn pause(&self, _: std::time::Duration) {
        panic!("there is no other build that can free space");
    }
}

#[test]
fn cloud_rust_tests_reclaim_an_idle_clippy_cache_but_preserve_outputs_in_use() {
    let trees = crate::trees::tests::Fixture::checkout_only(1);
    let lease = trees.lease("T.1", false);
    let live = lease.path.join("target/debug/deps/test-current");
    fs::create_dir_all(live.parent().unwrap()).unwrap();
    fs::write(&live, "test binary").unwrap();
    let clippy_output = lease
        .path
        .join("target/clippy/debug/deps/lib-current.rmeta");
    fs::create_dir_all(clippy_output.parent().unwrap()).unwrap();
    fs::write(&clippy_output, [1; 3072]).unwrap();
    trees
        .trees
        .config()
        .compiled_outputs
        .set(["target".to_owned(), "target/clippy".to_owned()].into());

    let room = Arc::new(CloudScratch {
        checkout: lease.path.clone(),
        clippy_output: clippy_output.clone(),
    });
    let new_manager = || {
        let git = fixture("cloud-rust-room-inputs", false).git;
        let f = manager_in_tree(lease.tree.clone(), lease.path.clone(), git, false);
        let manager = Arc::try_unwrap(f.manager).ok().unwrap();
        let mut manifest = manager.settings.manifest.get().as_ref().clone();
        let rust_tests = manifest.products.remove("tests").unwrap();
        manifest
            .products
            .insert("rust-tests".to_owned(), rust_tests);
        manager.settings.manifest.set(manifest);
        manager.seed_growth("rust-tests", &[6 * GB, 5 * GB]);
        manager.attach_trees(&trees.trees);
        manager.with_room(room.clone())
    };
    let baseline = new_manager();
    let assert_short = |manager: &BuildManager| {
        let result = manager.ensure(&lease.tree, "rust-tests", &[]);
        let BuildResult::Failed { output, .. } = result else {
            panic!("{result:?}");
        };
        let text = fs::read_to_string(output).unwrap();
        assert!(text.starts_with(NOT_STARTED), "{text}");
        assert!(text.contains("needs 6.0 GB free"), "{text}");
        assert!(text.contains("free 0.9 GB more"), "{text}");
    };
    assert_short(&baseline);
    assert_eq!(room.available(&lease.path), Some(5_053_767_680));

    let with_reclaim = || {
        new_manager().with_room_outputs(BTreeMap::from([(
            "rust-tests".to_owned(),
            vec!["target".to_owned(), "target/clippy".to_owned()],
        )]))
    };
    let manager = with_reclaim();
    // A check already using the Clippy output keeps the shared command lock until it exits.
    let lock = crate::trees::command_lock(&lease.path).unwrap();
    lock.lock_shared().unwrap();
    assert_short(&manager);
    assert!(clippy_output.is_file());
    assert_eq!(lock.metadata().unwrap().len(), 0);
    drop(lock);

    let result = manager.ensure(&lease.tree, "rust-tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert!(!clippy_output.exists());
    assert_eq!(fs::read_to_string(&live).unwrap(), "test binary");
    assert_eq!(room.available(&lease.path), Some(8_053_767_680));
    assert_eq!(
        crate::trees::command_lock(&lease.path)
            .unwrap()
            .metadata()
            .unwrap()
            .len(),
        1
    );

    // The tree now has nothing expendable. Another build whose measured growth cannot fit
    // reports the actual shortfall instead of discarding the remaining test output.
    let harder_build = with_reclaim();
    harder_build.seed_growth("rust-tests", &[9 * GB]);
    let result = harder_build.ensure(&lease.tree, "rust-tests", &[]);
    let BuildResult::Failed { output, .. } = result else {
        panic!("{result:?}");
    };
    let text = fs::read_to_string(output).unwrap();
    assert!(text.contains("needs 9.0 GB free"), "{text}");
    assert!(text.contains("free 0.9 GB more"), "{text}");
    assert!(live.is_file());
}

#[path = "room_release_tests.rs"]
mod release;

#[path = "room_discard_tests.rs"]
mod discard;

#[path = "room_cause_tests.rs"]
mod cause;

#[path = "room_defer_tests.rs"]
mod defer;

fn reserve_held(f: &Fixture, bytes: u64, start_free: u64) {
    let mut state = lock(&f.manager.state);
    let key = state.flights.keys().next().unwrap().clone();
    state.reserve(
        &key,
        super::growth::Estimate {
            bytes,
            measured: Some(bytes),
        },
        f.dir.clone(),
        Some(start_free),
        true,
    );
}
