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
