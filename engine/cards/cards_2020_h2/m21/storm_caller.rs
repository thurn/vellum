// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Caller {2}{R}
//! Creature — Ogre Shaman, 3/2
//!
//! When this creature enters, it deals 2 damage to each opponent.
// End of the generated card header.
// Phase draft f786e45d56f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormCaller
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
