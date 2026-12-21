// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellgorger Barbarian {3}{R}
//! Creature — Human Nightmare Barbarian, 3/1
//!
//! When this creature enters, discard a card at random.
//! When this creature leaves the battlefield, draw a card.
// End of the generated card header.
// Phase draft fe561a9a7d99: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellgorgerBarbarian
    .abilities(&[
        when_enters(&discard_at_random(you(), Amount::Fixed(1))),
        Ability::triggered(&Trigger::LEAVES).effect(&draw(you(), 1)),
    ])
    .card();
