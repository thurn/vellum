// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutless Ghoul {2}{B}
//! Snow Creature — Zombie, 2/2
//!
//! {1}, Sacrifice a creature: You gain 2 life.
// End of the generated card header.
// Phase draft a3fd39963c84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutlessGhoul
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&gain_life(you(), 2))])
    .card();
