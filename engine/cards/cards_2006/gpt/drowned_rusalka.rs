// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned Rusalka {U}
//! Creature — Spirit, 1/1
//!
//! {U}, Sacrifice a creature: Discard a card, then draw a card.
// End of the generated card header.
// Phase draft abd20ce82060: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[discard(you(), 1), draw(you(), 1)]))])
    .card();
