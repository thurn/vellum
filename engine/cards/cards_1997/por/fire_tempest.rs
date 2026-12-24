// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Tempest {5}{R}{R}
//! Sorcery
//!
//! Fire Tempest deals 6 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 119900816cf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireTempest
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(6),
    })])
    .card();
