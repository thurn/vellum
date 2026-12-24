// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellgorger Barbarian {3}{R}
//! Creature — Human Nightmare Barbarian, 3/1
//!
//! When this creature enters, discard a card at random.
//! When this creature leaves the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread fe561a9a7d99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellgorgerBarbarian
    .abilities(&[
        when_enters(&discard_at_random(you(), Amount::Fixed(1))),
        Ability::triggered(&Trigger::LEAVES).effect(&draw(you(), 1)),
    ])
    .card();
