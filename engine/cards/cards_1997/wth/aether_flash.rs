// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Flash {2}{R}{R}
//! Enchantment
//!
//! Whenever a creature enters, this enchantment deals 2 damage to it.
// End of the generated card header.
// Provisional (unread 38034e7d11e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherFlash
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(that_card()),
        amount: Amount::Fixed(2),
    })])
    .card();
