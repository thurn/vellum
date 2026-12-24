// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Lat-Nam {1}{U}
//! Creature — Human Artificer, 1/2
//!
//! {T}, Sacrifice an artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 1ca532c771a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfLatNam
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&draw(you(), 1))])
    .card();
