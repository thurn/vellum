// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Dominance {5}{B}{B}
//! Sorcery
//!
//! Choose a creature type. Destroy all creatures that aren't of the chosen type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindredDominance
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Chosen(ChosenKind::CreatureType)),
        ]))),
    ]))])
    .card();
