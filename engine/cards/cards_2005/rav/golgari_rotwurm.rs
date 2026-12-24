// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Rotwurm {3}{B}{G}
//! Creature — Zombie Wurm, 5/4
//!
//! {B}, Sacrifice a creature: Target player loses 1 life.
// End of the generated card header.
// Provisional (unread cde0df74b82e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariRotwurm
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::player())
    .effect(&lose_life(target_player(), 1))])
    .card();
