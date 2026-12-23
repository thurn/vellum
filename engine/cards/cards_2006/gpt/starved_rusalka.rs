// Generated from the card store by `just card header`: notes go below the end marker.
//! Starved Rusalka {G}
//! Creature — Spirit, 1/1
//!
//! {G}, Sacrifice a creature: You gain 1 life.
// End of the generated card header.
// Phase draft 3d32b68588cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarvedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&gain_life(you(), 1))])
    .card();
