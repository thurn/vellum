// Generated from the card store by `just card header`: notes go below the end marker.
//! Fierce Witchstalker {2}{G}{G}
//! Creature — Wolf, 4/4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread ca9a05810cce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FierceWitchstalker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
