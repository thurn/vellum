//! Mutations of how creatures assign combat damage.

use vellum_card::{Assigns, Governed, Objects};

use super::Neighbours;

/// The neighbours of "assigns combat damage equal to its toughness", "assigns no combat
/// damage" and "may assign its combat damage as though it weren't blocked": each other way
/// the card table accepts of these creatures. Only a creature's own ability may assign as
/// though it weren't blocked.
pub(super) fn assigns_neighbours(creatures: Objects, by: Assigns) -> Neighbours<Governed> {
    [
        Assigns::Toughness,
        Assigns::Nothing,
        Assigns::AsThoughUnblocked,
    ]
    .into_iter()
    .filter(|&other| {
        other != by && (other != Assigns::AsThoughUnblocked || creatures == Objects::This)
    })
    .map(|other| {
        (
            format!("assigns {other:?}"),
            Governed::AssignsCombatDamage {
                creatures,
                by: other,
            },
        )
    })
    .collect()
}
