//! The build slot past the configured ones that a request to verify a staging failure may hold.

use super::*;

/// Three configured slots, two of them for tickets, at a tree ceiling of `ceiling_gb`.
fn three_slots(f: &Fixture, ceiling_gb: u32) {
    crate::fleet_notice::write(
        &f.trees.lock().db,
        &FleetNotice {
            trees: TreeSettings {
                tree_ceiling_gb: ceiling_gb,
                tree_space_gb: Some(TreeSpace::Gigabytes(3 * ceiling_gb)),
                ..TreeSettings::default()
            },
            ..FleetNotice::default()
        },
    )
    .unwrap();
}

/// A ceiling that no test machine has free, one million GB.
const NO_ROOM: u32 = 1_000_000;

fn lease_verification(f: &Fixture, ticket: &str) -> TreeLease {
    let mut request = f.request(ticket, false);
    request.verifies_staging = true;
    match f.trees.lease(request).unwrap() {
        Lease::Ready(lease) => lease,
        Lease::Waiting(waiter) => panic!("expected a free tree: {}", waiter.reason()),
    }
}

/// Builds in `lease`'s tree and leaves output there. Returns whether it got a slot.
fn builds(f: &Fixture, lease: &TreeLease) -> bool {
    let slot = f.trees.take_build_slot(&lease.tree, &[], true).unwrap();
    if slot.is_some() {
        write(&lease.path, "out/compiled", lease.tree.as_str());
    }
    slot.is_some()
}

#[test]
fn one_staging_verification_builds_past_the_configured_slots() {
    let f = Fixture::with_landing(6, 2, 1);
    three_slots(&f, 1);
    let ordinary = ["T.1", "T.2", "T.3"].map(|ticket| f.lease(ticket, false));
    let requests = ["V.1", "V.2"].map(|ticket| lease_verification(&f, ticket));
    assert!(builds(&f, &ordinary[0]) && builds(&f, &ordinary[1]));

    three_slots(&f, NO_ROOM);
    assert!(!builds(&f, &requests[0]), "the disk has no room for a tree");
    three_slots(&f, 1);
    assert!(builds(&f, &requests[0]));
    assert!(!builds(&f, &requests[1]), "only one may go past the slots");
    assert!(!builds(&f, &ordinary[2]));
    let pressure = f.trees.dispatch_pressure(0, 0, None);
    assert_eq!(pressure.tree_ceiling_gb, Some(1));
    assert_eq!(pressure.build_slots, 3);
    assert_eq!(pressure.build_slots_free, 0);
    assert_eq!(f.trees.build_slots().free, 1, "the landing slot stays free");
    let tip = f
        .trees
        .lease_landing("tip verification", &f.tip())
        .unwrap()
        .unwrap();
    assert!(builds(&f, &tip), "tip verification keeps its slot");
}

/// A verification that built while a slot was free leaves that slot to other tickets, and its
/// tree is an ordinary one again once the lease ends.
#[test]
fn a_staging_verification_does_not_use_up_an_ordinary_slot() {
    let f = Fixture::with_landing(6, 2, 1);
    three_slots(&f, 1);
    let request = lease_verification(&f, "V.1");
    assert!(builds(&f, &request));
    assert_eq!(f.trees.dispatch_pressure(0, 0, None).build_slots_free, 2);
    let ordinary = ["T.1", "T.2", "T.3"].map(|ticket| f.lease(ticket, false));
    assert!(builds(&f, &ordinary[0]) && builds(&f, &ordinary[1]));
    assert!(!builds(&f, &ordinary[2]));

    store::release(&f.trees.lock().db, request.tree.as_str(), None, "now").unwrap();
    assert!(!f.trees.row(&request.tree).unwrap().verifies_staging);
    assert!(!builds(&f, &ordinary[2]), "two ordinary trees hold output");
}
