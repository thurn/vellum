// Generated from the card store by `just card header`: notes go below the end marker.
//! Farsight Mask {5}
//! Artifact
//!
//! Whenever a source an opponent controls deals damage to you, if this artifact is untapped, you
//! may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::FarsightMask
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Whose(&Players::EachOpponent)),
        Players::You,
        false,
    ))
    .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
