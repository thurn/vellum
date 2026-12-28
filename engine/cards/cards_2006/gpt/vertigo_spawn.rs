// Generated from the card store by `just card header`: notes go below the end marker.
//! Vertigo Spawn {1}{U}
//! Creature — Illusion, 0/3
//!
//! Defender
//! Whenever this creature blocks a creature, tap that creature. That creature doesn't untap during
//! its controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VertigoSpawn
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) }).effect(
            &sequence(&[
                Effect::Tap(Objects::TriggeredOn),
                skip_next_untap(Objects::TriggeredOn),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
