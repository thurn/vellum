//! Build slots on a volume where files outside the trees use space the settings promised to them.

use super::*;
use crate::trees::VolumeUse;

/// A 1,000 GB volume of which files outside the trees use `outside_gb`.
fn other_files_use(f: &Fixture, outside_gb: u64) {
    f.trees.set_volume_use(VolumeUse {
        root: f.trees.root(),
        total: 1000 * BYTES_PER_GB,
        outside: outside_gb * BYTES_PER_GB,
    });
}

/// Leases a tree for `ticket` and leaves build output in it.
fn built(f: &Fixture, ticket: &str) -> TreeLease {
    f.clock.advance(1.0);
    let lease = f.lease(ticket, false);
    write(&lease.path, "out/compiled", ticket);
    lease
}

fn free(f: &Fixture, lease: &TreeLease) {
    f.clock.advance(1.0);
    let now = f.trees.now();
    store::release(&f.trees.lock().db, lease.tree.as_str(), None, &now).unwrap();
}

#[test]
fn other_files_on_the_volume_lower_the_configured_slots() {
    let f = Fixture::with_landing(3, 1, 1);
    set_slot_budget(&f, 5);
    assert_eq!(f.trees.build_slots().total, 5, "nothing is measured yet");
    other_files_use(&f, 500);
    assert_eq!(f.trees.build_slots().total, 5);
    other_files_use(&f, 650);
    assert_eq!(f.trees.build_slots().total, 3);

    // Three slots, one of them for landing trees, so a third ticket tree cannot build.
    let _held = [built(&f, "T.1"), built(&f, "T.2")];
    let third = f.lease("T.3", false);
    let take = || f.trees.take_build_slot(&third.tree, &[], true).unwrap();
    assert!(take().is_none());
    other_files_use(&f, 500);
    assert!(take().is_some());

    other_files_use(&f, 990);
    assert_eq!(f.trees.build_slots().total, 1, "one build can always run");
}

#[test]
fn free_trees_that_no_longer_fit_on_the_volume_are_cleared() {
    let f = Fixture::with_landing(4, 1, 1);
    set_slot_budget(&f, 5);
    let trees = ["T.1", "T.2", "T.3", "T.4"].map(|ticket| built(&f, ticket));
    for lease in &trees[1..] {
        free(&f, lease);
    }
    let holding = || {
        f.trees.clear_trees_that_do_not_fit().unwrap();
        trees
            .each_ref()
            .map(|lease| lease.path.join("out/compiled").is_file())
    };
    other_files_use(&f, 500);
    assert_eq!(holding(), [true; 4]);
    other_files_use(&f, 800);
    assert_eq!(
        holding(),
        [true, false, false, true],
        "the least recently used free trees go, and the leased one stays"
    );
    other_files_use(&f, 900);
    assert_eq!(holding(), [true, false, false, false]);
    other_files_use(&f, 990);
    assert_eq!(holding(), [true, false, false, false]);
}

/// The measurement compares the trees' outputs with the real volume, so it can only be checked
/// for what does not depend on the machine.
#[test]
fn measuring_the_trees_records_the_rest_of_the_volume() {
    let f = Fixture::new(1, 1);
    assert_eq!(f.trees.volume_use(), None);
    let lease = built(&f, "T.1");
    write(&lease.path, "out/large", &"x".repeat(64 * 1024));
    assert!(f.trees.measure_volume().unwrap() >= 64 * 1024);
    let volume = f.trees.volume_use().unwrap();
    assert!(volume.outside > 0 && volume.outside < volume.total);
}
