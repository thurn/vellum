// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Rotwurm {3}{B}{G}
//! Creature — Zombie Wurm, 5/4
//!
//! {B}, Sacrifice a creature: Target player loses 1 life.
// End of the generated card header.
// Phase draft cde0df74b82e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariRotwurm
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::player())
    .effect(&lose_life(target_player(), 1))])
    .card();
