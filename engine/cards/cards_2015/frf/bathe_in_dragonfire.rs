// Generated from the card store by `just card header`: notes go below the end marker.
//! Bathe in Dragonfire {2}{R}
//! Sorcery
//!
//! Bathe in Dragonfire deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 8897177c1c70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatheInDragonfire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
