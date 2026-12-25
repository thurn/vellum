// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Blast {2}{R}
//! Sorcery
//!
//! Steam Blast deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread abeadaff38cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamBlast
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .card();
