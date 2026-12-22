// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Kami {6}{G}
//! Creature — Spirit, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 0bae184fb7cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineKami
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::soulshift(6)])
    .card();
