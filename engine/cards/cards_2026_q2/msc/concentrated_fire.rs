// Generated from the card store by `just card header`: notes go below the end marker.
//! Concentrated Fire {3}{R}
//! Instant
//!
//! Concentrated Fire deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 2e5bae5d4984, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcentratedFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
