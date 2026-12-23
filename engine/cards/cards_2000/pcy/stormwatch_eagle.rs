// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormwatch Eagle {3}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! Sacrifice a land: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft c683adc1dcbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormwatchEagle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&return_to_hand(this())),
    ])
    .card();
