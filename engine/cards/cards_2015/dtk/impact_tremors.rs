// Generated from the card store by `just card header`: notes go below the end marker.
//! Impact Tremors {1}{R}
//! Enchantment
//!
//! Whenever a creature you control enters, this enchantment deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread a079f06a105a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ImpactTremors
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })],
    )
    .card();
