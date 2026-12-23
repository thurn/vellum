//! The slots kept back from ticket trees for landing trees (`ordinary_limit`).

use super::*;

/// Fills `ticket_slots` slots with leased ticket trees holding outputs, then has `landing`
/// landing trees, all leased, build in turn. Each is released once it has built, so a later
/// build that needs a slot could clear it.
/// Returns whether every landing tree's outputs survived the later ones' builds.
fn landing_builds_spare_each_other(total: u32, ticket_slots: u32, landing: u32) -> bool {
    let f = Fixture::with_landing(ticket_slots + 1, landing, 1);
    set_slot_budget(&f, total);
    for n in 1..=ticket_slots {
        let lease = f.lease(&format!("T.{n}"), false);
        let slot = f.trees.take_build_slot(&lease.tree, &[], true).unwrap();
        assert!(slot.is_some(), "ticket tree {n} of {ticket_slots} builds");
        write(&lease.path, "out/compiled", "ticket");
    }
    let extra = f.lease(&format!("T.{}", ticket_slots + 1), false);
    assert!(
        f.trees
            .take_build_slot(&extra.tree, &[], true)
            .unwrap()
            .is_none(),
        "ticket trees stop at the ordinary limit"
    );

    let leases: Vec<_> = (0..landing)
        .map(|_| f.trees.lease_landing("tip", &f.tip()).unwrap().unwrap())
        .collect();
    for lease in &leases {
        f.clock.advance(1.0);
        let slot = f.trees.take_build_slot(&lease.tree, &[], true).unwrap();
        assert!(slot.is_some(), "landing tree {} builds", lease.tree);
        write(&lease.path, "out/compiled", "landing");
        drop(slot);
        f.trees
            .release_landing(&lease.tree, Some(&f.tip()))
            .unwrap();
    }
    leases
        .iter()
        .all(|lease| lease.path.join("out/compiled").is_file())
}

#[test]
fn six_slots_keep_two_for_landing_trees_so_they_do_not_clear_each_other() {
    assert!(landing_builds_spare_each_other(6, 4, 2));
}

#[test]
fn five_slots_keep_one_for_landing_trees_which_take_turns_in_it() {
    assert!(!landing_builds_spare_each_other(5, 4, 2));
}

/// With two reserved slots, a machine with four landing trees cleared each one's outputs before
/// it built again, so its scheduled native sweeps started from nothing in every turn.
#[test]
fn each_of_four_landing_trees_keeps_its_slot() {
    assert!(landing_builds_spare_each_other(10, 6, 4));
}

#[test]
fn landing_trees_take_at_most_half_of_the_slots() {
    assert!(!landing_builds_spare_each_other(6, 3, 4));
}
