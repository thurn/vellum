// Generated from the card store by `just card header`: notes go below the end marker.
//! Teach by Example {U/R}{U/R}
//! Instant
//!
//! ({U/R} can be paid with either {U} or {R}.)
//! When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeachByExample
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
