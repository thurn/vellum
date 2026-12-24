// Generated from the card store by `just card header`: notes go below the end marker.
//! Selhoff Entomber {1}{U}
//! Creature — Zombie, 1/3
//!
//! {T}, Discard a creature card: Draw a card.
// End of the generated card header.
// Provisional (unread 78c06cc39a53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelhoffEntomber
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&draw(you(), 1))])
    .card();
