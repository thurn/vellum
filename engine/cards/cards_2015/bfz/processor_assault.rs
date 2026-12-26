// Generated from the card store by `just card header`: notes go below the end marker.
//! Processor Assault {1}{R}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! As an additional cost to cast this spell, put a card an opponent owns from exile into that
//! player's graveyard.
//! Processor Assault deals 5 damage to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProcessorAssault
    .keywords(Keywords::DEVOID)
    .additional_cost(&[CostPart::process(1)])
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
