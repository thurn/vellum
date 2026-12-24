// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of the Wish-Giver {4}{U}{U}
//! Sorcery
//!
//! Draw four cards.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 9384d7438e5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfTheWishGiver
    .abilities(&[
        Ability::spell().effect(&draw(you(), 4)),
        Ability::cycling(mana("{1}")),
    ])
    .card();
