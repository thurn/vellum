// Generated from the card store by `just card header`: notes go below the end marker.
//! Command the Storm {4}{R}
//! Instant
//!
//! Command the Storm deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 6d29fa466b26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandTheStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
