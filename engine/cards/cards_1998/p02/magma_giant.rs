// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Giant {5}{R}{R}
//! Creature — Giant, 5/5
//!
//! When this creature enters, it deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 4c76c7e2ef19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaGiant
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .card();
