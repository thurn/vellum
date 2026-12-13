//! Mutations of "can't be blocked by ...", "except by ..." and "by more than ...".

use vellum_card::{BlockedBy, Governed, Objects};

use super::{Neighbours, costs};

/// The neighbours of "can't be blocked by ...", "except by ..." and "by more than ...": the
/// other side of a filter, one more or one fewer blocker, and no blocker at all.
pub(super) fn blocked_by_neighbours(attackers: Objects, by: BlockedBy) -> Neighbours<Governed> {
    let with = |name: String, by| (name, Governed::BlockedBy { attackers, by });
    match by {
        BlockedBy::Matching(filter) => {
            vec![with(
                "except by".to_owned(),
                BlockedBy::OnlyMatching(filter),
            )]
        }
        BlockedBy::OnlyMatching(filter) => {
            vec![with("not by".to_owned(), BlockedBy::Matching(filter))]
        }
        // The checker refuses fewer than two and more than none.
        BlockedBy::AtLeast(n) => costs::unsigned(n)
            .filter(|&n| n > 1)
            .map(|n| with(format!("at least {n} blockers"), BlockedBy::AtLeast(n)))
            .collect(),
        BlockedBy::AtMost(n) => costs::unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| with(format!("at most {n} blockers"), BlockedBy::AtMost(n)))
            .collect(),
        // Evasive only against greater power, or against every creature.
        BlockedBy::GreaterPower => vec![(
            "can't be blocked".to_owned(),
            Governed::BeBlocked(attackers),
        )],
    }
}
