//! Mutations of how creatures assign combat damage.

use vellum_card::{Assigns, CrewPower, Governed, Objects};

use super::Neighbours;

/// The neighbours of "assigns combat damage equal to its toughness", "assigns no combat
/// damage" and "may assign its combat damage as though it weren't blocked": each other way
/// the card table accepts of these creatures.
pub(super) fn assigns_neighbours(creatures: Objects, by: Assigns) -> Neighbours<Governed> {
    // Whether damage is assigned as though unblocked is asked as it is assigned or as a spell
    // resolves: the card table takes only the first of a static ability and the second of a spell.
    let unblocked = if by == Assigns::AlwaysAsThoughUnblocked {
        by
    } else {
        Assigns::AsThoughUnblocked
    };
    [
        Assigns::Toughness,
        Assigns::Nothing,
        unblocked,
        Assigns::DividedAmongDefendingAndCreatures,
    ]
    .into_iter()
    .filter(|&other| other != by)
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

/// The neighbours of "crews Vehicles as though its power were 2 greater" and "crews Vehicles using
/// its toughness": one more and one less, and the other way to count. The card table reads the
/// rule only of the creature with the ability, so the creatures have no neighbour. A bonus to
/// crewing alone, or the toughness for crewing alone, also becomes one for saddling.
pub(super) fn crewing_neighbours(creatures: Objects, by: CrewPower) -> Neighbours<Governed> {
    let others = match by {
        CrewPower::Plus(n) => vec![
            CrewPower::Plus(n.saturating_add(1)),
            CrewPower::Plus(n.saturating_sub(1)),
            CrewPower::Toughness,
        ],
        CrewPower::PlusToCrew(n) => vec![
            CrewPower::PlusToCrew(n.saturating_add(1)),
            CrewPower::PlusToCrew(n.saturating_sub(1)),
            CrewPower::Plus(n),
        ],
        CrewPower::Toughness => vec![CrewPower::Plus(0)],
        CrewPower::ToughnessToCrew => vec![CrewPower::Plus(0), CrewPower::Toughness],
    };
    (others.into_iter())
        .filter(|&other| other != by)
        .map(|by| {
            (
                format!("crews with {by:?}"),
                Governed::CrewsWith { creatures, by },
            )
        })
        .collect()
}
