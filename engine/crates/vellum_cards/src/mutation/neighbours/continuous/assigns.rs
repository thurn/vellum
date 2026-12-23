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

/// The neighbours of "stations permanents using its toughness": other creatures. The card table
/// reads no other way to station, and only filters that a last-known row answers.
pub(super) fn stationing_neighbours(creatures: Objects, by: Assigns) -> Neighbours<Governed> {
    super::affected(creatures)
        .into_iter()
        .filter(|(_, objects)| {
            matches!(objects, Objects::All { filter, .. } if filter.reads_last_known_row())
        })
        .map(|(name, creatures)| (name, Governed::StationsWith { creatures, by }))
        .collect()
}
