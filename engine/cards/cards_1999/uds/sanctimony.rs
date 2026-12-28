// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctimony {1}{W}
//! Enchantment
//!
//! Whenever an opponent taps a Mountain for mana, you may gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sanctimony
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::Subtype(Subtype::Mountain)),
        Players::EachOpponent,
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
