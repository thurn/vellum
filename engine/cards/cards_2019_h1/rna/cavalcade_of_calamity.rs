// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalcade of Calamity {1}{R}
//! Enchantment
//!
//! Whenever a creature you control with power 1 or less attacks, this enchantment deals 1 damage to
//! the player or planeswalker that creature is attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_ATTACKER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    power_at_most(1),
]);

pub static CARD: CardDef = Printed::CavalcadeOfCalamity
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::A(SMALL_ATTACKER),
            )
        },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::AttackedBy(Objects::TriggeredOn),
        amount: Amount::Fixed(1),
    })])
    .card();
