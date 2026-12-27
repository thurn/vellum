// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Lunge {2}{B}
//! Instant
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Corpse Lunge deals damage equal to the exiled card's power to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseLunge
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::Paid(CostAction::Exile)),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
