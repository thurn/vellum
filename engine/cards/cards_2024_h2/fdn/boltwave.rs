// Generated from the card store by `just card header`: notes go below the end marker.
//! Boltwave {R}
//! Sorcery
//!
//! Boltwave deals 3 damage to each opponent.
// End of the generated card header.
// Phase draft 12d45591bc74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boltwave
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(3),
    })])
    .card();
