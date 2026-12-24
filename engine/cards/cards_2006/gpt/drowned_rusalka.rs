// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned Rusalka {U}
//! Creature — Spirit, 1/1
//!
//! {U}, Sacrifice a creature: Discard a card, then draw a card.
// End of the generated card header.
// Provisional (unread abd20ce82060, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[discard(you(), 1), draw(you(), 1)]))])
    .card();
