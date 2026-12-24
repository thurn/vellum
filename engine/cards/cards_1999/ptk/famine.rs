// Generated from the card store by `just card header`: notes go below the end marker.
//! Famine {3}{B}{B}
//! Sorcery
//!
//! Famine deals 3 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread b67300b1e8d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Famine
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(3),
    })])
    .card();
