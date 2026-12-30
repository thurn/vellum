// Generated from the card store by `just card header`: notes go below the end marker.
//! Spontaneous Combustion {1}{B}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Spontaneous Combustion deals 3 damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpontaneousCombustion
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(3),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
