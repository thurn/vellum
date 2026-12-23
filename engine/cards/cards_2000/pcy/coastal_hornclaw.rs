// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Hornclaw {4}{U}
//! Creature — Bird, 3/3
//!
//! Sacrifice a land: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 06d903a21b13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
