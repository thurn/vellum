// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinosaur Egg {1}{G}
//! Creature — Dinosaur Egg, 0/3
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! When this creature dies, you may discover X, where X is its toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinosaurEgg
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(&Trigger::DIES).effect(&may(
            you(),
            &discover(Amount::Toughness(Objects::TriggeredOn)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
