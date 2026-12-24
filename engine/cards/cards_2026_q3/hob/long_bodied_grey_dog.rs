// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Bodied Grey Dog {3}
//! Creature — Dog, 2/2
//!
//! Flash
//! Reach
//! When this creature enters, create a tapped Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread db7febee9b3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LongBodiedGreyDog
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[when_enters(&create_tapped_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
