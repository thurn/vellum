// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Fire {1}{R}
//! Instant
//!
//! Breath of Fire deals 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 7e27cb12816d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
