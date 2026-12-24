// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Pirates {4}{U}
//! Creature — Human Pirate, 3/4
//!
//! When this creature enters, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 048b308ec966, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ProsperousPirates
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 2))])
    .card()
    .creating(&[&TREASURE]);
