//! The nodes of a Room.

use super::card;
use crate::mutation::neighbours::{Site, lines, sites};

/// The faces of a Room with both doors unlocked or neither repeat its halves' nodes, so they
/// are not counted. Each half is: with the second half's sites missing, its nodes are reported.
#[test]
fn a_node_of_a_rooms_second_half_with_no_site_is_reported_as_unvisited() {
    let def = card("Bottomless Pool // Locker Room");
    let unvisited = |found: &[Site]| -> Vec<String> {
        lines(def, found, &[])
            .into_iter()
            .filter(|line| line.starts_with("unvisited: "))
            .collect()
    };
    let mut found = sites(def);
    assert_eq!(unvisited(&found), Vec::<String>::new());

    found.retain(|site| !site.node.starts_with("Locker Room: "));
    assert_ne!(unvisited(&found), Vec::<String>::new());
}
