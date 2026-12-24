// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallen Angel {3}{B}{B}
//! Creature — Angel, 3/3
//!
//! Flying
//! Sacrifice a creature: This creature gets +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread f6a1b25a7276, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallenAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
