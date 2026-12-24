// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragefire {1}{R}
//! Sorcery
//!
//! Ragefire deals 3 damage to target creature.
// End of the generated card header.
// Provisional (unread 9e0d7324819d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ragefire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
