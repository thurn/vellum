// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Dragon {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Fire Breath — When this creature enters, it deals 4 damage to each opponent.
// End of the generated card header.
// Provisional (unread 0beea3b8fb24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedDragon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(4),
    })])
    .flavor_words(&[FlavorWord::new(0, "Fire Breath")])
    .card();
