// Generated from the card store by `just card header`: notes go below the end marker.
//! Sizzle {2}{R}
//! Sorcery
//!
//! Sizzle deals 3 damage to each opponent.
// End of the generated card header.
// Phase draft 5faa021cc76d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sizzle
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(3),
    })])
    .card();
