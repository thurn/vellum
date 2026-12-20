// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of the Wish-Giver {4}{U}{U}
//! Sorcery
//!
//! Draw four cards.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 9384d7438e5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfTheWishGiver
    .abilities(&[
        Ability::spell().effect(&draw(you(), 4)),
        Ability::cycling(mana("{1}")),
    ])
    .card();
