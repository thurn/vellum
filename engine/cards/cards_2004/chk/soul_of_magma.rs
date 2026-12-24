// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Magma {3}{R}{R}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, this creature deals 1 damage to target creature.
// End of the generated card header.
// Provisional (unread 9cf1e7ceef00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfMagma
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(1),
    })])
    .card();
