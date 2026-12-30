// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ninth Doctor {1}{U}{R}
//! Legendary Creature — Time Lord Doctor, 2/4
//!
//! Haste
//! Into the TARDIS — Whenever The Ninth Doctor becomes untapped during your untap step, you get an
//! additional upkeep step after this step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheNinthDoctor
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .triggers_while(&during(
            Some(Players::You),
            TurnPoint::Step(TurnStep::Untap),
        ))
        .effect(&Effect::AdditionalStep(TurnStep::Upkeep))])
    .flavor_words(&[FlavorWord::new(0, "Into the TARDIS")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
