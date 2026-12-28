// Generated from the card store by `just card header`: notes go below the end marker.
//! Acceptable Losses {3}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card at random.
//! Acceptable Losses deals 5 damage to target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcceptableLosses
    .additional_cost(&[CostPart::discard_at_random(1)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
