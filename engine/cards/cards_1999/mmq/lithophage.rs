// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithophage {3}{R}{R}
//! Creature — Insect, 7/7
//!
//! At the beginning of your upkeep, sacrifice this creature unless you sacrifice a Mountain.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lithophage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
