// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormwatch Eagle {3}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! Sacrifice a land: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread c683adc1dcbf, rulings, ui): `just set debt` says what is left to settle.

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
