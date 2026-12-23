// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Monolith {3}{B}
//! Artifact
//!
//! At the beginning of combat on your turn, each opponent loses 1 life and you gain 1 life.
//! {T}, Pay 2 life, Sacrifice this artifact: Draw two cards. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterMonolith
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[lose_life(each_opponent(), 1), gain_life(you(), 1)]),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Life(2),
            CostPart::SACRIFICE,
        ]))
        .as_a_sorcery()
        .effect(&draw(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
