// Generated from the card store by `just card header`: notes go below the end marker.
//! Train of Thought {1}{U}
//! Sorcery
//!
//! Replicate {1}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)
//! Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainOfThought
    .casting(&[CastingOption::Replicate {
        cost: mana("{1}{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell().effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
