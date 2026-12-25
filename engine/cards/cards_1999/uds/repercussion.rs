// Generated from the card store by `just card header`: notes go below the end marker.
//! Repercussion {1}{R}{R}
//! Enchantment
//!
//! Whenever a creature is dealt damage, this enchantment deals that much damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (unread 3b04feacb013, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Repercussion
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
        false,
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(controller_of(that_card())),
        amount: Amount::Carried,
    })])
    .card();
