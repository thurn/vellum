// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Finish {4}{R}{R}
//! Sorcery
//!
//! Fiery Finish deals 7 damage to target creature.
// End of the generated card header.
// Provisional (unread 8cddb83a0bae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryFinish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(7),
        })])
    .card();
