// Generated from the card store by `just card header`: notes go below the end marker.
//! Rograkh, Son of Rohgahh {0}
//! Legendary Creature — Kobold Warrior, 0/1
//!
//! First strike, menace, trample
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 91ee1160e174, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RograkhSonOfRohgahh
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::MENACE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::commander_keyword(CommanderKeyword::Partner)])
    .card();
