// Generated from the card store by `just card header`: notes go below the end marker.
//! Lampad of Death's Vigil {1}{B}
//! Enchantment Creature — Nymph, 1/3
//!
//! {1}, Sacrifice a creature: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft b62aee79cbf1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LampadOfDeathsVigil
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
