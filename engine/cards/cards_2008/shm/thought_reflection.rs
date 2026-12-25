// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Reflection {4}{U}{U}{U}
//! Enchantment
//!
//! If you would draw a card, draw two cards instead.
// End of the generated card header.
// Provisional (unread 8fcedb5a4203, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtReflection
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You)).effect(&draw(you(), 2))])
    .card();
