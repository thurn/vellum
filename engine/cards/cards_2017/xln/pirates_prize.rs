// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate's Prize {3}{U}
//! Sorcery
//!
//! Draw two cards. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add
//! one mana of any color.")
// End of the generated card header.
// Phase draft d76ff04550d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PiratesPrize
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .card()
    .creating(&[&TREASURE]);
