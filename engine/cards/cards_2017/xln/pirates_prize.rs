// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate's Prize {3}{U}
//! Sorcery
//!
//! Draw two cards. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add
//! one mana of any color.")
// End of the generated card header.
// Provisional (unread d76ff04550d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PiratesPrize
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .card()
    .creating(&[&TREASURE]);
