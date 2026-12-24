// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupt Eunuchs {3}{R}
//! Creature — Human Advisor, 2/2
//!
//! When this creature enters, it deals 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 95eaeab6d4c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptEunuchs
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
