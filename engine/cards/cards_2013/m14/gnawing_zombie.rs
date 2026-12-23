// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnawing Zombie {1}{B}
//! Creature — Zombie, 1/3
//!
//! {1}{B}, Sacrifice a creature: Target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft c388035deae2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnawingZombie
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        lose_life(target_player(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
