// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Caller {2}{R}
//! Creature — Ogre Shaman, 3/2
//!
//! When this creature enters, it deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread f786e45d56f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormCaller
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
