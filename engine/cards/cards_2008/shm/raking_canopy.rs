// Generated from the card store by `just card header`: notes go below the end marker.
//! Raking Canopy {1}{G}{G}
//! Enchantment
//!
//! Whenever a creature with flying attacks you, this enchantment deals 4 damage to it.
// End of the generated card header.
// Provisional (unread aef0d5765cf1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ])),
)
.attacking(Players::You);

pub static CARD: CardDef = Printed::RakingCanopy
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Permanents(that_card()),
            amount: Amount::Fixed(4),
        })],
    )
    .card();
