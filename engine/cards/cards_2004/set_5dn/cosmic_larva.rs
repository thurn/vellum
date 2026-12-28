// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Larva {1}{R}{R}
//! Creature — Beast, 7/6
//!
//! Trample
//! At the beginning of your upkeep, sacrifice this creature unless you sacrifice two lands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicLarva
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)]),
            ),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
