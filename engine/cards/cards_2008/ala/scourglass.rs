// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourglass {3}{W}{W}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Destroy all permanents except for artifacts and lands. Activate
//! only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scourglass
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
            Filter::Not(&Filter::Types(Types::LAND)),
        ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
