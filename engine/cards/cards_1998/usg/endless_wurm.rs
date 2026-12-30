// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Wurm {3}{G}{G}
//! Creature — Wurm, 9/9
//!
//! Trample
//! At the beginning of your upkeep, sacrifice this creature unless you sacrifice an enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT))]),
        )),
    ])
    .card();
