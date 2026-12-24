// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Hopper {1}{B}
//! Creature — Phyrexian Insect Horror, 2/1
//!
//! Sacrifice a creature: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 46c4f42db572, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossHopper
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
