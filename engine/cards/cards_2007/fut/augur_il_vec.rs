// Generated from the card store by `just card header`: notes go below the end marker.
//! Augur il-Vec {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Sacrifice this creature: You gain 4 life. Activate only during your upkeep.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AugurIlVec
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .effect(&gain_life(you(), 4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
