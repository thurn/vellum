// Generated from the card store by `just card header`: notes go below the end marker.
//! Assembled Alphas {5}{R}
//! Creature — Wolf, 5/5
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to
//! that creature and 3 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssembledAlphas
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Both(controller_of(Objects::TriggeredOn), Objects::TriggeredOn),
        amount: Amount::Fixed(3),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
