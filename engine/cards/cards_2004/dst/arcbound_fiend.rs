// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Fiend {6}
//! Artifact Creature — Horror, 0/0
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! At the beginning of your upkeep, you may move a +1/+1 counter from target creature onto this
//! creature.
//! Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundFiend
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &move_counter(CounterKind::PlusOne, target(), this()),
            )),
        Ability::modular(3),
        Ability::modular_dies(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
