// Generated from the card store by `just card header`: notes go below the end marker.
//! Rograkh, Son of Rohgahh {0}
//! Legendary Creature — Kobold Warrior, 0/1
//!
//! First strike, menace, trample
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Phase draft 91ee1160e174: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RograkhSonOfRohgahh
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::MENACE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::commander_keyword(CommanderKeyword::Partner)])
    .card();
