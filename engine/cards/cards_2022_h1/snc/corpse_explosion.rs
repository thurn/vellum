// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Explosion {1}{B}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Corpse Explosion deals damage equal to the exiled card's power to each creature and each
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseExplosion
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::AnyOf(&[
            creature(),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        amount: Amount::Power(Objects::Paid(CostAction::Exile)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
