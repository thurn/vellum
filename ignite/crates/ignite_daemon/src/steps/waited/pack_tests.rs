use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::{MachineId, TreeId};
use ignite_core::protocol::hub::{DiskObservation, PackTaken};
use ignite_core::time::Timestamp;

use crate::steps::{Kind, Steps, Work};

const GB: u64 = 1 << 30;

#[test]
fn a_cloud_start_records_its_startup_pack_without_a_disk_probe() {
    let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
    let steps = Steps::new(clock.clone());
    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        MachineId::new("cloud-machine").unwrap(),
        clock,
    );
    let start = steps.begin(Kind::Verb("start".to_owned()), Work::default());
    let entered = start.enter();
    let ticket = "T1".parse().unwrap();
    let session = "cse_worker".parse().unwrap();
    crate::steps::set_ticket(&ticket, Some(&session));
    let startup = PackTaken {
        commit: "7654321".to_owned(),
        behind: 8,
        age_seconds: Some(7200),
        bytes: 3 * GB,
        refresh: false,
        omitted: vec!["engine/target".to_owned()],
    };
    crate::cloud_trees::report(
        &TreeId::new("tree-1").unwrap(),
        &Ok(crate::trees::PackOutcome::Unpacked {
            commit: startup.commit.parse().unwrap(),
            behind: 8,
            bytes: startup.bytes,
            age_seconds: startup.age_seconds,
            products: None,
            dirs: vec!["target".to_owned()],
            touched: 0,
            outside: Vec::new(),
            shortfall: Some(crate::trees::Shortfall {
                left_out: vec![("engine/target".to_owned(), GB)],
                free: 10 * GB,
                needed: 11 * GB,
                unkept: Vec::new(),
            }),
        }),
        std::time::Instant::now(),
        "starts from",
        false,
    );
    drop(entered);
    cache.record_waits_and_disk(&start.test_snapshot(), "version");
    let empty_start = steps.begin(Kind::Verb("start".to_owned()), Work::default());
    let entered = empty_start.enter();
    crate::steps::set_ticket(&ticket, Some(&session));
    super::observe_startup_pack(None);
    drop(entered);
    cache.record_waits_and_disk(&empty_start.test_snapshot(), "version");

    let records = hub.stored_records();
    let samples: Vec<_> = records.iter().filter(|r| r.verb == "disk-sample").collect();
    let [start, empty_start] = samples.as_slice() else {
        panic!("expected a disk sample from each start");
    };
    for (row, packs) in [(start, vec![startup]), (empty_start, Vec::new())] {
        assert_eq!(row.family.as_deref(), Some("start"));
        assert_eq!(row.ticket.as_ref(), Some(&ticket));
        assert_eq!(row.session.as_ref(), Some(&session));
        assert_eq!(
            row.disk,
            Some(DiskObservation::Progress {
                min_free_bytes: None,
                total_bytes: None,
                packs: Some(packs),
            })
        );
    }
}

/// The gate records its refresh alongside the container's memory and disk readings.
#[test]
fn a_cloud_verb_records_its_container_peaks_and_packs() {
    static MEMORY: AtomicU64 = AtomicU64::new(GB);
    super::measure_container(Box::new(|| super::ContainerReading {
        used_memory_bytes: Some(MEMORY.load(Ordering::Relaxed)),
        disk_total_bytes: Some(100 * GB),
    }));
    let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
    let steps = Steps::new(clock.clone());
    let free = Arc::new(AtomicU64::new(60 * GB));
    let probe = free.clone();
    steps.measure_disk(move || Some(probe.load(Ordering::Relaxed)));
    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        MachineId::new("cloud-machine").unwrap(),
        clock.clone(),
    );
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let entered = land.enter();
    land.set_step("building");
    MEMORY.store(9 * GB, Ordering::Relaxed);
    free.store(20 * GB, Ordering::Relaxed);
    let pack = PackTaken {
        commit: "8c1f2ab".to_owned(),
        behind: 3,
        age_seconds: Some(3600),
        bytes: 4 * GB,
        refresh: true,
        omitted: Vec::new(),
    };
    super::observe_pack(pack.clone());
    clock.advance(600.0);
    land.set_step("testing");
    MEMORY.store(2 * GB, Ordering::Relaxed);
    free.store(50 * GB, Ordering::Relaxed);
    clock.advance(300.0);
    drop(entered);

    // The host returns the readings before the verb finishes. A rejected push can
    // still use the ordinary exit path with the same observations.
    let gate = land.refuse_with_sample("pushing").cloud_gate.unwrap();
    assert_eq!(gate.at.millis() - gate.started.millis(), 900_000);
    assert_eq!(gate.peak_memory_bytes, Some(9 * GB));
    assert_eq!(gate.min_free_bytes, Some(20 * GB));
    assert_eq!(gate.packs, Some(vec![pack.clone()]));
    land.allow_stop();

    cache.record_waits_and_disk(&land.test_snapshot(), "version");
    let records = hub.stored_records();
    let sample = records.iter().find(|r| r.verb == "disk-sample").unwrap();
    assert_eq!(sample.family.as_deref(), Some("land"));
    assert!((sample.wall_s - 900.0).abs() < 1e-9);
    assert_eq!(sample.peak_mb, 9 * 1024);
    assert_eq!(
        sample.disk,
        Some(DiskObservation::Progress {
            min_free_bytes: Some(20 * GB),
            total_bytes: Some(100 * GB),
            packs: Some(vec![pack]),
        })
    );
}
