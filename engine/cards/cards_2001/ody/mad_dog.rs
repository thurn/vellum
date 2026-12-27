// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Dog {1}{R}
//! Creature — Dog, 2/2
//!
//! At the beginning of your end step, if this creature didn't attack or come under your control
//! this turn, sacrifice it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadDog
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::Any(&[
                Condition::Is(Objects::This, Filter::AttackedThisTurn),
                Condition::CameUnderControlThisTurn,
            ])))
            .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
