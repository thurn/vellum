// Generated from the card store by `just card header`: notes go below the end marker.
//! Thallid Soothsayer {3}{B}
//! Creature — Fungus, 2/3
//!
//! {2}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Phase draft 8ccca7cfee98: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThallidSoothsayer
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&draw(you(), 1))])
    .card();
