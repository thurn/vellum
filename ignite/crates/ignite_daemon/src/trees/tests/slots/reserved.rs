//! The slots kept back from ticket trees for landing trees (`ordinary_limit`).

use super::*;

/// Fills `ticket_slots` slots with leased ticket trees holding outputs, then has two landing
/// trees build in turn: the first builds and is released while the second waits for a slot.
/// Returns whether the first landing tree's outputs survived the second one's build.
fn second_landing_build_spares_the_first(total: u32, ticket_slots: u32) -> bool {
    let f = Fixture::with_landing(ticket_slots + 1, 2, 1);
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

    f.clock.advance(1.0);
    let first = f.trees.lease_landing("tip", &f.tip()).unwrap().unwrap();
    drop(
        f.trees
            .take_build_slot(&first.tree, &[], true)
            .unwrap()
            .unwrap(),
    );
    write(&first.path, "out/compiled", "first");
    let second = f.trees.lease_landing("landing", &f.tip()).unwrap().unwrap();
    assert_ne!(first.tree, second.tree);
    f.trees
        .release_landing(&first.tree, Some(&f.tip()))
        .unwrap();

    f.clock.advance(1.0);
    let slot = f.trees.take_build_slot(&second.tree, &[], true).unwrap();
    assert!(slot.is_some(), "the second landing tree builds");
    write(&second.path, "out/compiled", "second");
    first.path.join("out/compiled").is_file()
}

#[test]
fn six_slots_keep_two_for_landing_trees_so_they_do_not_clear_each_other() {
    assert!(second_landing_build_spares_the_first(6, 4));
}

#[test]
fn five_slots_keep_one_for_landing_trees_which_take_turns_in_it() {
    assert!(!second_landing_build_spares_the_first(5, 4));
}
