// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Lat-Nam {1}{U}
//! Creature — Human Artificer, 1/2
//!
//! {T}, Sacrifice an artifact: Draw a card.
// End of the generated card header.
// Phase draft 1ca532c771a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfLatNam
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&draw(you(), 1))])
    .card();
