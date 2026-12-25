// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Embers {1}{R}
//! Sorcery
//!
//! Rain of Embers deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 87acaf7085b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfEmbers
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(1),
    })])
    .card();
