// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Hornclaw {4}{U}
//! Creature — Bird, 3/3
//!
//! Sacrifice a land: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 06d903a21b13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalHornclaw
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
